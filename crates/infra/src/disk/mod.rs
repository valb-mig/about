mod door;
mod file;
mod ledger;
mod letter;
mod record;

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use about_core::agent::Tuning;
use about_core::context::Context;
use about_core::frame::Frame;
use about_core::post::Post;
use about_core::profile::Profile;
use about_core::session::{Head, Turn};
use about_core::store::{Kept, Place, Store};
use about_core::thread::Thread;
use about_core::tone::Tone;
use about_core::update::Marks;
use uuid::Uuid;

use crate::os;

pub use door::{Door, Entry, Line, Visit};
pub use file::{files, loss, parent};
use record::{
    FrameRecord, HeadRecord, MarksRecord, ProfileRecord, ProposalRecord, Rooms, ThreadRecord,
    TurnRecord,
};

const CODES: &str = "codes";
const CURRENT: &str = "current";
const ZOOM: &str = "zoom";
const TONE: &str = "tone";
const GLASS: &str = "glass";
const FRAME: &str = "frame.toml";
const MARKS: &str = "update.toml";
const UPDATE: &str = "update";
const ROOMS: &str = "rooms.toml";
const TEXT: &str = "context.md";
const PROPOSAL: &str = "proposal.toml";
const DRAFT: &str = "draft.md";
const IMAGES: &str = "images";
const PASTED: &str = "pasted";

pub struct Disk {
    root: PathBuf,
}

impl Disk {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn user() -> Self {
        let own = env::var_os("ABOUT_DIR").map(PathBuf::from);
        Self::new(own.unwrap_or_else(|| os::data().join("about")))
    }

    pub fn knock(&self, folder: Option<&Path>) -> Entry {
        door::knock(&self.root, folder)
    }

    pub fn post(&self, post: &Post, wake: impl FnOnce() -> io::Result<()>) -> io::Result<Line> {
        door::post(&self.root, post, wake)
    }

    pub fn update(&self) -> PathBuf {
        self.root.join(UPDATE)
    }

    pub fn quit(&self, force: bool) -> io::Result<Option<String>> {
        door::quit(&self.root, force)
    }

    pub fn roster(&self) -> Kept<Vec<(usize, Profile, Thread)>> {
        let mut found = Vec::new();
        for profile in self.profiles()? {
            let threads = self.threads(profile.id)?.into_iter();
            found.extend(threads.map(|thread| (profile.clone(), thread)));
        }
        found.sort_by_key(|(_, thread)| thread.id);
        let ids = found.iter().map(|(_, thread)| thread.id);
        let codes = ledger::enroll(&self.root.join(CODES), &ids.collect::<Vec<_>>())?;
        let rows = codes.into_iter().zip(found);
        Ok(rows
            .map(|(code, (profile, thread))| (code, profile, thread))
            .collect())
    }

    pub fn register(&self, place: Place) -> Kept<Vec<(usize, Head)>> {
        let heads = self.sessions(place)?;
        let ids = heads.iter().map(|head| head.id).collect::<Vec<_>>();
        let codes = ledger::enroll(&self.thread(place).join(CODES), &ids)?;
        Ok(codes.into_iter().zip(heads).collect())
    }

    fn profile(&self, id: Uuid) -> PathBuf {
        self.root.join("profiles").join(id.to_string())
    }

    fn thread(&self, place: Place) -> PathBuf {
        self.profile(place.profile)
            .join("threads")
            .join(place.thread.to_string())
    }

    fn session(&self, place: Place, id: Uuid) -> PathBuf {
        self.thread(place).join("sessions").join(id.to_string())
    }

    fn context(&self, place: Place, id: Uuid) -> PathBuf {
        self.thread(place).join("contexts").join(id.to_string())
    }

    fn draft_at(&self, place: Place, session: Uuid, topic: Option<Uuid>) -> PathBuf {
        let folder = self.session(place, session);
        match topic {
            Some(topic) => folder.join("drafts").join(format!("{topic}.md")),
            None => folder.join(DRAFT),
        }
    }

    fn discard(&self, path: &Path, id: Uuid) -> Kept<()> {
        file::shift(path, &self.root.join("trash").join(id.to_string()))
    }
}

