use std::rc::Rc;

use about_core::session::{Head, Voice};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::fork::glyph;
use super::panel::{LEAST, PANEL};
use super::sidebar::mark;
use super::spot::Spot;
use super::{Desk, SESSION, Sign};
use crate::library::Shelf;
use crate::session::SHARED;
use crate::theme;
use crate::ui::{self, Detach, Files, Glyph, Look, Take, ago};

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
            .drag_over::<ExternalPaths>(|style, _, _, _| {
                style.bg(rgb(theme::palette().pencil_wash))
            })
            .on_drop(cx.listener(move |desk, paths: &ExternalPaths, _, cx| {
                desk.attach(thread, paths.paths().to_vec(), cx)
            }))
            .when(room > px(0.), |this| {
                let cover = self.cover(thread, room, cx).flex_none().w(room);
                this.child(ui::enter(
                    ElementId::Uuid(thread),
                    point(px(0.), px(8.)),
                    cover,
                ))
            })
            .children(panel.map(|panel| ui::enter("panel-in", point(px(24.), px(0.)), panel)))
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
                        .text_size(theme::size(14.))
                        .font_medium()
                        .text_color(rgb(theme::palette().faded))
                        .child(Icon::from(Glyph::Folder).size(theme::size(16.)))
                        .child(folder.name.clone()),
                )
                .child(self.cards(thread, &inside, card, cx))
        });
        let folders = folders.collect::<Vec<_>>();
        let extras = self.extras(shelf, MARGIN, cx);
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
                                                .text_size(theme::size(30.))
                                                .font_bold()
                                                .line_height(theme::size(36.))
                                                .child(self.label(Spot::Thread(thread))),
                                        )
                                        .child(
                                            div()
                                                .text_size(theme::size(14.))
                                                .text_color(rgb(theme::palette().faded))
                                                .child(match count {
                                                    1 => "1 sessão".to_owned(),
                                                    _ => format!("{count} sessões"),
                                                }),
                                        ),
                                )
                                .when(self.imports(), |this| {
                                    this.child(
                                        Button::new("import")
                                            .ghost()
                                            .h(theme::size(36.))
                                            .label("Importar conversas")
                                            .on_click(cx.listener(move |desk, _, window, cx| {
                                                desk.begin_import(thread, window, cx)
                                            })),
                                    )
                                })
                                .child(ui::keyed(
                                    Button::new("new-session")
                                        .primary()
                                        .label("Nova sessão")
                                        .on_click(cx.listener(move |desk, _, window, cx| {
                                            desk.begin(thread, None, window, cx)
                                        })),
                                    &SESSION,
                                )),
                        )
                        .when(!loose.is_empty(), |this| {
                            this.child(self.cards(thread, &loose, card, cx))
                        })
                        .children(folders)
                        .when(!wide, |this| this.child(self.extras(shelf, width, cx))),
                ),
            )
            .when(wide, |this| {
                this.child(
                    ui::margin("margin", left + width + SPLIT, MARGIN)
                        .child(extras.pt(EDGE).pb_8()),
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
                .text_size(theme::size(15.))
                .line_height(theme::size(22.))
                .text_color(rgb(theme::palette().graphite))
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
                Sign::Yours => theme::palette().pencil,
                _ => theme::palette().line,
            }))
            .cursor_pointer()
            .hover(|style| style.shadow_xs().bg(rgb(theme::palette().hover_soft)))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_2()
                    .text_size(theme::size(16.))
                    .line_height(theme::size(21.))
                    .font_semibold()
                    .child(
                        Icon::from(glyph(head))
                            .size(theme::size(16.))
                            .mt(px(3.))
                            .text_color(rgb(theme::palette().faded)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .line_clamp(2)
                            .text_ellipsis()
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
                    .text_size(theme::size(13.))
                    .text_color(rgb(theme::palette().faded))
                    .child(foot)
                    .children(mark(sign)),
            )
            .on_click(cx.listener(move |desk, _, window, cx| desk.go(spot, window, cx)))
            .context_menu(move |menu, window, cx| Self::choices(&desk, spot, menu, window, cx))
            .into_any_element()
    }

    fn extras(&self, shelf: &Shelf, width: Pixels, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_8()
            .when(!shelf.contexts.is_empty(), |this| {
                this.child(self.notes(shelf, cx))
            })
            .child(self.files(shelf.thread.id, width, cx))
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
                .min_h(theme::size(32.))
                .px_2()
                .mx(px(-8.))
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|style| style.bg(rgb(theme::palette().hover_soft)))
                .text_size(theme::size(15.))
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
                            .text_size(theme::size(13.))
                            .font_medium()
                            .text_color(rgb(theme::palette().pencil))
                            .child("para aprovar"),
                    )
                })
                .on_click(cx.listener(move |desk, _, _, cx| desk.view(id, cx)))
        });
        section("Contextos", "Notas que você liga em cada sessão.").children(rows)
    }

    fn files(&self, thread: Uuid, width: Pixels, cx: &mut Context<Self>) -> Div {
        let attached = self
            .library
            .shelf(thread)
            .map(|shelf| &shelf.thread.attached);
        let desk = cx.entity();
        let detach: Detach = Rc::new(move |path, cx| {
            desk.update(cx, |desk, cx| desk.detach(thread, path, cx));
        });
        let desk = cx.entity();
        let look: Look = Rc::new(move |images, index, window, cx| {
            desk.update(cx, |desk, cx| desk.look(images, index, window, cx));
        });
        let paths = attached.map_or(&[][..], |paths| paths);
        let files = Files::new("board", paths, look).detach(detach, paths, Rc::new(|_| SHARED));
        let desk = cx.entity();
        let take: Take = Rc::new(move |paths, cx| {
            desk.update(cx, |desk, cx| desk.attach(thread, paths, cx));
        });
        section("Arquivos", "Todas as sessões enxergam.")
            .when(!paths.is_empty(), |this| {
                this.child(files.groups(width).pt_2())
            })
            .child(ui::attach(false, take))
    }
}

fn section(name: &'static str, about: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap_1()
        .child(
            div()
                .text_size(theme::size(17.))
                .font_semibold()
                .child(name),
        )
        .child(
            div()
                .text_size(theme::size(13.))
                .text_color(rgb(theme::palette().faded))
                .child(about),
        )
}
