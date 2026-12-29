use gpui_kit::base::input::Escape;
use gpui_kit::component::input::Input;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::fork::glyph;
use super::scope::Scope;
use super::spot::Spot;
use super::{Desk, SESSION, SIDEBAR, Sign, THREAD};
use crate::library::Shelf;
use crate::theme;
use crate::ui::{self, Glyph, Key, breathe};

const STEP: Pixels = px(18.);

impl Desk {
    pub fn sidebar(
        &self,
        corners: Corners<Pixels>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(SIDEBAR)
            .h_full()
            .bg(theme::pane(cx))
            .border_r_1()
            .border_color(rgba(theme::palette().rim))
            .rounded_tl(corners.top_left)
            .rounded_bl(corners.bottom_left)
            .child(
                heading(match self.scope {
                    Scope::Whole => "Threads",
                    Scope::Thread(_) => "Thread",
                    Scope::Session(..) => "Sessão",
                })
                .when(cfg!(windows), |this| {
                    this.window_control_area(WindowControlArea::Drag)
                }),
            )
            .child(
                div()
                    .id("tree")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_3()
                    .gap(px(2.))
                    .map(|this| self.tree(this, cx)),
            )
            .children(self.stack(cx))
            .when(self.scope == Scope::Whole, |this| {
                this.children(self.notice(cx))
            })
            .child(match self.scope {
                Scope::Whole => self.persona(cx).into_any_element(),
                _ => self.homeward(cx).into_any_element(),
            })
    }

    fn tree(&self, tree: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        match self.scope {
            Scope::Whole => {
                let shelves = self.library.shelves.iter();
                let shelves = shelves.map(|shelf| self.shelf(shelf, cx));
                tree.children(shelves.collect::<Vec<_>>()).child(
                    fresh("new-thread", "Nova thread", &THREAD)
                        .on_click(cx.listener(|desk, _, window, cx| desk.begin_thread(window, cx)))
                        .test_support(),
                )
            }
            Scope::Thread(thread) => {
                let shelf = self.library.shelf(thread);
                tree.children(shelf.map(|shelf| self.shelf(shelf, cx)))
                    .child(
                        fresh("new-inside", "Nova sessão", &SESSION)
                            .on_click(cx.listener(move |desk, _, window, cx| {
                                desk.begin(thread, None, window, cx)
                            }))
                            .test_support(),
                    )
            }
            Scope::Session(thread, session) => tree
                .children(self.leaves(thread, &[session], cx))
                .children(self.topics(cx)),
        }
    }

    fn shelf(&self, shelf: &Shelf, cx: &mut Context<Self>) -> Div {
        let id = shelf.thread.id;
        let open = !self.folded.contains(&id);
        let sign = if open {
            Sign::Quiet
        } else {
            self.signs(shelf.heads.iter().map(|head| head.id), cx)
        };
        div()
            .child(self.branch(Spot::Thread(id), Glyph::Thread, Some(open), sign, cx))
            .when(open, |this| {
                let folders = shelf.thread.folders.iter().map(|folder| {
                    let open = !self.folded.contains(&folder.id);
                    let glyph = if open { Glyph::Opened } else { Glyph::Folder };
                    let inside = shelf.within(Some(folder.id)).map(|head| head.id);
                    let inside = inside.collect::<Vec<_>>();
                    let sign = if open {
                        Sign::Quiet
                    } else {
                        self.signs(inside.iter().copied(), cx)
                    };
                    div()
                        .child(self.branch(
                            Spot::Folder(id, folder.id),
                            glyph,
                            Some(open),
                            sign,
                            cx,
                        ))
                        .when(open && !inside.is_empty(), |this| {
                            this.child(limb().children(self.leaves(id, &inside, cx)))
                        })
                });
                let folders = folders.collect::<Vec<_>>();
                let loose = shelf.within(None).map(|head| head.id).collect::<Vec<_>>();
                this.child(
                    limb()
                        .mb_2()
                        .children(self.leaves(id, &loose, cx))
                        .children(folders),
                )
            })
    }

    fn leaves(&self, thread: Uuid, sessions: &[Uuid], cx: &mut Context<Self>) -> Vec<AnyElement> {
        sessions
            .iter()
            .map(|id| {
                let sign = self.sign(*id, cx);
                let head = self.library.head(thread, *id);
                let glyph = head.map_or(Glyph::Session, glyph);
                let row = self.branch(Spot::Session(thread, *id), glyph, None, sign, cx);
                let shelf = self.library.shelf(thread);
                let inside = shelf.into_iter().flat_map(|shelf| shelf.branches(*id));
                let inside = inside.map(|head| {
                    let (spot, sign) = (Spot::Session(thread, head.id), self.sign(head.id, cx));
                    self.branch(spot, Glyph::Branch, None, sign, cx)
                });
                let inside = inside.collect::<Vec<_>>();
                div()
                    .child(row)
                    .when(!inside.is_empty(), |this| {
                        this.child(limb().children(inside))
                    })
                    .into_any_element()
            })
            .collect()
    }

