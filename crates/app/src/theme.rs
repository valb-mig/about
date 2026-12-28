use std::borrow::Cow;
use std::cell::Cell;

use about_core::agent::{Face, Skin};
use about_core::tone::Tone;
use gpui_kit::base::input::CursorBlink;
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::*;

pub const USER: &str = "Schibsted Grotesk";
pub const AGENT: &str = "Source Serif 4";
pub const CODE: &str = "JetBrains Mono";

const TEXT: f32 = 16.;
const MONO: f32 = 13.;
const PLAIN: u16 = 100;
const LEAST: u16 = 70;
const MOST: u16 = 160;

const SHADE: u32 = 0x00000099;

const HAZE: u8 = 7;
pub const CLEAREST: u8 = 50;

const EMOJI: &str = if cfg!(windows) {
    "Segoe UI Emoji"
} else {
    "Noto Color Emoji"
};

pub const CLOSING: u32 = 0xC42B1C;
pub const CLOSED: u32 = 0xFFFFFF;

pub const BACKING: u32 = 0x181818;

pub const KEY: u32 = 0xFFFFFF26;
pub const KEY_LINE: u32 = 0xFFFFFF4D;

pub struct Palette {
    mode: ThemeMode,
    pub tints: [u32; 6],
    pub paper: u32,
    pub desk: u32,
    pub rim: u32,
    pub brush: u32,
    pub hover: u32,
    pub hover_soft: u32,
    pub raised: u32,
    pub chosen: u32,
    pub line: u32,
    pub ink: u32,
    pub graphite: u32,
    pub faded: u32,
    pub dim: u32,
    pub pencil: u32,
    pub pencil_soft: u32,
    pub pencil_wash: u32,
    pub veil: u32,
    pub fill: u32,
    pub pressed: u32,
    pub key_edge: u32,
    pub ring: u32,
    pub work: u32,
    pub work_soft: u32,
    pub work_firm: u32,
    pub added: u32,
    pub removed: u32,
}

pub const LIGHT: Palette = Palette {
    mode: ThemeMode::Light,
    tints: [0x87929D, 0x1F5E57, 0x96355F, 0x8A5200, 0x5B4BB0, 0x3B6E22],
    paper: 0xFFFFFF,
    desk: 0xEFF1F3,
    rim: 0x14202B1F,
    brush: 0x14202B12,
    hover: 0xE1E5E9,
    hover_soft: 0xF8F9FA,
    raised: 0xFFFFFFCC,
    chosen: 0xEFF1F3,
    line: 0xD9DEE3,
    ink: 0x14202B,
    graphite: 0x3D4A56,
    faded: 0x596671,
    dim: 0xA9B4BE,
    pencil: 0x2450C4,
    pencil_soft: 0xC9D7FA,
    pencil_wash: 0xE3EAFC,
    veil: 0x2450C421,
    fill: 0x2450C4,
    pressed: 0x14202B,
    key_edge: 0xC2CAD2,
    ring: 0x73736E00,
    work: 0x8A5200,
    work_soft: 0xFBF0DA,
    work_firm: 0xF4DFB6,
    added: 0x3B6E22,
    removed: 0xB3372B,
};

const DARK: Palette = Palette {
    mode: ThemeMode::Dark,
    tints: [0x8F8F8A, 0x5FA89E, 0xD07FA3, 0xD9A54A, 0x9A8CE0, 0x86B86A],
    paper: 0x181818,
    desk: 0x0E0E0E,
    rim: 0xFFFFFF1A,
    brush: 0xFFFFFF12,
    hover: 0x262626,
    hover_soft: 0x1F1F1F,
    raised: 0xFFFFFF1F,
    chosen: 0x262626,
    line: 0x303030,
    ink: 0xEDEDEB,
    graphite: 0xC4C4C0,
    faded: 0x969691,
    dim: 0x5C5C58,
    pencil: 0x7C9FF7,
    pencil_soft: 0x2C3F75,
    pencil_wash: 0x1E2A4A,
    veil: 0x7C9FF740,
    fill: 0x3561D8,
    pressed: 0x2450C4,
    key_edge: 0x4A4A47,
    ring: 0x73736EFF,
    work: 0xD9A54A,
    work_soft: 0x38331F,
    work_firm: 0x4A4326,
    added: 0x86B86A,
    removed: 0xE5786D,
};