impl Store for Disk {
    fn profiles(&self) -> Kept<Vec<Profile>> {
        let found = file::list(&self.root.join("profiles"))?;
        Ok(found
            .into_iter()
            .filter_map(|(id, path)| {
                let record: ProfileRecord = file::load(&path.join("profile.toml"))?;
                let manner = file::text(&path.join("profile.md"));
                Some(record.restore(id, manner))
            })
            .collect())
    }

    fn current(&self) -> Option<Uuid> {
        Uuid::parse_str(file::text(&self.root.join(CURRENT)).trim()).ok()
    }

    fn zoom(&self) -> Option<u16> {
        file::text(&self.root.join(ZOOM)).trim().parse().ok()
    }

    fn tone(&self) -> Tone {
        record::tone(file::text(&self.root.join(TONE)).trim())
    }

    fn glass(&self) -> Option<u8> {
        file::text(&self.root.join(GLASS)).trim().parse().ok()
    }

    fn frame(&self) -> Option<Frame> {
        let record: FrameRecord = file::load(&self.root.join(FRAME))?;
        Some(record.into())
    }

    fn marks(&self) -> Marks {
        let record: Option<MarksRecord> = file::load(&self.root.join(MARKS));
        record.map(Marks::from).unwrap_or_default()
    }

    fn room(&self, tuning: &Tuning) -> Option<u64> {
        let rooms: Rooms = file::load(&self.root.join(ROOMS))?;
        rooms.get(&tuning.agent)?.get(&tuning.model).copied()
    }

    fn threads(&self, profile: Uuid) -> Kept<Vec<Thread>> {
        let found = file::list(&self.profile(profile).join("threads"))?;
        Ok(found
            .into_iter()
            .filter_map(|(id, path)| {
                let record: ThreadRecord = file::load(&path.join("thread.toml"))?;
                Some(record.restore(id))
            })
            .collect())
    }

    fn sessions(&self, place: Place) -> Kept<Vec<Head>> {
        let found = file::list(&self.thread(place).join("sessions"))?;
        Ok(found
            .into_iter()
            .filter_map(|(id, path)| {
                let record: HeadRecord = file::load(&path.join("session.toml"))?;
                Some(record.restore(id))
            })
            .collect())
    }

    fn contexts(&self, place: Place) -> Kept<Vec<Context>> {
        let found = file::list(&self.thread(place).join("contexts"))?;
        Ok(found
            .into_iter()
            .filter_map(|(id, path)| {
                let text = file::text(&path.join(TEXT));
                record::context(id, &text, file::load(&path.join(PROPOSAL)))
            })
            .collect())
    }

    fn turns(&self, place: Place, session: Uuid) -> Kept<Vec<Turn>> {
        let lines = file::lines(&self.session(place, session).join("log.jsonl"))?;
        Ok(lines
            .iter()
            .filter_map(|line| serde_json::from_str::<TurnRecord>(line).ok())
            .zip(0..)
            .scan(None, |last, (record, index)| {
                let own = Uuid::from_u64_pair(session.as_u64_pair().0, index);
                let turn = record.restore(*last, own);
                *last = Some(turn.topic);
                Some(turn)
            })
            .collect())
    }

    fn draft(&self, place: Place, session: Uuid, topic: Option<Uuid>) -> String {
        file::text(&self.draft_at(place, session, topic))
    }

    fn pasted(&self, place: Place, session: Uuid) -> Kept<Vec<PathBuf>> {
        let found = file::list(&self.session(place, session).join(PASTED))?;
        Ok(found
            .iter()
            .flat_map(|(_, folder)| file::files(folder))
            .collect())
    }

    fn save_profile(&self, profile: &Profile) -> Kept<()> {
        let path = self.profile(profile.id);
        file::save(&path.join("profile.md"), &profile.manner)?;
        file::store(&path.join("profile.toml"), &ProfileRecord::from(profile))
    }

    fn save_current(&self, profile: Uuid) -> Kept<()> {
        file::save(&self.root.join(CURRENT), format!("{profile}\n"))
    }

    fn save_zoom(&self, zoom: u16) -> Kept<()> {
        file::save(&self.root.join(ZOOM), format!("{zoom}\n"))
    }

    fn save_tone(&self, tone: Tone) -> Kept<()> {
        file::save(&self.root.join(TONE), format!("{}\n", record::word(tone)))
    }

    fn save_glass(&self, glass: u8) -> Kept<()> {
        file::save(&self.root.join(GLASS), format!("{glass}\n"))
    }

