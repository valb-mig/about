use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, DirBuilder, File};
use std::io;
use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};

use about_core::update::Way;
use raw_window_handle::HasWindowHandle;

use super::Flag;
use super::swap::swap;

pub use std::os::unix::net::{UnixListener, UnixStream};

const PACK: &str = "about-linux-x86_64.tar.gz";
const HEIR: &str =
    r#"while kill -0 "$1" 2>/dev/null; do sleep 0.1; done; exec "$2" </dev/null >/dev/null 2>&1"#;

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

fn prefix() -> PathBuf {
    env::home_dir().unwrap_or_default().join(".local")
}

fn installed() -> PathBuf {
    prefix().join("lib/about/about")
}

pub fn way() -> Way {
    let own = env::current_exe().ok();
    match own.is_some_and(|own| installed().canonicalize().is_ok_and(|it| it == own)) {
        true => Way::Own(PACK),
        false => Way::Page,
    }
}

pub fn digest(file: &Path) -> Option<String> {
    let mut sum = command("sha256sum");
    let said = sum.stdin(File::open(file).ok()?).output().ok()?;
    let said = String::from_utf8(said.stdout).ok()?;
    said.split_whitespace().next().map(str::to_owned)
}

pub fn renew(pack: &Path) -> io::Result<()> {
    let folder = pack.parent().unwrap_or(Path::new("."));
    let fresh = folder.join("about");
    fs::remove_dir_all(&fresh).ok();
    succeed(command("tar").arg("-xzf").arg(pack).arg("-C").arg(folder))?;
    succeed(command(fresh.join("about")).arg("--version"))?;

    let (prefix, name) = (prefix(), "about.desktop");
    let bin = prefix.join("bin/about");
    let entry = fs::read_to_string(fresh.join(name))?;
    let entry = entry.replace("__BIN__", &bin.to_string_lossy());
    fs::write(fresh.join(name), entry)?;
    let icon = "icons/hicolor/scalable/apps/io.github.valb-mig.about.svg";
    let share = prefix.join("share");
    swap(&[
        (fresh.join("about.svg"), share.join(icon)),
        (fresh.join(name), share.join("applications").join(name)),
        (fresh.join("app.sh"), bin),
        (fresh.join("about"), installed()),
    ])?;

    let mut heir = command("setsid");
    heir.args(["-f", "sh", "-c", HEIR, "about"]);
    heir.arg(process::id().to_string()).arg(installed());
    succeed(&mut heir)
}

fn succeed(command: &mut Command) -> io::Result<()> {
    let quiet = command.stdin(Stdio::null()).stdout(Stdio::null());
    match quiet.stderr(Stdio::null()).status()?.success() {
        true => Ok(()),
        false => Err(io::ErrorKind::Other.into()),
    }
}
