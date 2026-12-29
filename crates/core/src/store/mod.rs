use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::agent::Tuning;
use crate::context::Context;
use crate::frame::Frame;
use crate::profile::Profile;
use crate::session::{Head, Turn};
use crate::thread::Thread;
use crate::tone::Tone;
use crate::update::Marks;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Place {
    pub profile: Uuid,
    pub thread: Uuid,
}

#[derive(Debug, thiserror::Error)]
#[error("não deu para usar {path}: {why}")]
pub struct Loss {
    pub path: String,
    pub why: String,
}

pub type Kept<T> = Result<T, Loss>;

pub trait Store {
    fn profiles(&self) -> Kept<Vec<Profile>>;
    fn current(&self) -> Option<Uuid>;
    fn zoom(&self) -> Option<u16>;
    fn tone(&self) -> Tone;
    fn glass(&self) -> Option<u8>;
    fn frame(&self) -> Option<Frame>;
    fn marks(&self) -> Marks;
    fn room(&self, tuning: &Tuning) -> Option<u64>;
    fn threads(&self, profile: Uuid) -> Kept<Vec<Thread>>;
    fn sessions(&self, place: Place) -> Kept<Vec<Head>>;
    fn contexts(&self, place: Place) -> Kept<Vec<Context>>;
    fn turns(&self, place: Place, session: Uuid) -> Kept<Vec<Turn>>;

    fn draft(&self, place: Place, session: Uuid, topic: Option<Uuid>) -> String;
    fn pasted(&self, place: Place, session: Uuid) -> Kept<Vec<PathBuf>>;

    fn save_profile(&self, profile: &Profile) -> Kept<()>;
    fn save_current(&self, profile: Uuid) -> Kept<()>;
    fn save_zoom(&self, zoom: u16) -> Kept<()>;
    fn save_tone(&self, tone: Tone) -> Kept<()>;
    fn save_glass(&self, glass: u8) -> Kept<()>;
    fn save_frame(&self, frame: &Frame) -> Kept<()>;
    fn save_marks(&self, marks: &Marks) -> Kept<()>;
    fn save_room(&self, tuning: &Tuning, size: u64) -> Kept<()>;
    fn save_thread(&self, profile: Uuid, thread: &Thread) -> Kept<()>;
    fn save_session(&self, place: Place, head: &Head) -> Kept<()>;
    fn save_context(&self, place: Place, context: &Context) -> Kept<()>;
    fn paste_image(&self, place: Place, session: Uuid, kind: &str, bytes: &[u8]) -> Kept<PathBuf>;
    fn keep_image(&self, place: Place, session: Uuid, image: &Path) -> Kept<PathBuf>;
    fn copy_image(&self, place: Place, session: Uuid, image: &Path) -> Kept<PathBuf>;
    fn append(&self, place: Place, session: Uuid, turns: &[Turn]) -> Kept<()>;

    fn save_draft(&self, place: Place, session: Uuid, topic: Option<Uuid>, text: &str) -> Kept<()>;

    fn discard_profile(&self, profile: Uuid) -> Kept<()>;
    fn discard_thread(&self, place: Place) -> Kept<()>;
    fn discard_context(&self, place: Place, context: Uuid) -> Kept<()>;
    fn discard_image(&self, image: &Path) -> Kept<()>;
    fn discard_session(&self, place: Place, session: Uuid) -> Kept<()>;
}