    fn save_frame(&self, frame: &Frame) -> Kept<()> {
        file::store(&self.root.join(FRAME), &FrameRecord::from(frame))
    }

    fn save_marks(&self, marks: &Marks) -> Kept<()> {
        file::store(&self.root.join(MARKS), &MarksRecord::from(marks))
    }

    fn save_room(&self, tuning: &Tuning, size: u64) -> Kept<()> {
        if self.room(tuning) == Some(size) {
            return Ok(());
        }
        let path = self.root.join(ROOMS);
        let mut rooms: Rooms = file::load(&path).unwrap_or_default();
        let models = rooms.entry(tuning.agent.clone()).or_default();
        models.insert(tuning.model.clone(), size);
        file::store(&path, &rooms)
    }

    fn save_thread(&self, profile: Uuid, thread: &Thread) -> Kept<()> {
        let place = Place {
            profile,
            thread: thread.id,
        };
        file::store(
            &self.thread(place).join("thread.toml"),
            &ThreadRecord::from(thread),
        )
    }

    fn save_session(&self, place: Place, head: &Head) -> Kept<()> {
        file::store(
            &self.session(place, head.id).join("session.toml"),
            &HeadRecord::from(head),
        )
    }

    fn save_context(&self, place: Place, context: &Context) -> Kept<()> {
        let path = self.context(place, context.id);
        if context.settled() {
            let text = format!("# {}\n\n{}\n", context.name, context.text);
            file::save(&path.join(TEXT), &text)?;
        }
        match ProposalRecord::of(context) {
            Some(record) => file::store(&path.join(PROPOSAL), &record),
            None => file::remove(&path.join(PROPOSAL)),
        }
    }

    fn paste_image(&self, place: Place, session: Uuid, kind: &str, bytes: &[u8]) -> Kept<PathBuf> {
        let folder = self.session(place, session);
        let (images, pasted) = (folder.join(IMAGES), self.pasted(place, session)?);
        let free = |name: &String| {
            !images.join(name).exists() && !pasted.iter().any(|path| path.ends_with(name))
        };
        let own = folder.join(PASTED).join(Uuid::now_v7().to_string());
        let path = (1..)
            .map(|index| format!("imagem-{index}.{kind}"))
            .find(free)
            .map_or(own.clone(), |name| own.join(name));
        file::save(&path, bytes).map(|()| path)
    }

    fn keep_image(&self, place: Place, session: Uuid, image: &Path) -> Kept<PathBuf> {
        let name = image.file_name().unwrap_or_default();
        let path = self.session(place, session).join(IMAGES).join(name);
        file::shift(image, &path)?;
        file::prune(image.parent());
        Ok(path)
    }

    fn copy_image(&self, place: Place, session: Uuid, image: &Path) -> Kept<PathBuf> {
        if !image.starts_with(&self.root) {
            return Ok(image.to_owned());
        }
        let name = image.file_name().unwrap_or_default();
        let path = self.session(place, session).join(IMAGES).join(name);
        let bytes = fs::read(image).map_err(|error| loss(image, error))?;
        file::save(&path, bytes).map(|()| path)
    }

    fn append(&self, place: Place, session: Uuid, turns: &[Turn]) -> Kept<()> {
        let lines = turns
            .iter()
            .filter_map(|turn| serde_json::to_string(&TurnRecord::from(turn)).ok())
            .collect::<Vec<_>>();
        file::append(&self.session(place, session).join("log.jsonl"), &lines)
    }

    fn save_draft(&self, place: Place, session: Uuid, topic: Option<Uuid>, text: &str) -> Kept<()> {
        let path = self.draft_at(place, session, topic);
        if text.is_empty() {
            file::remove(&path)
        } else {
            file::save(&path, text)
        }
    }

    fn discard_profile(&self, profile: Uuid) -> Kept<()> {
        self.discard(&self.profile(profile), profile)
    }

    fn discard_thread(&self, place: Place) -> Kept<()> {
        self.discard(&self.thread(place), place.thread)
    }

    fn discard_context(&self, place: Place, context: Uuid) -> Kept<()> {
        self.discard(&self.context(place, context), context)
    }

    fn discard_image(&self, image: &Path) -> Kept<()> {
        file::remove(image)?;
        file::prune(image.parent());
        Ok(())
    }

    fn discard_session(&self, place: Place, session: Uuid) -> Kept<()> {
        self.discard(&self.session(place, session), session)
    }
}
