use std::cell::Cell;
use std::rc::Rc;

use about_core::agent::Ask;
use gpui_kit::*;

use super::sheet::Sheet;

#[derive(Clone)]
pub struct Request {
    pub ask: Ask,
    pub errand: Option<String>,
}

pub type Sight = Rc<Cell<Option<Bounds<Pixels>>>>;

impl Sheet {
    pub fn requests(&self) -> Vec<Request> {
        let main = self.session.asks().into_iter().map(|ask| Request {
            ask: ask.clone(),
            errand: None,
        });
        let errands = self.errands().iter().flat_map(|errand| {
            errand.asks.iter().map(|ask| Request {
                ask: ask.clone(),
                errand: Some(errand.id.clone()),
            })
        });
        main.chain(errands).collect()
    }

    pub fn respond(&mut self, request: &Request, allow: bool, cx: &mut Context<Self>) {
        match &request.errand {
            Some(errand) => self.attend(errand, &request.ask.id, allow, cx),
            None => self.answer(&request.ask.id, allow, cx),
        }
    }

    pub(super) fn facing(&self) -> Option<Request> {
        let shown = self.shown()?;
        let newest = self.topics.first().is_some_and(|topic| topic.id == shown);
        self.requests()
            .into_iter()
            .find(|request| match &request.errand {
                None => newest,
                Some(id) => {
                    let mut errands = self.errands().iter();
                    errands.any(|errand| errand.id == *id && errand.topic == shown)
                }
            })
    }

    pub(super) fn sight(&self, ask: &Ask) -> Option<Sight> {
        let facing = self.facing()?;
        (facing.ask.id == ask.id).then(|| self.sight.clone())
    }

    pub(super) fn consent(&mut self, cx: &mut Context<Self>) -> bool {
        let page = self.scroll.viewport_bounds();
        let seen = self.sight.get();
        if !seen.is_some_and(|button| page.contains(&button.center())) {
            return false;
        }
        let Some(request) = self.facing() else {
            return false;
        };
        if !std::mem::replace(&mut self.pressed, true) {
            self.respond(&request, true, cx);
        }
        true
    }
}
