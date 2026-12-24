use super::*;

impl Running {
    /// How the search on the servers ended.
    fn searched(&self, words: &str) -> Option<String> {
        self.engine.send(Command::SearchServer(words.into()));
        self.wait("the answer of the servers", |event| match event {
            Event::Searched {
                words: other,
                problem,
            } => {
                assert_eq!(other, words);
                Some(problem)
            }
            _ => None,
        })
    }
}

#[test]
fn the_servers_add_to_what_is_found_here() {
    let setup = Setup::new(3);
    let store = setup.store();
    let mut account = store.accounts().unwrap().remove(0);
    // So the texts stay on the server.
    account.keep_offline = crate::protocol::KeepOffline::Month;
    store.update_account(&account).unwrap();
    drop(store);
    let run = setup.ready();
    let words = "2";
    run.engine.send(Command::Show(View::Search(words.into())));
    assert_eq!(run.searched("Text of 3"), None);
    // The list shows another search, so it stays.
    run.engine
        .send(Command::Show(View::Search("Text of 3".into())));
    let rows = run.wait("the message", |event| match event {
        Event::Rows(View::Search(_), rows) if !rows.is_empty() => Some(rows),
        _ => None,
    });
    assert_eq!(rows[0].subject, "mail 3");
}

#[test]
fn a_server_that_is_not_there_is_named() {
    let setup = Setup::new(1);
    setup.refuse(Some(NetError::Unreachable));
    let run = setup.start();
    let problem = run.searched("rent").unwrap();
    assert!(problem.contains("me@example.com"), "{problem}");
}

#[test]
fn a_server_that_refuses_to_search_is_named() {
    let setup = Setup::new(1);
    let run = setup.ready();
    setup.to.fake.lock().refuse = Some("search".into());
    assert_eq!(
        run.searched("Grüße").as_deref(),
        Some("Not searched, because the server refused: me@example.com.")
    );
}
