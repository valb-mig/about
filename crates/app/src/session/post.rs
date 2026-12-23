use about_core::post::{Echo, Post, Reply};
use about_core::session::{Outcome, State};
use gpui_kit::*;
use uuid::Uuid;

use super::Sheet;

pub struct Wait {
    topic: Uuid,
    text: String,
    from: usize,
    asked: bool,
    reply: Reply,
}

impl Sheet {
    pub fn post(&mut self, post: Post, reply: Reply, cx: &mut Context<Self>) {
        let turns = self.session.turns();
        let last = turns.last().map(|turn| turn.topic);
        let topic = last.filter(|_| !post.fresh).unwrap_or_else(Uuid::now_v7);
        let from = turns.len();
        let ready = self.session.write(&post.text, Some(topic));
        self.deliver(ready, cx);
        self.keep(cx);
        cx.notify();
        if let Outcome::Failed(why) = self.session.outcome(topic, &post.text, from) {
            return reply(Echo::Lost(why));
        }
        reply(Echo::Sent(self.place(), self.head().id));
        if post.wait {
            self.waits.push(Wait {
                topic,
                text: post.text,
                from,
                asked: false,
                reply,
            });
        }
    }

    pub(super) fn echo(&mut self) {
        let session = &self.session;
        let asking = matches!(session.state(), State::Waiting(_));
        self.waits.retain_mut(|wait| {
            match session.outcome(wait.topic, &wait.text, wait.from) {
                Outcome::Pending => {
                    if asking && !wait.asked {
                        (wait.reply)(Echo::Asking);
                    }
                    wait.asked = asking;
                    return true;
                }
                Outcome::Answered(text) => (wait.reply)(Echo::Answer(text)),
                Outcome::Failed(why) => (wait.reply)(Echo::Lost(why)),
            }
            false
        });
    }
}
