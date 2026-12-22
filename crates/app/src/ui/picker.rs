use std::env;
use std::path::{Path, PathBuf};

use about_infra::disk::{Entry, browse};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Disableable as _, Icon, Sizable as _, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Glyph, Take, short};
use crate::theme;

const HEIGHT: Pixels = px(360.);
const ROW: Pixels = px(40.);
const HEAVY: u64 = 12_000_000;
const IMAGES: [&str; 6] = ["png", "jpg", "jpeg", "webp", "gif", "svg"];
const PLACES: [&str; 6] = [
    "Downloads",
    "Imagens",
    "Pictures",
    "Documentos",
    "Documents",
    "Projects",
];

pub struct Picker {
    folder: PathBuf,
    entries: Vec<Entry>,
    chosen: Vec<PathBuf>,
    loss: Option<String>,
    filter: Entity<InputState>,
    take: Take,
    reading: Option<Task<()>>,
    _typing: Subscription,
}

impl Picker {
    pub fn new(folder: PathBuf, take: Take, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filtrar"));
        let typing = cx.subscribe_in(
            &filter,
            window,
            |picker, _, event, window, cx| match event {
                InputEvent::PressEnter { .. } => picker.confirm(window, cx),
                InputEvent::Change => cx.notify(),
                _ => {}
            },
        );
        let mut picker = Self {
            folder: PathBuf::new(),
            entries: Vec::new(),
            chosen: Vec::new(),
            loss: None,
            filter,
            take,
            reading: None,
            _typing: typing,
        };
        picker.read(folder, cx);
        picker
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.filter
            .update(cx, |filter, cx| filter.focus(window, cx));
    }

    fn enter(&mut self, folder: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.filter
            .update(cx, |filter, cx| filter.set_value("", window, cx));
        self.focus(window, cx);
        self.read(folder, cx);
    }

    fn read(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        self.folder.clone_from(&folder);
        let found = cx.background_spawn(async move { browse(&folder) });
        self.reading = Some(cx.spawn(async move |picker, cx| {
            let found = found.await;
            picker
                .update(cx, |picker, cx| {
                    (picker.entries, picker.loss) = match found {
                        Ok(entries) => (entries, None),
                        Err(why) => (Vec::new(), Some(why.to_string())),
                    };
                    cx.notify();
                })
                .ok();
        }));
        cx.notify();
    }

    fn visible(&self, cx: &App) -> Vec<Entry> {
        let filter = self.filter.read(cx).value().trim().to_lowercase();
        let entries = self.entries.iter().filter(|entry| {
            let hidden = entry.name.starts_with('.') && !filter.starts_with('.');
            !hidden && entry.name.to_lowercase().contains(&filter)
        });
        entries.cloned().collect()
    }

    fn mark(&mut self, path: &Path, cx: &mut Context<Self>) {
        let before = self.chosen.len();
        self.chosen.retain(|item| item != path);
        if self.chosen.len() == before {
            self.chosen.push(path.to_owned());
        }
        cx.notify();
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.chosen.is_empty() {
            return self.finish(window, cx);
        }
        let Some(first) = self.visible(cx).into_iter().next() else {
            return;
        };
        if first.folder {
            self.enter(first.path, window, cx);
        } else {
            self.mark(&first.path, cx);
        }
    }

