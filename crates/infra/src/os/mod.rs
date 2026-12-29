#[cfg(unix)]
mod swap;
#[cfg(windows)]
mod taskbar;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::*;
#[cfg(windows)]
pub use windows::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bar {
    #[default]
    Empty,
    Working,
    Paused,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seal {
    #[default]
    Bare,
    Fresh,
    Asks(usize),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flag {
    pub bar: Bar,
    pub seal: Seal,
}
