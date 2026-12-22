use std::path::PathBuf;
use std::rc::Rc;

use about_core::attached::add;
use about_core::context::{Context, Denied, Proposal, propose};
use about_core::profile::Profile;
use about_core::session::Head;
use about_core::store::{Kept, Place, Store};
use about_core::thread::Thread;
use uuid::Uuid;

pub struct Shelf {
    pub thread: Thread,
    pub heads: Vec<Head>,
    pub contexts: Vec<Context>,
    kept: bool,
}

impl Shelf {
    pub fn updated(&self) -> u64 {
        self.heads
            .iter()
            .map(|head| head.updated)
            .max()
            .unwrap_or(0)
    }

    pub fn mains(&self) -> impl Iterator<Item = &Head> {
        self.heads.iter().filter(|head| head.origin.is_none())
    }

    pub fn branches(&self, session: Uuid) -> impl Iterator<Item = &Head> {
        self.heads.iter().filter(move |head| head.within(session))
    }

    pub fn within(&self, folder: Option<Uuid>) -> impl Iterator<Item = &Head> {
        self.mains().filter(move |head| {
            let real = head.folder.filter(|id| self.thread.holds(*id));
            real == folder
        })
    }
}

pub struct Library {
    pub store: Rc<dyn Store>,
    pub profile: Profile,
    pub profiles: Vec<Profile>,
    pub shelves: Vec<Shelf>,
    pub loss: Option<String>,
}

impl Library {
    pub fn open(store: Rc<dyn Store>) -> Self {
        let profile = Profile::new("Geral", 0);
        let mut library = Self {
            store,
            profiles: vec![profile.clone()],
            profile,
            shelves: Vec::new(),
            loss: None,
        };
        match library.store.profiles() {
            Ok(profiles) if profiles.is_empty() => {
                library.keep(library.store.save_profile(&library.profile));
            }
            Ok(profiles) => {
                let current = library.store.current();
                let known = profiles.iter().find(|item| Some(item.id) == current);
                library.profile = known.unwrap_or(&profiles[0]).clone();
                library.profiles = profiles;
            }
            Err(loss) => library.loss = Some(loss.to_string()),
        }
        library.load();
        library
    }

    pub fn switch(&mut self, id: Uuid) {
        let Some(profile) = self.profiles.iter().find(|profile| profile.id == id) else {
            return;
        };
        self.profile = profile.clone();
        self.shelves.clear();
        self.load();
        if self.loss.is_none() {
            self.keep(self.store.save_current(id));
        }
    }

    pub fn save_profile(&mut self, profile: &Profile) {
        self.keep(self.store.save_profile(profile));
        match self.profiles.iter_mut().find(|item| item.id == profile.id) {
            Some(known) => known.clone_from(profile),
            None => self.profiles.push(profile.clone()),
        }
        if self.profile.id == profile.id {
            self.profile.clone_from(profile);
        }
    }

    pub fn drop_profile(&mut self, id: Uuid) {
        self.profiles.retain(|profile| profile.id != id);
        self.keep(self.store.discard_profile(id));
    }

    pub fn place(&self, thread: Uuid) -> Place {
        Place {
            profile: self.profile.id,
            thread,
        }
    }

    pub fn shelf(&self, thread: Uuid) -> Option<&Shelf> {
        self.shelves.iter().find(|shelf| shelf.thread.id == thread)
    }

    pub fn head(&self, thread: Uuid, session: Uuid) -> Option<&Head> {
        self.shelf(thread)?
            .heads
            .iter()
            .find(|head| head.id == session)
    }

    pub fn recent(&self) -> Option<Uuid> {
        self.shelves
            .iter()
            .max_by_key(|shelf| shelf.updated())
            .map(|shelf| shelf.thread.id)
    }

    pub fn add_thread(&mut self, name: &str) -> Uuid {
        let thread = Thread::new(name);
        let id = thread.id;
        self.shelves.push(Shelf {
            thread,
            heads: Vec::new(),
            contexts: Vec::new(),
            kept: false,
        });
        id
    }

    pub fn thread_at(&mut self, path: PathBuf) -> Uuid {
        let known = self
            .shelves
            .iter()
            .find(|shelf| shelf.thread.attached.contains(&path));
        if let Some(shelf) = known {
            return shelf.thread.id;
        }
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let id = self.add_thread(&name);
        self.edit(id, |thread| add(&mut thread.attached, path));
        id
    }

    pub fn add_session(&mut self, thread: Uuid, folder: Option<Uuid>) -> Option<Uuid> {
        self.add_head(thread, Head::new(folder))
    }

