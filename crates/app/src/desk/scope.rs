use uuid::Uuid;

use super::spot::Spot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Whole,
    Thread(Uuid),
    Session(Uuid, Uuid),
}

impl Scope {
    pub fn of(spot: Spot) -> Self {
        match spot {
            Spot::Session(thread, session) => Self::Session(thread, session),
            spot => Self::Thread(spot.thread()),
        }
    }

    pub fn wide(self) -> bool {
        !matches!(self, Self::Session(..))
    }

    pub fn holds(self, root: Spot) -> bool {
        match self {
            Self::Whole => true,
            Self::Thread(thread) => root.thread() == thread,
            Self::Session(thread, session) => root == Spot::Session(thread, session),
        }
    }
}
