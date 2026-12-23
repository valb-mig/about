use std::path::PathBuf;

use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thread {
    pub id: Uuid,
    pub name: String,
    pub folders: Vec<Folder>,
    pub attached: Vec<PathBuf>,
    pub caller: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    pub id: Uuid,
    pub name: String,
}

impl Thread {
    pub fn new(name: &str) -> Self {
        Self {
            id: Uuid::now_v7(),
            name: name.to_owned(),
            folders: Vec::new(),
            attached: Vec::new(),
            caller: None,
        }
    }

    pub fn fold(&mut self, name: &str) -> Uuid {
        let folder = Folder {
            id: Uuid::now_v7(),
            name: name.to_owned(),
        };
        let id = folder.id;
        self.folders.push(folder);
        id
    }

    pub fn folder(&mut self, id: Uuid) -> Option<&mut Folder> {
        self.folders.iter_mut().find(|folder| folder.id == id)
    }

    pub fn holds(&self, folder: Uuid) -> bool {
        self.folders.iter().any(|item| item.id == folder)
    }
}
