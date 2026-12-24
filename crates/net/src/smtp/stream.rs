use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, ready};

use lettre::transport::smtp::client::AsyncTokioStream;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use crate::TlsStream;

/// The end of a mail. Inside of one, a line with only a dot has two.
const END: &[u8] = b"\r\n.\r\n";

/// A signed-in connection as `lettre` wants it.
#[derive(Debug)]
pub(super) struct Prepared {
    stream: TlsStream,
    /// `lettre` waits for a greeting, but the real one was read before.
    greeting: &'static [u8],
    /// The last bytes that were written.
    last: Vec<u8>,
    ended: Arc<AtomicBool>,
}

impl Prepared {
    /// `ended` becomes true once a whole mail was handed to the network. From
    /// then on the server may have it.
    pub fn new(stream: TlsStream, ended: Arc<AtomicBool>) -> Self {
        Self {
            stream,
            greeting: b"220 ready\r\n",
            last: Vec::new(),
            ended,
        }
    }
}

impl AsyncTokioStream for Prepared {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.stream.get_ref().0.peer_addr()
    }
}

impl AsyncRead for Prepared {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.greeting.is_empty() {
            return Pin::new(&mut self.stream).poll_read(cx, buffer);
        }
        let fits = self.greeting.len().min(buffer.remaining());
        let (now, later) = self.greeting.split_at(fits);
        buffer.put_slice(now);
        self.greeting = later;
        Poll::Ready(Ok(()))
    }
}

impl AsyncWrite for Prepared {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        let count = ready!(Pin::new(&mut self.stream).poll_write(cx, bytes))?;
        let written = bytes.get(..count).unwrap_or(bytes);
        let tail = written.get(count.saturating_sub(END.len())..);
        self.last.extend(tail.unwrap_or_default());
        let extra = self.last.len().saturating_sub(END.len());
        self.last.drain(..extra);
        if self.last == END {
            self.ended.store(true, Ordering::Relaxed);
        }
        Poll::Ready(Ok(count))
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}
