#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static [u8],
    pub light: Skin,
    pub dark: Skin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skin {
    pub tint: u32,
    pub wash: u32,
}
