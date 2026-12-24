use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use about_core::archive::{Archive, Past};
use about_core::session::{Link, Turn};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Disableable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::theme;
use crate::ui::{self, ago, short};

pub const TITLE: &str = "Importar conversas";
const ABOUT: &str = "Cada uma vira uma sessão desta thread. A original continua onde está.";
const WIDTH: Pixels = px(656.);
const EDGE: Pixels = px(32.);
const ROW: Rems = theme::size(56.);

type Archives = Vec<(&'static str, Arc<dyn Archive>)>;

pub enum Choice {
    Take(Vec<(Past, Vec<Turn>)>, Option<String>),
    Cancel,
}

impl EventEmitter<Choice> for Picker {}

enum Row {
    Heading(&'static str),
    Past(Past),
}

pub struct Picker {
    archives: Archives,
    near: Vec<Past>,
    far: Vec<Past>,
    chosen: Vec<Link>,
    search: Entity<InputState>,
    finding: bool,
    taking: bool,
    work: Task<()>,
    _typing: Subscription,
}

impl Picker {
    pub fn new(
        archives: Archives,
        known: Vec<Link>,
        folders: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Procurar por título ou pasta"));
        search.update(cx, |search, cx| search.focus(window, cx));
        let typing = cx.subscribe(&search, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        let sources = archives.clone();
        let found = cx.background_spawn(async move {
            let pasts = sources.iter().flat_map(|(_, archive)| archive.list());
            let mut pasts = pasts
                .filter(|past| !known.contains(&past.link))
                .collect::<Vec<_>>();
            pasts.sort_by_key(|past| std::cmp::Reverse(past.at));
            pasts
                .into_iter()
                .partition::<Vec<_>, _>(|past| past.inside(&folders))
        });
        let work = cx.spawn(async move |picker, cx| {
            let (near, far) = found.await;
            let show = |picker: &mut Self, cx: &mut Context<Self>| {
                (picker.near, picker.far, picker.finding) = (near, far, false);
                cx.notify();
            };
            picker.update(cx, show).ok();
        });
        Self {
            archives,
            near: Vec::new(),
            far: Vec::new(),
            chosen: Vec::new(),
            search,
            finding: true,
            taking: false,
            work,
            _typing: typing,
        }
    }

    fn rows(&self, cx: &App) -> Vec<Row> {
        let search = self.search.read(cx).value();
        let part = |name, pasts: &[Past]| {
            let pasts = pasts.iter().filter(|past| past.answers(&search));
            let pasts = pasts.cloned().map(Row::Past).collect::<Vec<_>>();
            let heading = (!pasts.is_empty()).then_some(Row::Heading(name));
            heading.into_iter().chain(pasts)
        };
        let far = match self.near.is_empty() {
            true => "Todas as conversas",
            false => "Outras pastas",
        };
        part("Nas pastas desta thread", &self.near)
            .chain(part(far, &self.far))
            .collect()
    }

    fn toggle(&mut self, link: &Link, on: bool, cx: &mut Context<Self>) {
        self.chosen.retain(|chosen| chosen != link);
        if on {
            self.chosen.push(link.clone());
        }
        cx.notify();
    }

    fn take(&mut self, cx: &mut Context<Self>) {
        let pasts = self.near.iter().chain(&self.far);
        let pasts = pasts.filter(|past| self.chosen.contains(&past.link));
        let (pasts, archives) = (pasts.cloned().collect::<Vec<_>>(), self.archives.clone());
        let read = cx.background_spawn(async move {
            let (mut taken, mut loss) = (Vec::new(), None);
            for past in pasts {
                let archive = archives.iter().find(|(id, _)| *id == past.link.agent);
                match archive.map(|(_, archive)| archive.read(&past.link.id)) {
                    Some(Ok(turns)) => taken.push((past, turns)),
                    Some(Err(why)) => loss = Some(why.to_string()),
                    None => {}
                }
            }
            (taken, loss)
        });
        self.taking = true;
        self.work = cx.spawn(async move |picker, cx| {
            let (taken, loss) = read.await;
            picker
                .update(cx, |_, cx| cx.emit(Choice::Take(taken, loss)))
                .ok();
        });
        cx.notify();
    }

    fn list(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let rows = self.rows(cx).into_iter().enumerate();
        let rows = rows.skip(range.start).take(range.len());
        rows.map(|(index, row)| match row {
            Row::Heading(name) => div()
                .flex()
                .items_end()
                .h(ROW)
                .pb_2()
                .text_size(theme::size(14.))
                .font_semibold()
                .child(name)
                .into_any_element(),
            Row::Past(past) => self.past(index, past, cx).into_any_element(),
        })
        .collect()
    }

    fn past(&self, index: usize, past: Past, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let folder = past.folder.as_deref().map(short);
        let facts = folder.into_iter().chain([ago(past.at)]);
        let facts = facts.collect::<Vec<_>>().join(", ");
        Checkbox::new(("past", index))
            .w_full()
            .h(ROW)
            .py(theme::size(9.))
            .accessibility_label(past.title.clone())
            .checked(self.chosen.contains(&past.link))
            .disabled(self.taking)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(theme::size(15.))
                            .line_height(theme::size(20.))
                            .child(past.title.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(theme::size(13.))
                            .line_height(theme::size(18.))
                            .text_color(rgb(theme::palette().faded))
                            .child(facts),
                    ),
            )
            .on_change(
                cx.listener(move |picker, on: &bool, _, cx| picker.toggle(&past.link, *on, cx)),
            )
    }

    fn bar(&self, cx: &mut Context<Self>) -> Div {
        let label = match self.chosen.len() {
            _ if self.taking => "Importando…".to_owned(),
            0 => "Importar".to_owned(),
            1 => "Importar 1 conversa".to_owned(),
            count => format!("Importar {count} conversas"),
        };
        column()
            .flex()
            .justify_end()
            .gap_2()
            .py_3()
            .child(
                Button::new("cancel")
                    .label("Cancelar")
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Choice::Cancel))),
            )
            .child(
                Button::new("take")
                    .primary()
                    .disabled(self.taking || self.chosen.is_empty())
                    .label(label)
                    .on_click(cx.listener(|picker, _, _, cx| picker.take(cx))),
            )
    }
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.rows(cx).len();
        let none = match (self.finding, self.near.is_empty() && self.far.is_empty()) {
            (true, _) => "Procurando conversas…",
            (_, true) => "Nenhuma conversa para importar.",
            _ => "Nenhuma conversa com esse texto.",
        };
        let search = Input::new(&self.search).context_menu(|menu, _, _| menu);
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                column()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .pt(EDGE)
                    .pb_2()
                    .child(
                        div()
                            .text_size(theme::size(30.))
                            .line_height(theme::size(36.))
                            .font_bold()
                            .child(TITLE),
                    )
                    .child(
                        div()
                            .text_size(theme::size(14.))
                            .text_color(rgb(theme::palette().faded))
                            .child(ABOUT),
                    )
                    .child(ui::field(&self.search, search)),
            )
            .child(
                column()
                    .flex_1()
                    .min_h_0()
                    .when(count == 0, |this| {
                        this.pt_4()
                            .text_size(theme::size(15.))
                            .text_color(rgb(theme::palette().faded))
                            .child(none)
                    })
                    .when(count > 0, |this| {
                        let rows = cx.processor(|picker, range, _, cx| picker.list(range, cx));
                        this.child(uniform_list("pasts", count, rows).size_full())
                    }),
            )
            .child(self.bar(cx))
    }
}

fn column() -> Div {
    div().w_full().max_w(WIDTH + EDGE * 2.).mx_auto().px(EDGE)
}
