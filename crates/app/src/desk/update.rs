use about_core::update::{Notes, Release, Slip, Way};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::progress::Progress;
use gpui_kit::component::{Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::requests::card;
use super::{Desk, closing};
use crate::theme;
use crate::ui;
use crate::upkeep::{Landed, State, Upkeep};

const TALL: f32 = 150.;

type Act = fn(&mut Upkeep, &mut Context<Upkeep>);

impl Desk {
    pub fn attune(window: &mut Window, cx: &mut Context<Self>) {
        let Some(upkeep) = Upkeep::held(cx) else {
            return;
        };
        cx.observe(&upkeep, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&upkeep, window, |desk, _, _: &Landed, _, cx| {
            if closing::busy(&desk.fleet, cx).is_empty() {
                swap(cx);
            }
        })
        .detach();
    }

    pub fn notice(&self, cx: &mut Context<Self>) -> Option<Div> {
        let held = Upkeep::held(cx)?;
        let upkeep = held.read(cx);
        let body = match (&upkeep.news, upkeep.offer()) {
            (Some(news), _) => self.changed(&held, news),
            (None, Some(release)) => self.offered(&held, release, cx),
            _ => return None,
        };
        Some(div().flex_none().mx_3().mt_2().child(body))
    }

    fn changed(&self, held: &Entity<Upkeep>, news: &Release) -> Div {
        let title = format!("O about foi atualizado para a {}", news.version);
        frame(title)
            .child(told(&news.notes))
            .child(act("update-read", "Entendi", held, Upkeep::read).primary())
    }

    fn offered(&self, held: &Entity<Upkeep>, release: &Release, cx: &Context<Self>) -> Div {
        let upkeep = held.read(cx);
        let size = upkeep.asset().map_or(0, |asset| asset.size);
        let fact = match &upkeep.state {
            State::Pull(done) => format!("Baixando {} de {}", mega(*done), mega(size)),
            State::Ready(_) => "Baixada. O about fecha e abre de novo para terminar.".into(),
            State::Swap => "Instalando...".into(),
            State::Fail(slip) => slip.to_string(),
            _ => match upkeep.way() {
                Way::Own(_) => format!("Você tem a {} · {}", upkeep.now, mega(size)),
                Way::Command(line) => format!("Você tem a {}. Atualize com: {line}", upkeep.now),
                Way::Page => format!("Você tem a {}", upkeep.now),
            },
        };
        let later = || act("update-later", "Depois", held, Upkeep::later).ghost();
        let row = div().flex().flex_wrap().gap_1();
        let row = match (&upkeep.state, upkeep.way()) {
            (State::Swap, _) => None,
            (State::Pull(_), _) => {
                let stop: Act = |upkeep, _| upkeep.stop();
                Some(row.child(act("update-stop", "Cancelar", held, stop).ghost()))
            }
            (State::Ready(_), _) => {
                let renew = Button::new("update-swap").small().primary();
                let renew = renew
                    .label("Reiniciar")
                    .on_click(cx.listener(|desk, _, window, cx| desk.renew(window, cx)));
                Some(row.child(renew).child(later()))
            }
            (State::Fail(slip), Way::Own(_)) if *slip != Slip::Halted => {
                let again = act("update-pull", "Tentar de novo", held, Upkeep::pull);
                Some(row.child(again.primary()).child(later()))
            }
            (_, Way::Own(_)) => {
                let pull = act("update-pull", "Atualizar", held, Upkeep::pull);
                Some(row.child(pull.primary()).child(later()))
            }
            (_, Way::Command(line)) => {
                let copy = Button::new("update-copy").small().primary();
                let copy = copy.label("Copiar comando").on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(line.into()))
                });
                Some(row.child(copy).child(later()))
            }
            (_, Way::Page) => {
                let page = release.page.clone();
                let open = Button::new("update-page").small().primary();
                let open = open
                    .label("Abrir a página")
                    .on_click(move |_, _, cx| cx.open_url(&page));
                Some(row.child(open).child(later()))
            }
        };
        let notes = Some(&release.notes).filter(|notes| !notes.is_empty());
        frame(format!("Saiu o about {}", release.version))
            .child(
                div()
                    .text_size(theme::size(13.))
                    .line_height(theme::size(18.))
                    .text_color(rgb(theme::palette().graphite))
                    .child(fact),
            )
            .when_some(share(&upkeep.state, size), |this, share| {
                let blue = rgb(theme::palette().pencil);
                this.child(Progress::new("update-share").color(blue).value(share))
            })
            .when_some(notes, |this, notes| {
                let label = if upkeep.told {
                    "Esconder o que mudou"
                } else {
                    "O que mudou"
                };
                this.child(act("update-notes", label, held, Upkeep::tell).link())
                    .when(upkeep.told, |this| this.child(told(notes)))
            })
            .children(row)
    }

    fn renew(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !closing::warn(&self.fleet, |_, cx| swap(cx), window, cx) {
            swap(cx);
        }
    }
}

fn swap(cx: &mut App) {
    if let Some(upkeep) = Upkeep::held(cx) {
        upkeep.update(cx, |upkeep, cx| upkeep.swap(cx));
    }
}

fn act(id: &'static str, label: &'static str, held: &Entity<Upkeep>, act: Act) -> Button {
    let held = held.clone();
    Button::new(id)
        .small()
        .label(label)
        .on_click(move |_, _, cx| held.update(cx, act))
}

fn frame(title: String) -> Div {
    card().flex().flex_col().items_start().gap_2().p_3().child(
        div()
            .text_size(theme::size(14.))
            .line_height(theme::size(19.))
            .font_semibold()
            .child(title),
    )
}

fn told(notes: &Notes) -> impl IntoElement + use<> {
    let part = |title: &'static str, items: &[String]| {
        let items = items.iter().map(|item| div().child(format!("· {item}")));
        let items = items.collect::<Vec<_>>();
        (!items.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().font_semibold().child(title))
                .children(items)
        })
    };
    let body = div()
        .flex()
        .flex_col()
        .gap_2()
        .text_size(theme::size(13.))
        .line_height(theme::size(18.))
        .text_color(rgb(theme::palette().graphite))
        .children(part("Novo", &notes.new))
        .children(part("Corrigido", &notes.fixed));
    div()
        .w_full()
        .child(ui::scroller("update-told", theme::size(TALL), body))
}

fn share(state: &State, size: u64) -> Option<f32> {
    match state {
        State::Pull(done) if size > 0 => Some((*done as f32 / size as f32 * 100.).min(100.)),
        _ => None,
    }
}

fn mega(size: u64) -> String {
    format!("{} MB", size.div_ceil(1_000_000))
}
