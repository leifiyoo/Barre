//! Reports once a day that Barre is used, after a yes in the questions.

use barre_core::statistics;
use barre_core::update::Web;
use gpui::{AppContext, Context, Entity, Task};

use super::Shell;
use crate::args::Args;
use crate::demo::DemoState;
use crate::model::Model;
use crate::settings::change;

pub struct Statistics {
    /// `None` for invented mail, in tests and in builds that were told none.
    address: Option<&'static str>,
    /// One report at a time.
    sending: Option<Task<()>>,
}

impl Statistics {
    pub fn new(args: &Args, model: &Entity<Model>, cx: &mut Context<Shell>) -> Self {
        let invented = args.demo || cfg!(test);
        let address = statistics::address().filter(|_| !invented);
        // Invented mail shows the question only to look at it.
        let offered = address.is_some() || (invented && args.state == DemoState::Statistics);
        model.update(cx, |model, _| model.statistics = offered);
        Self {
            address,
            sending: None,
        }
    }
}

impl Shell {
    pub(super) fn report_statistics(&mut self, cx: &mut Context<Self>) {
        let Some(address) = self.statistics.address else {
            return;
        };
        let settings = &self.model.read(cx).settings;
        // A locked Barre could not remember that it reported.
        if settings.share_statistics != Some(true)
            || self.lock.is_some()
            || self.statistics.sending.is_some()
        {
            return;
        }
        let today = statistics::today();
        let Some(due) = statistics::due(&settings.statistics_sent, today) else {
            return;
        };
        let language = barre_i18n::current().code();
        let sent = cx
            .background_spawn(async move { statistics::send(&Web::new(), address, language, due) });
        self.statistics.sending = Some(cx.spawn(async move |this, cx| {
            let sent = sent.await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| {
                this.statistics.sending = None;
                if sent {
                    change(&this.model, cx, |settings| {
                        settings.statistics_sent = today.to_string();
                    });
                }
            });
        }));
    }
}
