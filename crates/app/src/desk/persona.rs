use about_core::profile::Profile;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::popover::{Popover, PopoverState};
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::form::{Form, Verdict};
use super::page::Page;
use super::spot::Spot;
use super::{Desk, SIDEBAR};
use crate::theme;
use crate::ui::{self, Glyph};
use crate::upkeep::Upkeep;

type Act = Box<dyn Fn(&mut Desk, &mut Window, &mut Context<Desk>)>;

impl Desk {
    pub fn persona(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let desk = cx.entity();
        div().p_3().child(
            Popover::new("personas")
                .anchor(Anchor::BottomLeft)
                .trigger(
                    Button::new("persona")
                        .ghost()
                        .w_full()
                        .h(theme::size(48.))
                        .justify_start()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .w(SIDEBAR - px(48.))
                                .child(ui::user().flex_1())
                                .child(tint(&self.library.profile))
                                .child(
                                    div()
                                        .max_w(px(110.))
                                        .truncate()
                                        .text_size(theme::size(13.))
                                        .font_normal()
                                        .text_color(rgb(theme::palette().graphite))
                                        .child(self.library.profile.name.clone()),
                                )
                                .child(Icon::from(Glyph::Switch).size(theme::size(14.))),
                        ),
                )
                .content(move |_, _, cx| Self::personas(&desk, cx)),
        )
    }

    fn personas(desk: &Entity<Self>, cx: &mut Context<PopoverState>) -> Div {
        let library = &desk.read(cx).library;
        let here = library.profile.id;
        let mut rows = library
            .profiles
            .iter()
            .map(|profile| {
                let id = profile.id;
                let lead = tint(profile).into_any_element();
                let act: Act =
                    Box::new(move |desk, window, cx| desk.become_profile(id, window, cx));
                (
                    ElementId::Uuid(id),
                    lead,
                    profile.name.clone(),
                    id == here,
                    act,
                )
            })
            .collect::<Vec<_>>();
        let extra = |id: &'static str, glyph: Glyph, label: &str, act: Act| {
            let lead = Icon::from(glyph).size(theme::size(16.)).into_any_element();
            (id.into(), lead, label.to_owned(), false, act)
        };
        rows.push(extra(
            "new-profile",
            Glyph::Plus,
            "Novo perfil",
            Box::new(|desk, window, cx| desk.new_profile(window, cx)),
        ));
        let held = Upkeep::held(cx);
        if let Some(version) = held.as_ref().and_then(|held| held.read(cx).waits()) {
            rows.push(extra(
                "update-show",
                Glyph::Enter,
                &format!("Atualizar para a {version}"),
                Box::new(|_, _, cx| {
                    if let Some(held) = Upkeep::held(cx) {
                        held.update(cx, Upkeep::show);
                    }
                }),
            ));
        }
        rows.push(extra(
            "edit-profile",
            Glyph::Gear,
            "Configurar perfil",
            Box::new(|desk, window, cx| desk.edit_profile(window, cx)),
        ));
        let rows = rows.into_iter().map(|(id, lead, label, chosen, act)| {
            let desk = desk.clone();
            div()
                .id(id)
                .test_support()
                .flex()
                .items_center()
                .gap_2()
                .h(theme::size(36.))
                .px_2()
                .rounded(px(6.))
                .cursor_pointer()
                .text_size(theme::size(14.))
                .when(chosen, |this| {
                    this.bg(rgb(theme::palette().chosen)).font_semibold()
                })
                .hover(|style| style.bg(rgb(theme::palette().hover)))
                .child(
                    div()
                        .w(theme::size(16.))
                        .flex()
                        .justify_center()
                        .child(lead),
                )
                .child(div().flex_1().min_w_0().truncate().child(label))
                .when(chosen, |this| {
                    this.child(Icon::from(Glyph::Check).size(theme::size(15.)))
                })
                .on_click(cx.listener(move |popover, _, window, cx| {
                    popover.dismiss(window, cx);
                    desk.update(cx, |desk, cx| act(desk, window, cx));
                }))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .w(SIDEBAR - px(56.))
            .children(rows.collect::<Vec<_>>())
    }

    pub fn become_profile(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        self.page = None;
        if id == self.library.profile.id {
            cx.notify();
            return;
        }
        self.leave(None, cx);
        self.stood.insert(self.library.profile.id, self.at);
        self.library.switch(id);
        self.naming = None;
        let known = self.stood.remove(&id).filter(|spot| match *spot {
            Spot::Session(thread, session) => self.library.head(thread, session).is_some(),
            spot => self.library.shelf(spot.thread()).is_some(),
        });
        let spot = known.or_else(|| self.library.recent().map(Spot::Thread));
        self.at = Spot::Thread(id);
        match spot {
            Some(spot) => self.go(spot, window, cx),
            None => self.go(Spot::Nowhere, window, cx),
        }
    }

    pub fn new_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let used = self.library.profiles.iter().map(|profile| profile.tint);
        let used = used.collect::<Vec<_>>();
        let tint = (0..theme::palette().tints.len()).find(|tint| !used.contains(tint));
        self.open_form(Profile::new("", tint.unwrap_or(0)), true, window, cx);
    }

    pub fn edit_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_form(self.library.profile.clone(), false, window, cx);
    }

    fn open_form(
        &mut self,
        profile: Profile,
        fresh: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let crew = self.desktop.crew.clone();
        let spare = self.library.profiles.len() > 1;
        let form = cx.new(|cx| Form::new(profile, crew, fresh, spare, window, cx));
        let heard = cx.subscribe_in(&form, window, |desk, _, verdict, window, cx| {
            if !matches!(verdict, Verdict::Tone(_) | Verdict::Glass(_)) {
                desk.page = None;
            }
            match verdict {
                Verdict::Tone(tone) => {
                    theme::dress(*tone, cx);
                    desk.library.save_tone(*tone);
                }
                Verdict::Glass(glass) => desk.library.save_glass(*glass),
                Verdict::Cancel => desk.return_focus(window, cx),
                Verdict::Save(profile) => {
                    desk.library.save_profile(profile);
                    desk.become_profile(profile.id, window, cx);
                    desk.return_focus(window, cx);
                }
                Verdict::Discard => desk.drop_profile(window, cx),
            }
            cx.notify();
        });
        self.page = Some((Page::Form(form), heard));
        cx.notify();
    }

    fn drop_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let gone = self.library.profile.id;
        let next = self.library.profiles.iter().find(|item| item.id != gone);
        let Some(next) = next.map(|item| item.id) else {
            return;
        };
        self.become_profile(next, window, cx);
        self.stood.remove(&gone);
        for sheet in self.fleet.read(cx).sheets() {
            if sheet.read(cx).profile() == gone {
                self.forget(sheet.read(cx).head().id, cx);
            }
        }
        self.library.drop_profile(gone);
    }
}

fn tint(profile: &Profile) -> Div {
    let tints = theme::palette().tints;
    let color = tints.get(profile.tint).copied().unwrap_or(tints[0]);
    div()
        .flex_none()
        .size(px(10.))
        .rounded(px(3.))
        .bg(rgb(color))
}
