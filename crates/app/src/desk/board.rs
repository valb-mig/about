use std::path::PathBuf;
use std::rc::Rc;

use about_core::session::{Head, Voice};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::panel::{LEAST, PANEL};
use super::sidebar::mark;
use super::spot::Spot;
use super::{Desk, Sign};
use crate::library::Shelf;
use crate::theme;
use crate::ui::{self, Detach, Glyph, Take, ago};

const EDGE: Pixels = px(32.);
const GAP: Pixels = px(16.);
const CARD: Pixels = px(216.);
const MARGIN: Pixels = px(272.);
const SPLIT: Pixels = px(48.);
const WIDEST: Pixels = px(1200.);

impl Desk {
    pub fn board(&self, thread: Uuid, corner: Pixels, cx: &mut Context<Self>) -> Div {
        let all = self.room.width;
        let beside = all >= PANEL + LEAST;
        let panel = self.panel(thread, if beside { PANEL } else { all }, corner, cx);
        let room = match &panel {
            Some(_) if beside => all - PANEL,
            Some(_) => px(0.),
            None => all,
        };
        div()
            .flex()
            .size_full()
            .drag_over::<ExternalPaths>(|style, _, _, _| style.bg(rgb(theme::PENCIL_WASH)))
            .on_drop(cx.listener(move |desk, paths: &ExternalPaths, _, cx| {
                desk.attach(thread, paths.paths().to_vec(), cx)
            }))
            .when(room > px(0.), |this| {
                this.child(self.cover(thread, room, cx).flex_none().w(room))
            })
            .children(panel)
    }

    fn cover(&self, thread: Uuid, room: Pixels, cx: &mut Context<Self>) -> Div {
        let full = (room - EDGE * 2.).min(WIDEST);
        let wide = full >= CARD * 2. + GAP + SPLIT + MARGIN;
        let width = if wide { full - SPLIT - MARGIN } else { full };
        let left = (room - full) / 2.;
        let columns = ((width + GAP) / (CARD + GAP)).floor().max(1.);
        let card = (width - GAP * (columns - 1.)) / columns;
        let Some(shelf) = self.library.shelf(thread) else {
            return div();
        };
        let loose = shelf.within(None).collect::<Vec<_>>();
        let count = shelf.mains().count();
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
        let extras = self.extras(shelf, cx);
        div()
            .relative()
            .h_full()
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
                        .when(!wide, |this| this.child(self.extras(shelf, cx))),
                ),
            )
            .when(wide, |this| {
                this.child(
                    extras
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
            Sign::Paused => "pausada".to_owned(),
            _ if head.updated == 0 || head.drafted() => "rascunho".to_owned(),
            _ => ago(head.updated),
        };
        let shelf = self.library.shelf(thread);
        let foot = match shelf.map_or(0, |shelf| shelf.branches(head.id).count()) {
            0 => foot,
            1 => format!("{foot}, 1 subsessão"),
            count => format!("{foot}, {count} subsessões"),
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

    fn start(&self, thread: Uuid) -> PathBuf {
        let shelf = self.library.shelf(thread);
        let mut paths = shelf.into_iter().flat_map(|shelf| &shelf.thread.attached);
        let folder = paths.find(|path| path.is_dir());
        folder.unwrap_or(&self.desktop.home).clone()
    }

    fn extras(&self, shelf: &Shelf, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_8()
            .child(self.notes(shelf, cx))
            .child(self.files(shelf.thread.id, cx))
    }

    fn notes(&self, shelf: &Shelf, cx: &mut Context<Self>) -> Div {
        let rows = shelf.contexts.iter().map(|context| {
            let id = context.id;
            div()
                .id(ElementId::Uuid(id))
                .test_support()
                .flex()
                .items_center()
                .gap_3()
                .w_full()
                .min_h(px(32.))
                .px_2()
                .mx(px(-8.))
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|style| style.bg(rgb(theme::HOVER_SOFT)))
                .text_size(px(15.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(context.name.clone()),
                )
                .when(context.proposal.is_some(), |this| {
                    this.child(
                        div()
                            .text_size(px(13.))
                            .font_medium()
                            .text_color(rgb(theme::PENCIL))
                            .child("para aprovar"),
                    )
                })
                .on_click(cx.listener(move |desk, _, _, cx| desk.view(id, cx)))
        });
        let rows = rows.collect::<Vec<_>>();
        let about = if rows.is_empty() {
            "Peça ao agente, em qualquer sessão, para escrever o primeiro."
        } else {
            "Notas que você liga em cada sessão."
        };
        section("Contextos", about).children(rows)
    }

    fn files(&self, thread: Uuid, cx: &mut Context<Self>) -> Div {
        let attached = self
            .library
            .shelf(thread)
            .map(|shelf| &shelf.thread.attached);
        let desk = cx.entity();
        let detach: Detach = Rc::new(move |path, cx| {
            desk.update(cx, |desk, cx| desk.detach(thread, path, cx));
        });
        let rows = attached
            .map(|paths| ui::files(paths, &detach))
            .unwrap_or_default();
        let desk = cx.entity();
        let start = self.start(thread);
        let take: Take = Rc::new(move |paths, cx| {
            desk.update(cx, |desk, cx| desk.attach(thread, paths, cx));
        });
        section("Arquivos", "Todas as sessões enxergam.")
            .children(rows)
            .child(ui::attach(false, start, take))
    }
}

fn section(name: &'static str, about: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap_1()
        .child(div().text_size(px(17.)).font_semibold().child(name))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(theme::FADED))
                .child(about),
        )
}
