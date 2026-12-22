use std::time::{SystemTime, UNIX_EPOCH};

use about_core::session::{Head, Voice};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::sidebar::mark;
use super::spot::Spot;
use super::{Desk, Sign};
use crate::theme;
use crate::ui::{Glyph, short};

const EDGE: Pixels = px(32.);
const GAP: Pixels = px(16.);
const CARD: Pixels = px(216.);
const MARGIN: Pixels = px(272.);
const SPLIT: Pixels = px(48.);
const WIDEST: Pixels = px(1200.);

impl Desk {
    pub fn board(&self, thread: Uuid, cx: &mut Context<Self>) -> Div {
        let full = (self.room.width - EDGE * 2.).min(WIDEST);
        let wide = full >= CARD * 2. + GAP + SPLIT + MARGIN;
        let width = if wide { full - SPLIT - MARGIN } else { full };
        let left = (self.room.width - full) / 2.;
        let columns = ((width + GAP) / (CARD + GAP)).floor().max(1.);
        let card = (width - GAP * (columns - 1.)) / columns;
        let Some(shelf) = self.library.shelf(thread) else {
            return div();
        };
        let loose = shelf.within(None).collect::<Vec<_>>();
        let count = shelf.heads.len();
        let folders = shelf.thread.folders.iter().map(|folder| {
            let inside = shelf.within(Some(folder.id)).collect::<Vec<_>>();
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(px(14.))
                        .font_medium()
                        .text_color(rgb(theme::FADED))
                        .child(Icon::from(Glyph::Folder).size(px(16.)))
                        .child(folder.name.clone()),
                )
                .child(self.cards(thread, &inside, card, cx))
        });
        let folders = folders.collect::<Vec<_>>();
        let files = self.files(thread, cx);
        div()
            .relative()
            .size_full()
            .child(
                div().id("board").size_full().overflow_y_scrollbar().child(
                    div()
                        .flex()
                        .flex_col()
                        .ml(left)
                        .w(width)
                        .pt(EDGE)
                        .pb_8()
                        .gap_8()
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .flex_1()
                                        .child(
                                            div()
                                                .text_size(px(30.))
                                                .font_bold()
                                                .line_height(px(36.))
                                                .child(self.label(Spot::Thread(thread))),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(14.))
                                                .text_color(rgb(theme::FADED))
                                                .child(match count {
                                                    1 => "1 sessão".to_owned(),
                                                    _ => format!("{count} sessões"),
                                                }),
                                        ),
                                )
                                .child(
                                    Button::new("new-folder")
                                        .ghost()
                                        .icon(Icon::from(Glyph::Folder))
                                        .label("Nova pasta")
                                        .on_click(cx.listener(move |desk, _, window, cx| {
                                            desk.begin_folder(thread, window, cx)
                                        })),
                                )
                                .child(
                                    Button::new("new-session")
                                        .primary()
                                        .icon(Icon::from(Glyph::Plus))
                                        .label("Nova sessão")
                                        .on_click(cx.listener(move |desk, _, window, cx| {
                                            desk.begin(thread, None, window, cx)
                                        })),
                                ),
                        )
                        .when(!loose.is_empty(), |this| {
                            this.child(self.cards(thread, &loose, card, cx))
                        })
                        .children(folders)
                        .when(!wide, |this| this.child(self.files(thread, cx))),
                ),
            )
            .when(wide, |this| {
                this.child(
                    files
                        .absolute()
                        .top(EDGE)
                        .left(left + width + SPLIT)
                        .w(MARGIN),
                )
            })
    }

    fn cards(&self, thread: Uuid, heads: &[&Head], width: Pixels, cx: &mut Context<Self>) -> Div {
        let mut heads = heads.to_vec();
        heads.sort_by_key(|head| std::cmp::Reverse(head.updated));
        div().flex().flex_wrap().gap(GAP).children(
            heads
                .into_iter()
                .map(|head| self.card(thread, head, width, cx)),
        )
    }

    fn card(&self, thread: Uuid, head: &Head, width: Pixels, cx: &mut Context<Self>) -> AnyElement {
        let spot = Spot::Session(thread, head.id);
        let sign = self.sign(head.id, cx);
        let desk = cx.entity();
        let excerpt = head.excerpt.as_ref().map(|(voice, text)| {
            let family = match voice {
                Voice::User => theme::USER,
                Voice::Agent => theme::AGENT,
            };
            div()
                .font(theme::font(family, FontWeight::NORMAL))
                .text_size(px(15.))
                .line_height(px(22.))
                .text_color(rgb(theme::GRAPHITE))
                .line_clamp(5)
                .text_ellipsis()
                .child(text.replace('\n', " "))
        });
        let foot = match sign {
            Sign::Working => "trabalhando".to_owned(),
            _ if head.updated == 0 || head.drafted() => "rascunho".to_owned(),
            _ => ago(head.updated),
        };
        div()
            .id(ElementId::NamedInteger(
                "card".into(),
                head.id.as_u64_pair().1,
            ))
            .flex()
            .flex_col()
            .gap_2()
            .w(width)
            .min_h(px(188.))
            .p_4()
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(match sign {
                Sign::Yours => theme::PENCIL,
                _ => theme::LINE,
            }))
            .cursor_pointer()
            .hover(|style| style.shadow_xs().bg(rgb(theme::HOVER_SOFT)))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_2()
                    .text_size(px(16.))
                    .line_height(px(21.))
                    .font_semibold()
                    .child(
                        Icon::from(Glyph::Session)
                            .size(px(16.))
                            .mt(px(3.))
                            .text_color(rgb(theme::FADED)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .line_clamp(2)
                            .child(self.label(spot)),
                    ),
            )
            .children(excerpt)
            .child(
                div()
                    .flex()
                    .justify_between()
                    .mt_auto()
                    .pt_2()
                    .text_size(px(13.))
                    .text_color(rgb(theme::FADED))
                    .child(foot)
                    .children(mark(sign)),
            )
            .on_click(cx.listener(move |desk, _, window, cx| desk.go(spot, window, cx)))
            .context_menu(move |menu, window, cx| Self::choices(&desk, spot, menu, window, cx))
            .into_any_element()
    }

    fn files(&self, thread: Uuid, cx: &mut Context<Self>) -> Div {
        let attached = self
            .library
            .shelf(thread)
            .map(|shelf| &shelf.thread.attached);
        let rows = attached
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(index, path)| {
                let glyph = if path.is_dir() {
                    Glyph::Folder
                } else {
                    Glyph::File
                };
                let path = path.clone();
                let desk = cx.entity();
                div()
                    .id(("file", index))
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_2()
                    .min_h(px(28.))
                    .text_size(px(13.))
                    .text_color(rgb(theme::GRAPHITE))
                    .child(Icon::from(glyph).size(px(16.)))
                    .child(div().flex_1().min_w_0().truncate().child(short(&path)))
                    .context_menu(move |menu, _, _| {
                        let (desk, path) = (desk.clone(), path.clone());
                        menu.item(
                            gpui_kit::component::menu::PopupMenuItem::new("Desanexar").on_click(
                                move |_, _, cx| {
                                    desk.update(cx, |desk, cx| desk.detach(thread, &path, cx));
                                },
                            ),
                        )
                    })
            });
        let rows = rows.collect::<Vec<_>>();
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap_1()
            .child(div().text_size(px(17.)).font_semibold().child("Arquivos"))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(theme::FADED))
                    .child("Todas as sessões enxergam."),
            )
            .children(rows)
            .child(
                Button::new("attach")
                    .ghost()
                    .icon(Icon::from(Glyph::Attach))
                    .label("Anexar")
                    .on_click(
                        cx.listener(move |desk, _, window, cx| desk.attach(thread, window, cx)),
                    ),
            )
    }
}

fn ago(at: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .unwrap_or_default();
    match now.saturating_sub(at) / 60 {
        0 => "agora".to_owned(),
        minutes @ 1..60 => format!("há {minutes} min"),
        minutes @ 60..1440 => format!("há {} h", minutes / 60),
        minutes @ 1440..2880 => format!("ontem, há {} h", minutes / 60),
        minutes => format!("há {} dias", minutes / 1440),
    }
}