    fn finish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (take, chosen) = (self.take.clone(), std::mem::take(&mut self.chosen));
        window.close_dialog(cx);
        window.defer(cx, move |_, cx| take(chosen, cx));
    }

    fn places(&self, cx: &mut Context<Self>) -> Div {
        let home = env::home_dir().unwrap_or_default();
        let known = PLACES.iter().map(|name| (*name, home.join(name)));
        let places = std::iter::once(("Home", home.clone()))
            .chain(known.filter(|(_, path)| path.is_dir()))
            .collect::<Vec<_>>();
        div()
            .flex()
            .flex_wrap()
            .children(places.into_iter().map(|(name, path)| {
                Button::new(name).ghost().small().label(name).on_click(
                    cx.listener(move |picker, _, window, cx| {
                        picker.enter(path.clone(), window, cx)
                    }),
                )
            }))
    }

    fn row(&self, index: usize, entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let marked = self.chosen.contains(&entry.path);
        let (path, folder) = (entry.path.clone(), entry.folder);
        let inside = entry.path.clone();
        let toggled = entry.path.clone();
        div()
            .id(("entry", index))
            .test_support()
            .flex()
            .items_center()
            .gap_3()
            .w_full()
            .h(ROW)
            .px_3()
            .rounded(px(6.))
            .cursor_pointer()
            .text_size(px(14.))
            .when(marked, |this| this.bg(rgb(theme::PENCIL_WASH)))
            .when(!marked, |this| {
                this.hover(|style| style.bg(rgb(theme::HOVER_SOFT)))
            })
            .child(
                Checkbox::new(("mark", index))
                    .checked(marked)
                    .on_change(cx.listener(move |picker, _: &bool, _, cx| {
                        cx.stop_propagation();
                        picker.mark(&toggled, cx)
                    })),
            )
            .child(picture(entry))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(entry.name.clone()),
            )
            .when(folder, |this| {
                this.child(
                    Button::new(("enter", index))
                        .ghost()
                        .small()
                        .icon(Icon::from(Glyph::Right))
                        .tooltip("Abrir pasta")
                        .on_click(cx.listener(move |picker, _, window, cx| {
                            cx.stop_propagation();
                            picker.enter(inside.clone(), window, cx)
                        })),
                )
            })
            .on_click(cx.listener(move |picker, event: &ClickEvent, window, cx| {
                if folder && event.click_count() == 2 {
                    picker.chosen.retain(|item| *item != path);
                    picker.enter(path.clone(), window, cx);
                } else {
                    picker.mark(&path, cx);
                }
            }))
            .into_any_element()
    }
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = self.visible(cx);
        let above = self.folder.parent().map(Path::to_owned);
        let empty = self.loss.clone().or_else(|| {
            let blank = entries.is_empty() && !self.folder.as_os_str().is_empty();
            blank.then(|| "Nada aqui.".to_owned())
        });
        let count = self.chosen.len();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.places(cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("above")
                            .small()
                            .label("Voltar")
                            .disabled(above.is_none())
                            .on_click(cx.listener(move |picker, _, window, cx| {
                                if let Some(above) = above.clone() {
                                    picker.enter(above, window, cx);
                                }
                            })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(14.))
                            .text_color(rgb(theme::GRAPHITE))
                            .child(short(&self.folder)),
                    )
                    .child(div().w(px(200.)).child(Input::new(&self.filter).small())),
            )
            .child(
                div()
                    .image_cache(retain_all("pictures"))
                    .h(HEIGHT)
                    .children(empty.map(|why| {
                        div()
                            .p_3()
                            .text_size(px(14.))
                            .text_color(rgb(theme::FADED))
                            .child(why)
                    }))
                    .child(
                        uniform_list(
                            "entries",
                            entries.len(),
                            cx.processor(move |picker, range: std::ops::Range<usize>, _, cx| {
                                range
                                    .map(|index| picker.row(index, &entries[index], cx))
                                    .collect::<Vec<_>>()
                            }),
                        )
                        .size_full(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.))
                            .text_color(rgb(theme::FADED))
                            .child(match count {
                                0 => "Clique para marcar, duplo clique abre a pasta.".to_owned(),
                                1 => "1 marcado".to_owned(),
                                _ => format!("{count} marcados"),
                            }),
                    )
                    .child(
                        Button::new("pick-cancel")
                            .label("Cancelar")
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("pick")
                            .primary()
                            .label("Anexar")
                            .disabled(count == 0)
                            .on_click(
                                cx.listener(|picker, _, window, cx| picker.finish(window, cx)),
                            ),
                    ),
            )
    }
}

fn picture(entry: &Entry) -> AnyElement {
    let kind = entry.path.extension().and_then(|kind| kind.to_str());
    let kind = kind.unwrap_or_default().to_lowercase();
    if !entry.folder && entry.size < HEAVY && IMAGES.contains(&kind.as_str()) {
        return img(entry.path.clone())
            .size(px(28.))
            .flex_none()
            .rounded(px(4.))
            .object_fit(ObjectFit::Cover)
            .into_any_element();
    }
    let glyph = if entry.folder {
        Glyph::Folder
    } else {
        Glyph::File
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.))
        .text_color(rgb(theme::FADED))
        .child(Icon::from(glyph).size(px(18.)))
        .into_any_element()
}
