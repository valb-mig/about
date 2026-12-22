use about_core::agent::Ask;
use gpui_kit::*;

use super::sheet::Sheet;

#[derive(Clone)]
pub struct Request {
    pub ask: Ask,
    pub errand: Option<String>,
}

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
}
