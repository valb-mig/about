use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spot {
    Nowhere,
    Thread(Uuid),
    Folder(Uuid, Uuid),
    Session(Uuid, Uuid),
}

impl Spot {
    pub fn thread(self) -> Uuid {
        match self {
            Self::Nowhere => Uuid::nil(),
            Self::Thread(thread) | Self::Folder(thread, _) | Self::Session(thread, _) => thread,
        }
    }

    pub fn id(self) -> Uuid {
        match self {
            Self::Nowhere => Uuid::nil(),
            Self::Thread(id) | Self::Folder(_, id) | Self::Session(_, id) => id,
        }
    }
}
