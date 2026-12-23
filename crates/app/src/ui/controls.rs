use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::theme;

const WIDTH: Pixels = px(46.);

pub fn controls(height: Pixels, window: &Window) -> Div {
    let (grow, label) = match window.is_maximized() {
        true => (IconName::WindowRestore, "Restaurar"),
        false => (IconName::WindowMaximize, "Maximizar"),
    };
    let (hover, ink) = (theme::palette().hover, theme::palette().ink);
    let plain = |icon, label, area| control(icon, label, area, height, hover, ink);
    div()
        .flex()
        .flex_none()
        .child(plain(
            IconName::WindowMinimize,
            "Minimizar",
            WindowControlArea::Min,
        ))
        .child(plain(grow, label, WindowControlArea::Max))
        .child(control(
            IconName::WindowClose,
            "Fechar",
            WindowControlArea::Close,
            height,
            theme::CLOSING,
            theme::CLOSED,
        ))
}

fn control(
    icon: IconName,
    label: &'static str,
    area: WindowControlArea,
    height: Pixels,
    hover: u32,
    ink: u32,
) -> Stateful<Div> {
    div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .flex()
        .items_center()
        .justify_center()
        .w(WIDTH)
        .h(height)
        .text_color(rgb(theme::palette().ink))
        .hover(move |style| style.bg(rgb(hover)).text_color(rgb(ink)))
        .window_control_area(area)
        .child(Icon::new(icon).small())
}