    fn branch(
        &self,
        spot: Spot,
        glyph: Glyph,
        open: Option<bool>,
        sign: Sign,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let here = self.at == spot;
        let thread = matches!(spot, Spot::Thread(_));
        let id = spot.id();
        let naming = self.naming.as_ref().filter(|naming| naming.spot == spot);
        let desk = cx.entity();
        let arrow = open.map(|open| if open { Glyph::Down } else { Glyph::Right });
        let row = div()
            .id(ElementId::Uuid(id))
            .test_support()
            .flex()
            .items_center()
            .gap(px(6.))
            .h(theme::size(if thread { 36. } else { 30. }))
            .pl(px(4.) + STEP * self.depth(spot) as f32)
            .pr_2()
            .rounded(px(6.))
            .cursor_pointer()
            .text_size(theme::size(if thread { 15. } else { 14. }))
            .map(|this| match spot {
                Spot::Nowhere => this,
                Spot::Thread(_) => this.font_semibold(),
                Spot::Folder(..) => this.font_medium(),
                Spot::Session(..) => this.text_color(rgb(theme::palette().graphite)),
            })
            .when(here, |this| {
                this.bg(rgba(theme::palette().raised))
                    .shadow_xs()
                    .font_semibold()
                    .text_color(rgb(theme::palette().ink))
            })
            .when(!here, |this| {
                this.hover(|style| style.bg(rgba(theme::palette().brush)))
            })
            .child(
                div()
                    .id("arrow")
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(theme::size(14.))
                    .text_color(rgb(theme::palette().faded))
                    .children(arrow.map(|glyph| Icon::from(glyph).size(theme::size(12.))))
                    .when(arrow.is_some(), |this| {
                        this.on_click(cx.listener(move |desk, _, _, cx| {
                            cx.stop_propagation();
                            desk.flip(id, cx);
                        }))
                    }),
            )
            .child(
                Icon::from(glyph)
                    .size(theme::size(if thread { 17. } else { 15. }))
                    .text_color(rgb(match (here, thread) {
                        (true, false) => theme::palette().pencil,
                        (_, true) => theme::palette().ink,
                        _ => theme::palette().faded,
                    })),
            )
            .child(match naming {
                Some(naming) => div()
                    .flex_1()
                    .on_action(cx.listener(|desk, _: &Escape, window, cx| desk.unname(window, cx)))
                    .child(ui::field(
                        &naming.input,
                        Input::new(&naming.input)
                            .xsmall()
                            .context_menu(|menu, _, _| menu),
                    ))
                    .into_any_element(),
                None => div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(self.label(spot))
                    .into_any_element(),
            })
            .children(mark(sign))
            .on_click(cx.listener(move |desk, _, window, cx| match spot {
                Spot::Folder(..) => desk.flip(id, cx),
                _ => desk.go(spot, window, cx),
            }))
            .context_menu(move |menu, window, cx| Self::choices(&desk, spot, menu, window, cx));
        row.into_any_element()
    }

    fn depth(&self, spot: Spot) -> usize {
        let nested = usize::from(self.parent(spot).is_some());
        if !self.scope.wide() {
            return nested;
        }
        match spot {
            Spot::Nowhere | Spot::Thread(_) => 0,
            Spot::Folder(..) => 1,
            Spot::Session(thread, session) => {
                let root = self.parent(spot).map_or(session, Spot::id);
                let shelf = self.library.shelf(thread);
                let folder = self.library.head(thread, root).and_then(|head| head.folder);
                let folder = folder.filter(|id| shelf.is_some_and(|shelf| shelf.thread.holds(*id)));
                1 + usize::from(folder.is_some()) + nested
            }
        }
    }

    fn flip(&mut self, id: Uuid, cx: &mut Context<Self>) {
        if !self.folded.remove(&id) {
            self.folded.insert(id);
        }
        cx.notify();
    }
}

pub fn mark(sign: Sign) -> Option<Div> {
    let (color, text) = match sign {
        Sign::Quiet => return None,
        Sign::Working => (theme::palette().work, None),
        Sign::Paused => (theme::palette().graphite, Some("pausada")),
        Sign::Yours => (theme::palette().pencil, Some("sua vez")),
    };
    let dot = div().size(px(8.)).rounded_full().bg(rgb(color));
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .text_size(theme::size(12.))
            .font_medium()
            .text_color(rgb(color))
            .children(text)
            .child(match sign {
                Sign::Working => breathe("working", dot),
                _ => dot.into_any_element(),
            }),
    )
}

fn limb() -> Div {
    div().flex().flex_col().gap(px(1.))
}

pub fn heading(text: &'static str) -> Div {
    div()
        .px_5()
        .pt_4()
        .pb_2()
        .text_size(theme::size(13.))
        .font_medium()
        .text_color(rgb(theme::palette().graphite))
        .child(text)
}

fn fresh(id: &'static str, label: &'static str, shortcut: &'static [Key]) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .h(theme::size(32.))
        .mt_2()
        .px_2()
        .rounded(px(6.))
        .cursor_pointer()
        .text_size(theme::size(14.))
        .font_medium()
        .hover(|style| style.bg(rgba(theme::palette().brush)))
        .child(Icon::from(Glyph::Plus).size(theme::size(15.)))
        .child(label)
        .tooltip(ui::hint(label, shortcut))
}
