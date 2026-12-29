use std::rc::Rc;

use about_core::frame::{Area, Frame};
use gpui_kit::component::{Root, TitleBar};
use gpui_kit::*;

use crate::desk::Desk;

pub fn open(
    kept: Option<Frame>,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut Context<Desk>) -> Desk + 'static,
) {
    let (display_id, window_bounds) = place(kept, cx).unzip();
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("about".into()),
            ..TitleBar::title_bar_options()
        }),
        window_bounds,
        display_id: display_id.flatten(),
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some("about".into()),
        window_background: WindowBackgroundAppearance::Blurred,
        window_min_size: Some(size(px(480.), px(400.))),
        ..TitleBar::window_options()
    };
    cx.open_window(options, move |window, cx| {
        let desk = cx.new(|cx| build(window, cx));
        cx.new(|cx| Root::new(desk, window, cx).bg(transparent_black()))
    })
    .detach_and_log_err(cx);
}

pub fn frame(window: &Window, cx: &App) -> Frame {
    let bounds = window.inner_window_bounds();
    let tiling = !window.window_controls().minimize;
    Frame {
        area: area(bounds.get_bounds()),
        maximized: !tiling && matches!(bounds, WindowBounds::Maximized(_)),
        screen: window.display(cx).and_then(|display| display.uuid().ok()),
    }
}

fn place(kept: Option<Frame>, cx: &App) -> Option<(Option<DisplayId>, WindowBounds)> {
    if kept.is_none() && cx.active_window().is_some() {
        return None;
    }
    let screens = cx.displays();
    let main = cx.primary_display();
    let back = kept.and_then(|frame| {
        let known = |screen: &&Rc<dyn PlatformDisplay>| screen.uuid().ok() == frame.screen;
        let screen = screens.iter().find(known)?;
        let room = area(screen.visible_bounds());
        let area = match main {
            Some(_) => frame.area,
            None => frame.area.centered(room),
        };
        let bounds = bounds(area.within(room)?);
        let bounds = match frame.maximized {
            true => WindowBounds::Maximized(bounds),
            false => WindowBounds::Windowed(bounds),
        };
        Some((main.is_some().then(|| screen.id()), bounds))
    });
    back.or_else(|| {
        let least = |screen: &&Rc<dyn PlatformDisplay>| {
            let size = screen.visible_bounds().size;
            f32::from(size.width) as u32 * f32::from(size.height) as u32
        };
        let id = main.as_ref().map(|screen| screen.id());
        let screen = main.or_else(|| screens.iter().min_by_key(least).cloned())?;
        let first = Area::first(area(screen.visible_bounds()));
        Some((id, WindowBounds::Windowed(bounds(first))))
    })
}

fn area(bounds: Bounds<Pixels>) -> Area {
    Area {
        x: bounds.origin.x.into(),
        y: bounds.origin.y.into(),
        width: bounds.size.width.into(),
        height: bounds.size.height.into(),
    }
}

fn bounds(area: Area) -> Bounds<Pixels> {
    Bounds::new(
        point(px(area.x), px(area.y)),
        size(px(area.width), px(area.height)),
    )
}
