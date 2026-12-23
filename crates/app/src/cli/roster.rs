use about_core::profile::Profile;
use about_core::session::Head;
use about_core::store::{Place, Store as _};
use about_core::thread::Thread;
use about_infra::disk::Disk;
use uuid::Uuid;

pub struct Row {
    pub code: usize,
    pub profile: Profile,
    pub thread: Thread,
    pub heads: Vec<Head>,
}

impl Row {
    pub fn updated(&self) -> u64 {
        let updated = self.heads.iter().map(|head| head.updated);
        updated.max().unwrap_or(0)
    }
}

pub fn threads(disk: &Disk) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for (code, profile, thread) in disk.roster().map_err(|loss| loss.to_string())? {
        let place = Place {
            profile: profile.id,
            thread: thread.id,
        };
        let heads = disk.sessions(place).map_err(|loss| loss.to_string())?;
        rows.push(Row {
            code,
            profile,
            thread,
            heads,
        });
    }
    rows.sort_by_key(|row| row.code);
    Ok(rows)
}

pub fn thread(disk: &Disk, code: usize) -> Result<Place, String> {
    let rows = disk.roster().map_err(|loss| loss.to_string())?;
    let found = rows.into_iter().find(|(own, ..)| *own == code);
    let place = found.map(|(_, profile, thread)| Place {
        profile: profile.id,
        thread: thread.id,
    });
    place.ok_or_else(|| format!("não há thread {code}; veja as que existem com about -l"))
}

pub fn sessions(disk: &Disk, place: Place) -> Result<Vec<(usize, Head)>, String> {
    let mut heads = disk.register(place).map_err(|loss| loss.to_string())?;
    heads.sort_by_key(|(code, _)| *code);
    Ok(heads)
}

pub fn session(disk: &Disk, thread: usize, code: usize) -> Result<(Place, Head), String> {
    let place = self::thread(disk, thread)?;
    let found = sessions(disk, place)?.into_iter();
    let head = found.into_iter().find(|(own, _)| *own == code);
    let head = head.map(|(_, head)| (place, head));
    head.ok_or_else(|| {
        format!(
            "não há sessão {code} na thread {thread}; veja as que existem com about -t {thread}"
        )
    })
}

pub fn codes(disk: &Disk, place: Place, session: Uuid) -> Option<(usize, usize)> {
    let threads = disk.roster().ok()?.into_iter();
    let mut threads = threads.filter(|(_, _, thread)| thread.id == place.thread);
    let sessions = disk.register(place).ok()?.into_iter();
    let mut sessions = sessions.filter(|(_, head)| head.id == session);
    Some((threads.next()?.0, sessions.next()?.0))
}
