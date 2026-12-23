use std::borrow::Cow;

use gpui_kit::base::input::CursorBlink;
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::*;

pub const USER: &str = "Schibsted Grotesk";
pub const AGENT: &str = "Source Serif 4";
pub const CODE: &str = "JetBrains Mono";

pub const TINTS: [u32; 6] = [0x87929D, 0x1F5E57, 0x96355F, 0x8A5200, 0x5B4BB0, 0x3B6E22];

const TEXT: f32 = 16.;
const MONO: f32 = 13.;
const PLAIN: u16 = 100;
const LEAST: u16 = 70;
const MOST: u16 = 160;

const EMOJI: &str = "Noto Color Emoji";

pub const PAPER: u32 = 0xFFFFFF;
pub const DESK: u32 = 0xEFF1F3;
pub const HOVER: u32 = 0xE1E5E9;
pub const HOVER_SOFT: u32 = 0xF8F9FA;
pub const LINE: u32 = 0xD9DEE3;
pub const INK: u32 = 0x14202B;
pub const GRAPHITE: u32 = 0x3D4A56;
pub const FADED: u32 = 0x596671;
pub const DIM: u32 = 0xA9B4BE;
pub const PENCIL: u32 = 0x2450C4;
pub const PENCIL_SOFT: u32 = 0xC9D7FA;
pub const PENCIL_WASH: u32 = 0xE3EAFC;
pub const KEY_EDGE: u32 = 0xC2CAD2;
pub const KEY: u32 = 0xFFFFFF26;
pub const KEY_LINE: u32 = 0xFFFFFF4D;
pub const WORK: u32 = 0x8A5200;
pub const WORK_SOFT: u32 = 0xFBF0DA;
pub const WORK_FIRM: u32 = 0xF4DFB6;

const FONTS: [&[u8]; 10] = [
    include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../../assets/fonts/JetBrainsMono-Bold.ttf"),
    include_bytes!("../../../assets/fonts/SchibstedGrotesk-Regular.ttf"),
    include_bytes!("../../../assets/fonts/SchibstedGrotesk-Medium.ttf"),
    include_bytes!("../../../assets/fonts/SchibstedGrotesk-SemiBold.ttf"),
    include_bytes!("../../../assets/fonts/SchibstedGrotesk-Bold.ttf"),
    include_bytes!("../../../assets/fonts/SourceSerif4-Regular.ttf"),
    include_bytes!("../../../assets/fonts/SourceSerif4-Italic.ttf"),
    include_bytes!("../../../assets/fonts/SourceSerif4-SemiBold.ttf"),
    include_bytes!("../../../assets/fonts/SourceSerif4-Bold.ttf"),
];

struct Zoom(u16);

impl Global for Zoom {}

pub const fn size(side: f32) -> Rems {
    rems(side / TEXT)
}

pub fn pixels(side: f32, cx: &App) -> Pixels {
    size(side).to_pixels(cx.theme().font_size)
}

pub fn zoom(cx: &App) -> u16 {
    cx.try_global::<Zoom>().map_or(PLAIN, |zoom| zoom.0)
}

pub fn resize(zoom: u16, cx: &mut App) {
    let zoom = zoom.clamp(LEAST, MOST);
    let scale = f32::from(zoom) / f32::from(PLAIN);
    cx.set_global(Zoom(zoom));
    Theme::update(cx, |theme| {
        theme.font_size = px(TEXT * scale);
        theme.mono_font_size = px(MONO * scale);
    });
}

pub fn font(family: &'static str, weight: FontWeight) -> Font {
    Font {
        family: family.into(),
        weight,
        fallbacks: Some(FontFallbacks::from_fonts(vec![EMOJI.to_owned()])),
        ..Default::default()
    }
}

pub fn install(cx: &mut App) {
    gpui_kit::base::selection_rects::collect();
    if let Err(error) = cx
        .text_system()
        .add_fonts(FONTS.map(Cow::Borrowed).to_vec())
    {
        eprintln!("about: {error}");
    }
    Theme::change(ThemeMode::Light, None, cx);
    Theme::update(cx, paint);
}

pub fn unseen() -> Hsla {
    rgb(PENCIL).alpha(0.001).into()
}

fn paint(theme: &mut Theme) {
    theme.font_family = USER.into();
    theme.mono_font_family = CODE.into();
    theme.font_size = px(TEXT);
    theme.radius = px(6.);
    theme.radius_lg = px(10.);
    theme.window_radius = px(10.);
    theme.title_bar = rgb(PAPER).into();
    theme.title_bar_border = rgb(PAPER).into();
    theme.background = rgb(PAPER).into();
    theme.foreground = rgb(INK).into();
    theme.muted = rgb(DESK).into();
    theme.muted_foreground = rgb(FADED).into();
    theme.border = rgb(LINE).into();
    theme.accent = rgb(HOVER).into();
    theme.accent_foreground = rgb(INK).into();
    theme.caret = unseen();
    theme.cursor_blink = CursorBlink::steady();
    theme.selection = rgb(PENCIL_SOFT).into();
    theme.ring = rgb(PENCIL).into();
    theme.link = rgb(PENCIL).into();
    theme.primary = rgb(PENCIL).into();
    theme.primary_hover = rgb(INK).into();
    theme.primary_active = rgb(INK).into();
    theme.primary_foreground = rgb(PAPER).into();
    theme.button_primary = rgb(PENCIL).into();
    theme.button_primary_hover = rgb(INK).into();
    theme.button_primary_active = rgb(INK).into();
    theme.button_primary_foreground = rgb(PAPER).into();
}
