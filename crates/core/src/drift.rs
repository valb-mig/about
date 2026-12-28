#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drift {
    pub added: usize,
    pub changed: usize,
    pub removed: usize,
}
