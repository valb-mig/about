use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::Desk;
use super::spot::Spot;
use crate::session::{Request, Sheet, question, replies};
use crate::theme;
use crate::ui::{self, Glyph};

const BEHIND: usize = 2;
const STAIR: Pixels = px(10.);

impl Desk {
    pub fn requests(&self, cx: &App) -> Vec<(Entity<Sheet>, Request)> {
        let fleet = self.fleet.read(cx);
        let queue = fleet.queue().iter().filter_map(|(session, ask)| {
            let sheet = fleet.sheet(*session)?;
            let place = sheet.read(cx).place();
            let spot = Spot::Session(place.thread, *session);
            let root = self.parent(spot).unwrap_or(spot);
            if place.profile != self.library.profile.id || !self.scope.holds(root) {
                return None;
            }
            let requests = sheet.read(cx).requests().into_iter();
            let request = { requests }.find(|request| request.ask.id == *ask)?;
            Some((sheet, request))
        });
        queue.collect()
    }

    pub fn stack(&self, cx: &mut Context<Self>) -> Option<Div> {
        let requests = self.requests(cx);
        let count = requests.len();
        let (sheet, request) = requests.into_iter().next()?;
        let id = SharedString::from(format!("request-{}", request.ask.id));
        let behind = (count - 1).min(BEHIND);
        let stairs = (1..=behind).rev().map(|step| {
            let inset = STAIR * step as f32;
            card()
                .absolute()
                .top(STAIR * (behind - step) as f32)
                .left(inset)
                .right(inset)
                .h(px(48.))
        });
        Some(
            div()
                .relative()
                .flex_none()
                .mx_3()
                .pt(STAIR * behind as f32)
                .children(stairs)
                .child(ui::rise(id, self.front(&sheet, request, count, cx))),
        )
    }

    fn front(
        &self,
        sheet: &Entity<Sheet>,
        request: Request,
        count: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        let (place, session) = (sheet.read(cx).place(), sheet.read(cx).head().id);
        let spot = Spot::Session(place.thread, session);
        let (allow, deny) = replies(&request.ask.step);
        let key = SharedString::from(request.ask.id.clone());
        let mono = cx.theme().mono_font_family.clone();
        let button = |id: &'static str, label: &'static str, allow: bool| {
            let (sheet, request) = (sheet.clone(), request.clone());
            Button::new(id)
                .small()
                .label(label)
                .on_click(move |event, _, cx| {
                    if event.click_count() < 2 {
                        sheet.update(cx, |sheet, cx| sheet.respond(&request, allow, cx));
                    }
                })
        };
        card()
            .relative()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(theme::size(12.))
                    .text_color(rgb(theme::FADED))
                    .child(
                        Icon::from(Glyph::Request)
                            .size(theme::size(14.))
                            .text_color(rgb(theme::PENCIL)),
                    )
                    .child(
                        div()
                            .id("request-session")
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .cursor_pointer()
                            .hover(|style| style.text_color(rgb(theme::PENCIL)))
                            .child(self.label(spot))
                            .on_click(
                                cx.listener(move |desk, _, window, cx| desk.go(spot, window, cx)),
                            ),
                    )
                    .when(count > 1, |this| {
                        this.child(div().flex_none().child(format!("1 de {count}")))
                    }),
            )
            .child(
                div()
                    .text_size(theme::size(14.))
                    .line_height(theme::size(19.))
                    .font_semibold()
                    .child(question(&request.ask.step)),
            )
            .child(
                div()
                    .id(ElementId::Name(key))
                    .max_h(px(110.))
                    .overflow_y_scroll()
                    .font_family(mono)
                    .text_size(theme::size(12.))
                    .line_height(theme::size(17.))
                    .text_color(rgb(theme::GRAPHITE))
                    .child(request.ask.detail.clone()),
            )
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(button("request-allow", allow, true).primary())
                    .child(button("request-deny", deny, false).ghost()),
            )
    }
}

fn card() -> Div {
    div()
        .rounded(px(10.))
        .border_1()
        .border_color(rgb(theme::LINE))
        .bg(rgb(theme::PAPER))
        .shadow_xs()
}
