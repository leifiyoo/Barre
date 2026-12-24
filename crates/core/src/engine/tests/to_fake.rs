//! Servers in memory.

use super::*;

/// Signs in to the mailbox in memory.
#[derive(Clone)]
pub struct ToFake {
    pub fake: Fake,
    /// What a sign-in is answered with instead.
    pub refuse: Arc<Mutex<Option<NetError>>>,
    /// Certificates that were accepted.
    pub pins: Arc<Mutex<Vec<Option<[u8; 32]>>>>,
    pub open: Arc<AtomicUsize>,
    /// How many connections the server accepts at a time.
    pub most: usize,
    pub users: Arc<Mutex<Vec<String>>>,
    pub outbox: Arc<Mutex<Outbox>>,
    /// What the internet knows about a domain, and which ones were asked for.
    pub found: Arc<Mutex<Option<Discovered>>>,
    pub asked: Arc<Mutex<Vec<String>>>,
}

#[derive(Default)]
pub struct Outbox {
    /// What the server took, with everybody who gets it.
    pub sent: Vec<(Vec<String>, Vec<u8>)>,
    /// What it answers instead.
    pub refuse: Option<SendError>,
    /// It keeps a copy even if the answer gets lost.
    pub keeps: bool,
    /// How long it takes until it wants the text, and until it answers.
    pub slow: [Duration; 2],
    pub users: Vec<String>,
    pub pins: Vec<Option<[u8; 32]>>,
    /// Servers that were only checked.
    pub checked: Vec<Server>,
}

/// Counts the connections that are open.
struct Counted(Arc<AtomicUsize>);

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Connect for ToFake {
    type Session = Fake;

    async fn imap(&self, server: Server, login: Login) -> Result<Fake, NetError> {
        self.pins.lock().unwrap().push(server.pinned);
        if let Some(error) = self.refuse.lock().unwrap().clone() {
            return Err(error);
        }
        if self.open.load(Ordering::SeqCst) >= self.most {
            return Err(NetError::Unreachable);
        }
        if let Login::Password { user, .. } = login {
            self.users.lock().unwrap().push(user);
        }
        self.open.fetch_add(1, Ordering::SeqCst);
        Ok(self.fake.counted(Arc::new(Counted(self.open.clone()))))
    }

    async fn smtp(
        &self,
        server: &Server,
        login: &Login,
        from: &str,
        to: &[String],
        raw: &[u8],
        begin: impl Future<Output = bool> + Send,
    ) -> Result<(), SendError> {
        assert_eq!(from, "me@example.com");
        if let Login::Password { user, .. } = login {
            self.outbox.lock().unwrap().users.push(user.clone());
        }
        let refuse = {
            let mut outbox = self.outbox.lock().unwrap();
            outbox.pins.push(server.pinned);
            outbox.refuse.clone()
        };
        // Such an answer comes before the server gets anything.
        if let Some(SendError::Net(NetError::CertificateChanged { .. })) = &refuse {
            return refuse.map_or(Ok(()), Err);
        }
        let [before, after] = self.outbox.lock().unwrap().slow;
        tokio::time::sleep(before).await;
        assert!(begin.await);
        tokio::time::sleep(after).await;
        let mut outbox = self.outbox.lock().unwrap();
        if let Some(error) = outbox.refuse.clone() {
            if outbox.keeps {
                self.fake.deliver("Sent", raw.to_vec());
            }
            outbox
                .sent
                .extend((error == SendError::Unsure).then(|| (to.to_vec(), raw.to_vec())));
            return Err(error);
        }
        outbox.sent.push((to.to_vec(), raw.to_vec()));
        Ok(())
    }

    async fn check_smtp(&self, server: &Server, _: &Login) -> Result<(), SendError> {
        let [slow, _] = self.outbox.lock().unwrap().slow;
        tokio::time::sleep(slow).await;
        let mut outbox = self.outbox.lock().unwrap();
        outbox.checked.push(server.clone());
        outbox.refuse.clone().map_or(Ok(()), Err)
    }

    async fn discover(&self, domain: String) -> Option<Discovered> {
        self.asked.lock().unwrap().push(domain);
        self.found.lock().unwrap().clone()
    }
}
