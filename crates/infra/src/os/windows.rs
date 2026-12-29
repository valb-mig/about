use std::env;
use std::ffi::OsStr;
use std::fs::{self, DirBuilder};
use std::io;
use std::os::windows::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::sync::OnceLock;

use about_core::update::Way;

pub use super::taskbar::flag;
pub use uds_windows::{UnixListener, UnixStream};

const SETUP: &str = "about-setup.exe";
const SCOOP: &str = "scoop update about";
const HIDDEN: u32 = 0x0800_0000;
const APART: u32 = 0x0000_0200;
const PICTURES: &str = r"C:\Users\Public\AccountPictures";
const SIZES: [&str; 3] = ["Image96", "Image192", "Image240"];

pub fn pack(path: &Path) -> Vec<u8> {
    path.to_string_lossy().into_owned().into_bytes()
}

pub fn unpack(bytes: Vec<u8>) -> PathBuf {
    String::from_utf8_lossy(&bytes).into_owned().into()
}

pub fn real(path: &Path) -> io::Result<PathBuf> {
    std::path::absolute(path)
}

pub fn seal(_: &mut DirBuilder) {}

pub fn data() -> PathBuf {
    let local = env::var_os("LOCALAPPDATA").map(PathBuf::from);
    local.unwrap_or_else(|| {
        let home = env::home_dir().unwrap_or_default();
        home.join("AppData").join("Local")
    })
}

pub fn room() -> PathBuf {
    env::temp_dir()
}

pub fn own() -> PathBuf {
    env::current_exe().unwrap_or_else(|_| "about.exe".into())
}

pub fn files(name: &str) -> [String; 2] {
    ["exe", "cmd"].map(|kind| format!("{name}.{kind}"))
}

pub fn command(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);
    command.creation_flags(HIDDEN);
    command
}

pub fn terminal() -> bool {
    window().is_some()
}

pub fn launch(folder: Option<&Path>) -> io::Result<()> {
    let mut command = Command::new(window().unwrap_or_else(own));
    command.args(folder).creation_flags(HIDDEN | APART);
    let quiet = command.stdin(Stdio::null()).stdout(Stdio::null());
    quiet.stderr(Stdio::null()).spawn().map(|_| ())
}

pub fn user() -> Option<String> {
    env::var("USERNAME").ok()
}

pub fn photo() -> Option<PathBuf> {
    static PHOTO: OnceLock<Option<PathBuf>> = OnceLock::new();
    PHOTO.get_or_init(portrait).clone()
}

fn window() -> Option<PathBuf> {
    let own = env::current_exe().ok()?;
    let bin = own.parent().filter(|folder| folder.ends_with("bin"))?;
    let window = bin.parent()?.join("about.exe");
    window.is_file().then_some(window)
}

fn portrait() -> Option<PathBuf> {
    let mut asked = command("whoami");
    let said = asked.args(["/user", "/fo", "csv", "/nh"]).output().ok()?;
    let said = String::from_utf8_lossy(&said.stdout).into_owned();
    let id = said.split('"').find(|part| part.starts_with("S-1-"))?;
    let found = fs::read_dir(Path::new(PICTURES).join(id)).ok()?;
    let found = found.flatten().map(|entry| entry.path());
    let found = found.collect::<Vec<_>>();
    SIZES.iter().find_map(|size| {
        let mut found = found.iter();
        let sized = found.find(|path| path.to_string_lossy().contains(size));
        sized.cloned()
    })
}

pub fn way() -> Way {
    let own = env::current_exe().unwrap_or_default();
    let own = own.to_string_lossy().to_lowercase();
    let home = data().join("Programs").join("about");
    let home = home.to_string_lossy().to_lowercase();
    if own.starts_with(&format!("{home}\\")) {
        Way::Own(SETUP)
    } else if own.contains(r"\scoop\apps\about\") {
        Way::Command(SCOOP)
    } else {
        Way::Page
    }
}

pub fn digest(file: &Path) -> Option<String> {
    let mut asked = command("certutil");
    let said = asked.arg("-hashfile").arg(file).arg("SHA256");
    let said = said.stdin(Stdio::null()).output().ok()?;
    let said = String::from_utf8_lossy(&said.stdout).into_owned();
    let mut lines = said.lines().map(|line| line.replace(' ', ""));
    lines.find(|line| line.len() == 64 && line.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

pub fn renew(setup: &Path) -> io::Result<()> {
    let heir = format!(
        "Wait-Process -Id {} -Timeout 30 -ErrorAction SilentlyContinue; \
         Start-Process -FilePath '{}' -ArgumentList \
         '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/REOPEN'",
        process::id(),
        setup.to_string_lossy().replace('\'', "''"),
    );
    let mut shell = Command::new("powershell");
    shell.args(["-NoProfile", "-NonInteractive", "-Command", &heir]);
    let quiet = shell.creation_flags(HIDDEN | APART).stdin(Stdio::null());
    let quiet = quiet.stdout(Stdio::null()).stderr(Stdio::null());
    quiet.spawn().map(|_| ())
}
