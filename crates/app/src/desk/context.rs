use about_core::agent::{Call, Tool};
use about_core::context::{Denied, Proposal};
use about_core::store::Place;
use gpui_kit::*;
use uuid::Uuid;

use super::Desk;
use super::spot::Spot;
use crate::session::Sheet;
use crate::ui::Verdict;

impl Desk {
    pub fn call(&mut self, sheet: &Entity<Sheet>, call: &Call, cx: &mut Context<Self>) {
        let place = sheet.read(cx).place();
        let answer = match &call.tool {
            Tool::Peers => self.peers(place, sheet.read(cx).head().id, cx),
            Tool::Propose { name, text } => {
                let known = sheet.read(cx);
                let on = known.head().contexts.clone();
                let proposal = Proposal {
                    text: text.clone(),
                    session: known.head().id,
                    topic: known.topic_now(),
                };
                let proposed = self.library.propose(place, &on, name, proposal);
                self.share(place, cx);
                self.receipt(proposed)
            }
        };
        sheet.update(cx, |sheet, _| sheet.tell(call, &answer));
    }

    fn receipt(&self, proposed: Result<(), Denied>) -> String {
        match proposed {
            Ok(()) => match &self.library.loss {
                Some(loss) => format!("A proposta não foi gravada: {loss}"),
                None => "Proposta registrada, esperando a aprovação do usuário. Nada mudou ainda.".into(),
            },
            Err(Denied::Blank) => "Faltou o nome ou o texto do contexto.".into(),
            Err(Denied::Off) => "Esse contexto existe e está desligado nesta sessão. Peça ao usuário para ligar antes de propor uma mudança.".into(),
            Err(Denied::Taken) => "Outra sessão já propôs uma mudança nesse contexto. Avise o usuário para aprovar ou recusar aquela antes.".into(),
        }
    }

    pub fn judge(
        &mut self,
        place: Place,
        context: Uuid,
        verdict: &Verdict,
        cx: &mut Context<Self>,
    ) {
        let mut author = None;
        let judged = self.library.write(place, context, |context| {
            author = context.proposal.as_ref().map(|proposal| proposal.session);
            match verdict {
                Verdict::Accept(text) => context.accept(text.clone()),
                Verdict::Refuse => context.proposal = None,
                Verdict::Edit => {}
            }
        });
        self.share(place, cx);
        let sheet = author.and_then(|session| self.sheets.get(&session));
        let (Some(context), Some((sheet, _))) = (judged, sheet) else {
            return;
        };
        let accepted = matches!(verdict, Verdict::Accept(_));
        let done = if accepted { "aprovou" } else { "recusou" };
        let news = format!(
            "[about] O usuário {done} a proposta do contexto \"{}\".",
            context.name
        );
        sheet.update(cx, |sheet, cx| {
            sheet.learn(news, cx);
            if accepted && context.settled() {
                sheet.toggle(context.id, true, cx);
            }
        });
    }

    pub fn share(&mut self, place: Place, cx: &mut Context<Self>) {
        let contexts = self.library.contexts(place);
        for (sheet, _) in self.sheets.values() {
            if sheet.read(cx).place() == place {
                sheet.update(cx, |sheet, cx| sheet.share(&contexts, cx));
            }
        }
        cx.notify();
    }

    pub fn request(
        &mut self,
        thread: Uuid,
        context: Option<Uuid>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shelf = self.library.shelf(thread);
        let known = shelf.and_then(|shelf| {
            let mut contexts = shelf.contexts.iter();
            contexts.find(|item| Some(item.id) == context).cloned()
        });
        self.begin(thread, None, window, cx);
        let Spot::Session(_, session) = self.at else {
            return;
        };
        let Some((sheet, _)) = self.sheets.get(&session) else {
            return;
        };
        sheet.update(cx, |sheet, cx| {
            let text = match &known {
                Some(context) => format!("Muda o contexto {}: ", context.name),
                None => "Escreve um contexto sobre ".to_owned(),
            };
            if let Some(context) = &known {
                sheet.toggle(context.id, true, cx);
            }
            sheet.insert(&text, window, cx);
        });
    }
}