    pub fn add_head(&mut self, thread: Uuid, head: Head) -> Option<Uuid> {
        let id = head.id;
        self.shelf_mut(thread)?.heads.push(head);
        Some(id)
    }

    pub fn edit<T>(&mut self, thread: Uuid, change: impl FnOnce(&mut Thread) -> T) -> Option<T> {
        let shelf = self.shelf_mut(thread)?;
        let result = change(&mut shelf.thread);
        self.save_thread(thread);
        Some(result)
    }

    pub fn revise(&mut self, thread: Uuid, session: Uuid, change: impl FnOnce(&mut Head)) {
        let place = self.place(thread);
        let Some(shelf) = self.shelf_mut(thread) else {
            return;
        };
        let Some(head) = shelf.heads.iter_mut().find(|head| head.id == session) else {
            return;
        };
        change(head);
        if head.excerpt.is_some() {
            let head = head.clone();
            self.keep(self.store.save_session(place, &head));
        }
    }

    pub fn note(&mut self, thread: Uuid, fresh: &Head) {
        if let Some(shelf) = self.shelf_mut(thread)
            && let Some(head) = shelf.heads.iter_mut().find(|head| head.id == fresh.id)
        {
            head.clone_from(fresh);
            if !shelf.kept {
                self.save_thread(thread);
            }
        }
    }

    pub fn drop_thread(&mut self, thread: Uuid) {
        self.shelves.retain(|shelf| shelf.thread.id != thread);
        self.keep(self.store.discard_thread(self.place(thread)));
    }

    pub fn drop_session(&mut self, thread: Uuid, session: Uuid) {
        if let Some(shelf) = self.shelf_mut(thread) {
            shelf.heads.retain(|head| head.id != session);
        }
        self.keep(self.store.discard_session(self.place(thread), session));
    }

    pub fn contexts(&mut self, place: Place) -> Vec<Context> {
        self.store.contexts(place).unwrap_or_else(|loss| {
            self.loss = Some(loss.to_string());
            Vec::new()
        })
    }

    pub fn propose(
        &mut self,
        place: Place,
        on: &[Uuid],
        name: &str,
        proposal: Proposal,
    ) -> Result<(), Denied> {
        let context = propose(&self.contexts(place), on, name, proposal)?;
        self.save_context(place, &context);
        Ok(())
    }

    pub fn write(
        &mut self,
        place: Place,
        context: Uuid,
        change: impl FnOnce(&mut Context),
    ) -> Option<Context> {
        let known = self.contexts(place);
        let mut context = known.into_iter().find(|item| item.id == context)?;
        change(&mut context);
        if context.settled() || context.proposal.is_some() {
            self.save_context(place, &context);
        } else {
            self.drop_context(place, context.id);
        }
        Some(context)
    }

    pub fn drop_context(&mut self, place: Place, context: Uuid) {
        self.keep(self.store.discard_context(place, context));
        self.recall(place);
    }

    fn save_context(&mut self, place: Place, context: &Context) {
        self.keep(self.store.save_context(place, context));
        self.recall(place);
    }

    fn recall(&mut self, place: Place) {
        let contexts = self.contexts(place);
        if place.profile == self.profile.id
            && let Some(shelf) = self.shelf_mut(place.thread)
        {
            shelf.contexts = contexts;
        }
    }

    fn load(&mut self) {
        let threads = match self.store.threads(self.profile.id) {
            Ok(threads) => threads,
            Err(loss) => {
                self.loss = Some(loss.to_string());
                return;
            }
        };
        for thread in threads {
            let heads = self.store.sessions(self.place(thread.id));
            let heads = heads.unwrap_or_else(|loss| {
                self.loss = Some(loss.to_string());
                Vec::new()
            });
            let contexts = self.contexts(self.place(thread.id));
            self.shelves.push(Shelf {
                thread,
                heads,
                contexts,
                kept: true,
            });
        }
    }

    fn save_thread(&mut self, id: Uuid) {
        let Some(shelf) = self.shelf(id) else { return };
        let saved = self.store.save_thread(self.profile.id, &shelf.thread);
        let kept = saved.is_ok();
        self.keep(saved);
        if let Some(shelf) = self.shelf_mut(id) {
            shelf.kept = kept;
        }
    }

    fn shelf_mut(&mut self, thread: Uuid) -> Option<&mut Shelf> {
        self.shelves
            .iter_mut()
            .find(|shelf| shelf.thread.id == thread)
    }

    fn keep(&mut self, saved: Kept<()>) {
        self.loss = saved.err().map(|loss| loss.to_string());
    }
}
