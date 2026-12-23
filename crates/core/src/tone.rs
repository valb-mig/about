#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    System,
    #[default]
    Light,
    Dark,
}

impl Tone {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
}
