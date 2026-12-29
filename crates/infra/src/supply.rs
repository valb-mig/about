use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use about_core::update::{Asset, Notes, Release, Slip, Supply, Version, Way};
use serde::Deserialize;

use crate::os;

const RELEASES: &str = "https://api.github.com/repos/valb-mig/about/releases?per_page=30";
const PAUSE: Duration = Duration::from_millis(100);
const PATIENCE: &str = "20";

#[derive(Deserialize)]
struct ReleaseRecord {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    body: Option<String>,
    #[serde(default)]
    assets: Vec<AssetRecord>,
}

#[derive(Deserialize)]
struct AssetRecord {
    name: String,
    browser_download_url: String,
    size: u64,
    digest: Option<String>,
}

pub struct Github {
    way: Way,
    folder: PathBuf,
}

impl Github {
    pub fn new(way: Way, folder: PathBuf) -> Self {
        Self { way, folder }
    }
}

pub fn read(text: &str) -> Vec<Release> {
    let records: Vec<ReleaseRecord> = serde_json::from_str(text).unwrap_or_default();
    let public = records.into_iter().filter(|it| !it.draft && !it.prerelease);
    public
        .filter_map(|record| {
            let assets = record.assets.into_iter().map(|asset| Asset {
                name: asset.name,
                url: asset.browser_download_url,
                size: asset.size,
                digest: asset.digest,
            });
            Some(Release {
                version: Version::read(&record.tag_name)?,
                page: record.html_url,
                notes: Notes::read(&record.body.unwrap_or_default()),
                assets: assets.collect(),
            })
        })
        .collect()
}

impl Supply for Github {
    fn way(&self) -> Way {
        self.way
    }

    fn releases(&self) -> Vec<Release> {
        let said = os::command("curl")
            .args(["-fsSL", "--max-time", PATIENCE, RELEASES])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output();
        said.map(|said| read(&String::from_utf8_lossy(&said.stdout)))
            .unwrap_or_default()
    }

    fn fetch(
        &self,
        asset: &Asset,
        told: &dyn Fn(u64),
        halted: &AtomicBool,
    ) -> Result<PathBuf, Slip> {
        let file = self.folder.join(&asset.name);
        fs::create_dir_all(&self.folder).map_err(|_| Slip::Fetch)?;
        fs::remove_file(&file).ok();
        let mut curl = os::command("curl")
            .args(["-fsSL", "--connect-timeout", PATIENCE, "-o"])
            .arg(&file)
            .arg(&asset.url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| Slip::Fetch)?;
        let drop = |slip| {
            fs::remove_file(&file).ok();
            Err(slip)
        };
        let done = loop {
            if halted.load(Ordering::Relaxed) {
                curl.kill().ok();
                curl.wait().ok();
                return drop(Slip::Halted);
            }
            told(fs::metadata(&file).map_or(0, |file| file.len()));
            match curl.try_wait() {
                Ok(None) => thread::sleep(PAUSE),
                Ok(Some(status)) => break status.success(),
                Err(_) => break false,
            }
        };
        if !done {
            return drop(Slip::Fetch);
        }
        let wanted = asset.digest.as_deref();
        let wanted = wanted.and_then(|digest| digest.strip_prefix("sha256:"));
        let same = wanted.is_some_and(|wanted| {
            os::digest(&file).is_some_and(|found| found.eq_ignore_ascii_case(wanted))
        });
        if same { Ok(file) } else { drop(Slip::Digest) }
    }

    fn apply(&self, file: &Path) -> Result<(), Slip> {
        os::renew(file).map_err(|_| Slip::Apply)
    }

    fn sweep(&self) {
        fs::remove_dir_all(&self.folder).ok();
    }
}
