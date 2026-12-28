use std::path::PathBuf;
use std::time::{Duration, Instant};

use about_core::drift::Drift;
use about_infra::git;
use gpui_kit::component::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::files::row;
use super::{Glyph, short};
use crate::theme;

const PACE: Duration = Duration::from_secs(3);
const REST: u32 = 20;

struct Watch {
    drift: Drift,
    _task: Task<()>,
}

impl Watch {
    fn new(path: PathBuf, cx: &mut Context<Self>) -> Self {
        let task = cx.spawn(async move |watch, cx| {
            loop {
                let folder = path.clone();
                let look = async move {
                    let start = Instant::now();
                    (git::drift(&folder).unwrap_or_default(), start.elapsed())
                };
                let (drift, took) = cx.background_executor().spawn(look).await;
                let told = watch.update(cx, |watch, cx| {
                    if watch.drift != drift {
                        watch.drift = drift;
                        cx.notify();
                    }
                });
                if told.is_err() {
                    break;
                }
                let pause = PACE.max(took * REST);
                cx.background_executor().timer(pause).await;
            }
        });
        Self {
            drift: Drift::default(),
            _task: task,
        }
    }
}

#[derive(IntoElement)]
pub struct Folder {
    pub path: PathBuf,
    pub group: SharedString,
    pub loose: bool,
}

impl RenderOnce for Folder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { path, group, loose } = self;
        let glyph = match git::rooted(&path) {
            true => Glyph::Repository,
            false => Glyph::Folder,
        };
        let label = short(&path);
        let watch = window.use_keyed_state(group.clone(), cx, |_, cx| Watch::new(path, cx));
        let drift = watch.read(cx).drift;
        let palette = theme::palette();
        let marks = [
            ("added", "+", drift.added, palette.added),
            ("changed", "~", drift.changed, palette.work),
            ("removed", "\u{2212}", drift.removed, palette.removed),
        ];
        let marks = marks.into_iter().filter(|(_, _, count, _)| *count > 0);
        let marks = marks.map(|(id, sign, count, color)| {
            div()
                .id(id)
                .test_support()
                .text_color(rgb(color))
                .child(format!("{sign}{count}"))
        });
        row(glyph, label).when(drift != Drift::default(), |this| {
            this.child(
                div()
                    .flex()
                    .flex_none()
                    .gap(px(6.))
                    .text_size(theme::size(12.))
                    .font_medium()
                    .when(loose, |this| {
                        this.group_hover(group, |style| style.invisible())
                    })
                    .children(marks),
            )
        })
    }
}
