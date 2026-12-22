use gpui_kit::component::Icon;

#[derive(Clone, Copy, PartialEq)]
pub enum Glyph {
    Folder,
    Opened,
    File,
    Stop,
    Pause,
    Play,
    Thread,
    Session,
    Branch,
    Down,
    Right,
    Left,
    Plus,
    Attach,
    Switch,
    Check,
    Gear,
    Close,
    Sidebar,
    Request,
}

impl From<Glyph> for Icon {
    fn from(glyph: Glyph) -> Self {
        Icon::empty().data(match glyph {
            Glyph::Folder => include_bytes!("../../../../assets/icons/pasta.svg").as_slice(),
            Glyph::Opened => include_bytes!("../../../../assets/icons/pasta-aberta.svg"),
            Glyph::File => include_bytes!("../../../../assets/icons/arquivo.svg"),
            Glyph::Pause => include_bytes!("../../../../assets/icons/pausar.svg"),
            Glyph::Play => include_bytes!("../../../../assets/icons/retomar.svg"),
            Glyph::Stop => include_bytes!("../../../../assets/icons/parar.svg"),
            Glyph::Thread => include_bytes!("../../../../assets/icons/thread.svg"),
            Glyph::Session => include_bytes!("../../../../assets/icons/sessao.svg"),
            Glyph::Branch => include_bytes!("../../../../assets/icons/subsessao.svg"),
            Glyph::Down => include_bytes!("../../../../assets/icons/aberto.svg"),
            Glyph::Right => include_bytes!("../../../../assets/icons/fechado.svg"),
            Glyph::Left => include_bytes!("../../../../assets/icons/anterior.svg"),
            Glyph::Plus => include_bytes!("../../../../assets/icons/mais.svg"),
            Glyph::Switch => include_bytes!("../../../../assets/icons/trocar.svg"),
            Glyph::Check => include_bytes!("../../../../assets/icons/atual.svg"),
            Glyph::Gear => include_bytes!("../../../../assets/icons/ajustes.svg"),
            Glyph::Close => include_bytes!("../../../../assets/icons/fechar.svg"),
            Glyph::Sidebar => include_bytes!("../../../../assets/icons/lateral.svg"),
            Glyph::Request => include_bytes!("../../../../assets/icons/pedido.svg"),
            Glyph::Attach => include_bytes!("../../../../assets/icons/anexar.svg"),
        })
    }
}