thread_local! {
    static WORN: Cell<&'static Palette> = const { Cell::new(&LIGHT) };
}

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

struct Chosen(Tone);

impl Global for Chosen {}

struct Glass(u8);

impl Global for Glass {}

pub fn palette() -> &'static Palette {
    WORN.get()
}

pub fn skin(face: &Face) -> Skin {
    match palette().mode {
        ThemeMode::Light => face.light,
        ThemeMode::Dark => face.dark,
    }
}

pub fn tone(cx: &App) -> Tone {
    cx.try_global::<Chosen>()
        .map(|chosen| chosen.0)
        .unwrap_or_default()
}

pub fn glass(cx: &App) -> u8 {
    cx.try_global::<Glass>().map_or(HAZE, |glass| glass.0)
}

pub fn glaze(glass: u8, cx: &mut App) {
    cx.set_global(Glass(glass.min(CLEAREST)));
    cx.refresh_windows();
}

pub fn pane(cx: &App) -> Rgba {
    rgb(palette().desk).alpha(1. - f32::from(glass(cx)) / 100.)
}

pub fn dress(tone: Tone, cx: &mut App) {
    let mode = match tone {
        Tone::System => cx.window_appearance().into(),
        Tone::Light => ThemeMode::Light,
        Tone::Dark => ThemeMode::Dark,
    };
    WORN.set(match mode {
        ThemeMode::Light => &LIGHT,
        ThemeMode::Dark => &DARK,
    });
    cx.set_global(Chosen(tone));
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| paint(theme, palette()));
    resize(zoom(cx), cx);
}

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
    dress(Tone::default(), cx);
}

pub fn unseen() -> Hsla {
    rgb(palette().pencil).alpha(0.001).into()
}

fn paint(theme: &mut Theme, palette: &Palette) {
    theme.font_family = USER.into();
    theme.mono_font_family = CODE.into();
    theme.radius = px(6.);
    theme.radius_lg = px(10.);
    theme.window_radius = px(10.);
    theme.title_bar = rgb(palette.paper).into();
    theme.title_bar_border = rgb(palette.paper).into();
    theme.background = rgb(palette.paper).into();
    theme.foreground = rgb(palette.ink).into();
    theme.muted = rgb(palette.desk).into();
    theme.muted_foreground = rgb(palette.faded).into();
    theme.border = rgb(palette.line).into();
    theme.accent = rgb(palette.hover).into();
    theme.accent_foreground = rgb(palette.ink).into();
    theme.caret = unseen();
    theme.cursor_blink = CursorBlink::steady();
    theme.selection = rgb(palette.pencil_soft).into();
    theme.ring = rgb(palette.pencil).into();
    theme.link = rgb(palette.pencil).into();
    theme.primary = rgb(palette.fill).into();
    theme.primary_hover = rgb(palette.pressed).into();
    theme.primary_active = rgb(palette.pressed).into();
    theme.primary_foreground = rgb(LIGHT.paper).into();
    theme.button_primary = rgb(palette.fill).into();
    theme.button_primary_hover = rgb(palette.pressed).into();
    theme.button_primary_active = rgb(palette.pressed).into();
    theme.button_primary_foreground = rgb(LIGHT.paper).into();
    theme.slider_bar = rgb(palette.fill).into();
    theme.slider_thumb = rgb(LIGHT.paper).into();
    if theme.is_dark() {
        deepen(theme, palette);
    }
}

fn deepen(theme: &mut Theme, palette: &Palette) {
    theme.popover = rgb(palette.paper).into();
    theme.popover_foreground = rgb(palette.ink).into();
    theme.table = rgb(palette.paper).into();
    theme.table_head = rgb(palette.hover_soft).into();
    theme.table_head_foreground = rgb(palette.faded).into();
    theme.table_row_border = rgb(palette.line).into();
    theme.tab_bar_segmented = rgb(palette.line).into();
    theme.tab_foreground = rgb(palette.faded).into();
    theme.tab_active_foreground = rgb(palette.ink).into();
    theme.input = rgb(palette.key_edge).into();
    theme.overlay = rgba(SHADE).into();
}
