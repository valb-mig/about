use std::rc::Rc;

use about_core::context::Context as Note;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::text::TextView;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::Desk;
use super::spot::Spot;
use crate::library::Shelf;
use crate::session::Field;
use crate::theme;
use crate::ui::{self, Glyph, Judge, Verdict};

pub const PANEL: Pixels = px(440.);
pub const LEAST: Pixels = px(320.);

pub struct Panel {
    context: Uuid,
    draft: Option<Draft>,
}

enum Draft {
    Text(Entity<TextareaState>),
    Proposal(Entity<TextareaState>),
}

impl Desk {
    pub fn view(&mut self, context: Uuid, cx: &mut Context<Self>) {
        self.panel = Some(Panel {
            context,
            draft: None,
        });
        cx.notify();
    }

    pub fn panel(
        &self,
        thread: Uuid,
        width: Pixels,
        corner: Pixels,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let panel = self.panel.as_ref()?;
        let shelf = self.library.shelf(thread)?;
        let context = shelf
            .contexts
            .iter()
            .find(|context| context.id == panel.context)?;
        let id = context.id;
        let writing = match &panel.draft {
            Some(Draft::Text(input)) => Some(input),
            _ => None,
        };
        let proposing = match &panel.draft {
            Some(Draft::Proposal(input)) => Some(input),
            _ => None,
        };
        let desk = cx.entity();
        let judge: Judge = Rc::new(move |verdict, window, cx| {
            desk.update(cx, |desk, cx| desk.decide(thread, id, verdict, window, cx));
        });
        let body = match writing {
            Some(input) => Some(self.editor(thread, id, input, cx)),
            None => context.settled().then(|| self.text(thread, context, cx)),
        };
        Some(
            div()
                .w(width)
                .h_full()
                .bg(rgb(theme::palette().desk))
                .rounded_br(corner)
                .child(
                    div().id("panel").size_full().overflow_y_scrollbar().child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_6()
                            .p_6()
                            .child(self.heading(shelf, context, cx))
                            .children(body)
                            .children(ui::proposal(context, proposing, &judge))
                            .child(ui::selection()),
                    ),
                ),
        )
    }

    fn heading(&self, shelf: &Shelf, context: &Note, cx: &mut Context<Self>) -> Div {
        div()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(theme::size(22.))
                            .line_height(theme::size(30.))
                            .font_bold()
                            .child(context.name.clone()),
                    )
                    .child(
                        Button::new("close")
                            .ghost()
                            .icon(Icon::from(Glyph::Close))
                            .tooltip("Fechar")
                            .on_click(cx.listener(|desk, _, _, cx| {
                                desk.panel = None;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .text_size(theme::size(14.))
                    .text_color(rgb(theme::palette().faded))
                    .child(self.users(shelf, context.id)),
            )
    }

    fn users(&self, shelf: &Shelf, context: Uuid) -> String {
        let on = shelf
            .heads
            .iter()
            .filter(|head| head.contexts.contains(&context));
        let mut names = on
            .map(|head| self.label(Spot::Session(shelf.thread.id, head.id)))
            .collect::<Vec<_>>();
        match (names.pop(), names.is_empty()) {
            (None, _) => "Nenhuma sessão usa".to_owned(),
            (Some(last), true) => format!("Ligado em {last}"),
            (Some(last), false) => format!("Ligado em {} e {last}", names.join(", ")),
        }
    }

    fn text(&self, thread: Uuid, context: &Note, cx: &mut Context<Self>) -> Div {
        let (id, text) = (context.id, context.text.clone());
        let title = format!("Remover \"{}\"?", context.name);
        let act = |id: &'static str, label: &'static str| Button::new(id).label(label);
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(ui::prose(
                TextView::markdown(ElementId::Uuid(id), text.clone()),
                theme::size(17.),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(act("request", "Pedir uma mudança").on_click(
                        cx.listener(move |desk, _, window, cx| {
                            desk.request(thread, id, window, cx)
                        }),
                    ))
                    .child(act("write", "Editar").ghost().on_click(cx.listener(
                        move |desk, _, window, cx| {
                            desk.draft(Draft::Text, text.clone(), window, cx)
                        },
                    )))
                    .child(act("discard", "Remover").ghost().on_click(cx.listener(
                        move |_, _, window, cx| {
                            let desk = cx.entity();
                            let act = move |_: &mut Window, cx: &mut App| {
                                desk.update(cx, |desk, cx| {
                                    let place = desk.library.place(thread);
                                    desk.panel = None;
                                    desk.library.drop_context(place, id);
                                    desk.share(place, cx);
                                });
                            };
                            let text =
                                "As sessões que usam este contexto deixam de contar com ele.";
                            ui::confirm(title.clone(), text, act, window, cx);
                        },
                    ))),
            )
    }

    fn editor(
        &self,
        thread: Uuid,
        id: Uuid,
        input: &Entity<TextareaState>,
        cx: &mut Context<Self>,
    ) -> Div {
        let written = input.clone();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(ui::field(
                input,
                Textarea::new(input).context_menu(|menu, _, _| menu),
            ))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("save")
                            .primary()
                            .label("Salvar")
                            .on_click(cx.listener(move |desk, _, _, cx| {
                                let place = desk.library.place(thread);
                                let text = written.read(cx).value();
                                desk.library
                                    .write(place, id, |context| context.write(&text));
                                desk.view(id, cx);
                                desk.share(place, cx);
                            })),
                    )
                    .child(
                        Button::new("cancel")
                            .ghost()
                            .label("Cancelar")
                            .on_click(cx.listener(move |desk, _, _, cx| desk.view(id, cx))),
                    ),
            )
    }

    fn draft(
        &mut self,
        kind: fn(Entity<TextareaState>) -> Draft,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = Field::note(text).open(window, cx);
        input.update(cx, |input, cx| input.focus(window, cx));
        if let Some(panel) = &mut self.panel {
            panel.draft = Some(kind(input));
        }
        cx.notify();
    }

    fn decide(
        &mut self,
        thread: Uuid,
        id: Uuid,
        verdict: Verdict,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shelf = self.library.shelf(thread);
        let context = shelf.and_then(|shelf| shelf.contexts.iter().find(|item| item.id == id));
        let Some(proposal) = context.and_then(|context| context.proposal.clone()) else {
            return;
        };
        if verdict == Verdict::Edit {
            return self.draft(Draft::Proposal, proposal.text, window, cx);
        }
        self.sheet(thread, proposal.session, window, cx);
        self.judge(self.library.place(thread), id, &verdict, cx);
        self.view(id, cx);
    }
}
