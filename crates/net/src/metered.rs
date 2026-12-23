use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::time::{Instant, Sleep, sleep};

/// What the reader below us asks for on top of what it needs.
const SPARE: usize = 16 * 1024;
/// `async-imap` reads a line again from its start after every 4 KB, so the work
/// grows with the square of the length. The longest honest line lists the UIDs
/// of a folder, and [`crate::ImapSession`] asks for those in parts.
const LONGEST_LINE: usize = 2 * 1024 * 1024;

/// Limits how much a server may send for one command, and how long it may stay
/// silent. `async-imap` itself would take up to 512 MiB.
#[derive(Debug)]
pub(crate) struct Metered<S> {
    inner: S,
    left: usize,
    /// Since the last line break.
    line: usize,
    patience: Duration,
    silence: Pin<Box<Sleep>>,
}

impl<S> Metered<S> {
    pub(crate) fn new(inner: S, bytes: usize, patience: Duration) -> Self {
        Self {
            inner,
            left: bytes,
            line: 0,
            patience,
            silence: Box::pin(sleep(patience)),
        }
    }

    /// Starts to count again, for the next command.
    pub(crate) fn allow(&mut self, bytes: usize, patience: Duration) {
        self.left = bytes;
        self.line = 0;
        self.patience = patience;
        self.silence.as_mut().reset(Instant::now() + patience);
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for Metered<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = &mut *self;
        // The buffer is as large as what the server announced, so this also
        // refuses a large answer before it arrives.
        if this.left == 0 || buffer.remaining() > this.left.saturating_add(SPARE) {
            return Poll::Ready(Err(io::ErrorKind::FileTooLarge.into()));
        }
        let before = buffer.filled().len();
        if let Poll::Ready(read) = Pin::new(&mut this.inner).poll_read(cx, buffer) {
            let new = buffer.filled().get(before..).unwrap_or_default();
            this.left = this.left.saturating_sub(new.len());
            this.line = match new.iter().rev().position(|byte| *byte == b'\n') {
                Some(after) => after,
                // So much room is only there for content of a known length.
                None if buffer.remaining() > SPARE => 0,
                None => this.line + new.len(),
            };
            if this.line > LONGEST_LINE {
                return Poll::Ready(Err(io::ErrorKind::FileTooLarge.into()));
            }
            let next = Instant::now() + this.patience;
            this.silence.as_mut().reset(next);
            return Poll::Ready(read);
        }
        match this.silence.as_mut().poll(cx) {
            Poll::Ready(()) => Poll::Ready(Err(io::ErrorKind::TimedOut.into())),
            Poll::Pending => Poll::Pending,
        }
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Metered<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(cx, bytes)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}
