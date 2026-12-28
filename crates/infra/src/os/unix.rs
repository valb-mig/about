use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::DirBuilder;
use std::io;
use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};

use raw_window_handle::HasWindowHandle;

use super::Flag;

pub use std::os::unix::net::{UnixListener, UnixStream};

pub fn flag(_: &impl HasWindowHandle, _: Flag) {}

pub fn pack(path: &Path) -> Vec<u8> {
    path.as_os_str().as_bytes().to_vec()
}

pub fn unpack(bytes: Vec<u8>) -> PathBuf {
    OsString::from_vec(bytes).into()
}

pub fn real(path: &Path) -> io::Result<PathBuf> {
    path.canonicalize()
}

pub fn seal(builder: &mut DirBuilder) {
    builder.mode(0o700);
}

pub fn data() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| env::home_dir().unwrap_or_default().join(".local/share"))
}

pub fn room() -> PathBuf {
    let room = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    room.filter(|room| room.is_dir())
        .unwrap_or_else(env::temp_dir)
}

pub fn own() -> PathBuf {
    format!("/proc/{}/exe", process::id()).into()
}

pub fn files(name: &str) -> [String; 1] {
    [name.to_owned()]
}

pub fn command(program: impl AsRef<OsStr>) -> Command {
    Command::new(program)
}

pub fn terminal() -> bool {
    false
}

pub fn launch(folder: Option<&Path>) -> io::Result<()> {
    let mut command = Command::new("setsid");
    command.arg("-f").arg(env::current_exe()?).args(folder);
    let quiet = command.stdin(Stdio::null()).stdout(Stdio::null());
    quiet.stderr(Stdio::null()).status().map(|_| ())
}

pub fn user() -> Option<String> {
    env::var("USER").ok()
}

pub fn photo() -> Option<PathBuf> {
    let home = env::home_dir()?;
    [".face", ".face.icon"]
        .map(|name| home.join(name))
        .into_iter()
        .find(|path| path.is_file())
}
