//! Linux launchers. Steam accepts a URI even when its client is already open. In that
//! case the process we spawn is a messenger, not the game or the Big Picture window.
//! Heroic and Lutris hand a second start to their running instance in the same way.

use std::{
    env,
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    os::unix::{
        fs::{FileExt, MetadataExt, OpenOptionsExt, PermissionsExt},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::OnceLock,
    time::{Duration, Instant},
};

use super::command;

const STEAM: &str = "com.valvesoftware.Steam";
const NATIVE_STEAM: [&str; 3] = ["steam", "steam-runtime", "steam-native"];
const HEROIC: &str = "com.heroicgameslauncher.hgl";
const LUTRIS: &str = "net.lutris.Lutris";
const SHARED_FLATPAKS: [&str; 3] = [STEAM, HEROIC, LUTRIS];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Steam,
    Game(u32),
    Program { path: PathBuf, args: Vec<String> },
}

fn executable(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|p| p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0))
}

fn same_program(path: &Path, detected: &Path) -> bool {
    // Snap and Firejail pick the app from the name of the link, so links which
    // merely end at the same dispatcher are different programs.
    let dispatcher = |real: &Path| real.file_name().is_some_and(|name| name == "snap" || name == "firejail");
    path == detected
        || matches!((path.canonicalize(), detected.canonicalize()), (Ok(a), Ok(b)) if a == b && !dispatcher(&a))
}

/// Flatpak's export wrapper is a script which runs that app. It is reached as
/// `exports/bin/ID`, or through another link to the real `export/bin/ID` file.
fn flatpak_export(path: &Path, id: &str) -> bool {
    let inside = |file: &Path, directory: &str| {
        file.file_name() == Some(OsStr::new(id)) && file.parent().is_some_and(|p| p.ends_with(directory))
    };
    inside(path, "exports/bin") || path.canonicalize().is_ok_and(|real| inside(&real, "export/bin"))
}

fn native_steam_path(path: &Path, resolve: impl Fn(&str) -> Option<PathBuf>) -> bool {
    NATIVE_STEAM.into_iter().filter_map(resolve).any(|program| same_program(path, &program))
}

/// A launcher selected via a symlink or Flatpak export is still the shared Steam
/// client. Don't identify unrelated programs by filename or start a client
/// during discovery.
pub fn is_steam_path(path: &Path) -> bool {
    native_steam_path(path, executable) || flatpak_export(path, STEAM)
}

/// Whether a chosen file only names an already detected launcher again.
pub fn is_alias(path: &Path, detected: &Target) -> bool {
    let Target::Program { path: program, args } = detected else { return false };
    match args.as_slice() {
        [] => same_program(path, program),
        [run, id] if run == "run" => flatpak_export(path, id),
        _ => false,
    }
}

/// Starting one of these may only hand over to an instance the user already has
/// open. Its exit says nothing about the session, and it is never ours to stop.
fn shared_client(path: &Path, args: &[String], resolve: impl Fn(&str) -> Option<PathBuf>) -> bool {
    // `flatpak run` options come before the application ID.
    let flatpak_run = matches!(args, [run, rest @ ..] if run == "run"
        && rest.iter().find(|a| !a.starts_with('-')).is_some_and(|app| SHARED_FLATPAKS.contains(&app.as_str())));
    NATIVE_STEAM
        .into_iter()
        .chain(["heroic", "lutris"])
        .filter_map(&resolve)
        .any(|program| same_program(path, &program))
        || SHARED_FLATPAKS.into_iter().any(|id| flatpak_export(path, id))
        || flatpak_run && resolve("flatpak").is_some_and(|program| same_program(path, &program))
}

/// Query installed apps, not permission overrides or stale data left after uninstall.
fn flatpaks() -> Vec<String> {
    if executable("flatpak").is_none() {
        return Vec::new();
    }
    command::run("flatpak", &["list".into(), "--app".into(), "--columns=application".into()])
        .map(|list| list.lines().map(|s| s.trim().to_owned()).collect())
        .unwrap_or_default()
}

fn flatpak_target(installed: &[String], id: &str) -> Option<Target> {
    if !installed.iter().any(|app| app == id) {
        return None;
    }
    Some(Target::Program { path: executable("flatpak")?, args: vec!["run".into(), id.into()] })
}

/// One entry per app, preferring the native installation. No .desktop Exec lines
/// are interpreted and no user config or launcher is executed during discovery.
pub fn detected_programs() -> Vec<(&'static str, Target)> {
    let installed = flatpaks();
    [("Heroic Games Launcher", "heroic", HEROIC), ("Lutris", "lutris", LUTRIS)]
        .into_iter()
        .filter_map(|(label, name, id)| {
            let target = executable(name)
                .map(|path| Target::Program { path, args: Vec::new() })
                .or_else(|| flatpak_target(&installed, id))?;
            Some((label, target))
        })
        .collect()
}

// Match the exact commands returned by discovery. For example, a custom
// /opt/game/heroic or "flatpak run some.other.App" must not borrow a logo.
fn icon_names(target: &Target, resolve: impl Fn(&str) -> Option<PathBuf>) -> Option<[&'static str; 2]> {
    let (id, flatpak) = match target {
        Target::Steam => (STEAM, false),
        Target::Game(_) => return None,
        Target::Program { path, args } => {
            let name = path.file_name()?.to_str()?;
            let command = match (name, args.as_slice()) {
                ("heroic", []) => (HEROIC, false),
                ("lutris", []) => (LUTRIS, false),
                ("flatpak", [run, app]) if run == "run" => (app.as_str(), true),
                _ => return None,
            };
            if resolve(name).as_deref() != Some(path.as_path()) {
                return None;
            }
            command
        }
    };
    let mut names = match id {
        STEAM => ["steam.png", "com.valvesoftware.Steam.png"],
        HEROIC => ["heroic.png", "com.heroicgameslauncher.hgl.png"],
        LUTRIS => ["lutris.png", "net.lutris.Lutris.png"],
        _ => return None,
    };
    if flatpak {
        names.reverse();
    }
    Some(names)
}

fn icon_roots(home: Option<PathBuf>, data: Option<PathBuf>, dirs: Option<OsString>) -> Vec<PathBuf> {
    let local = home.filter(|p| p.is_absolute()).map(|h| h.join(".local/share"));
    let data = data.filter(|p| p.is_absolute()).or_else(|| local.clone());
    let mut roots = Vec::new();
    let mut add = |path: PathBuf| {
        if !roots.contains(&path) {
            roots.push(path);
        }
    };
    if let Some(data) = data {
        add(data.clone());
        add(data.join("flatpak/exports/share"));
    }
    if let Some(local) = local {
        add(local.join("flatpak/exports/share"));
    }
    let dirs = dirs.unwrap_or_default();
    let mut system = env::split_paths(&dirs).filter(|p| p.is_absolute()).take(32).peekable();
    if system.peek().is_none() {
        add("/usr/local/share".into());
        add("/usr/share".into());
    }
    for path in system {
        add(path);
    }
    add("/var/lib/flatpak/exports/share".into());
    roots
}

fn bounded_png(path: &Path) -> bool {
    // Flatpak exports are symlinks. Inspect the opened file and never block on
    // a FIFO. Leave image decoding to GPUI after checking the PNG envelope.
    let Ok(mut file) = File::options().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY).open(path) else {
        return false;
    };
    let Ok(info) = file.metadata() else { return false };
    if !info.is_file() || !(57..=4 * 1024 * 1024).contains(&info.len()) {
        return false;
    }
    let mut header = [0; 29];
    if file.read_exact(&mut header).is_err() || &header[..16] != b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR" {
        return false;
    }
    let dimension = |offset: usize| u32::from_be_bytes(header[offset..offset + 4].try_into().unwrap());
    let mut end = [0; 12];
    (1..=1024).contains(&dimension(16))
        && (1..=1024).contains(&dimension(20))
        && header[26] == 0
        && header[27] == 0
        && header[28] <= 1
        && file.seek(SeekFrom::End(-12)).is_ok()
        && file.read_exact(&mut end).is_ok()
        && &end == b"\0\0\0\0IEND\xaeB\x60\x82"
}

fn find_icon(roots: &[PathBuf], names: [&str; 2]) -> Option<PathBuf> {
    // Fixed paths only. Never walk the entire icon theme or parse .desktop Exec fields.
    for root in roots {
        let hicolor = root.join("icons/hicolor");
        if hicolor.is_dir() {
            for size in [256, 512, 128, 1024, 96, 64, 48, 32, 24, 16] {
                let apps = hicolor.join(format!("{size}x{size}/apps"));
                if let Some(icon) = names.map(|name| apps.join(name)).into_iter().find(|p| bounded_png(p)) {
                    return Some(icon);
                }
            }
        }
        let pixmaps = root.join("pixmaps");
        if let Some(icon) = names.map(|name| pixmaps.join(name)).into_iter().find(|p| bounded_png(p)) {
            return Some(icon);
        }
    }
    None
}

/// Called during inventory, never during painting. Cache only the XDG search
/// order so a refresh can pick up newly installed or removed applications.
pub fn icon(target: &Target) -> Option<PathBuf> {
    static ROOTS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    let names = icon_names(target, executable)?;
    let roots = ROOTS.get_or_init(|| {
        icon_roots(
            env::var_os("HOME").map(PathBuf::from),
            env::var_os("XDG_DATA_HOME").map(PathBuf::from),
            env::var_os("XDG_DATA_DIRS"),
        )
    });
    find_icon(roots, names)
}

#[derive(Debug)]
struct SteamInstall {
    program: PathBuf,
    flatpak: bool,
    root: Option<PathBuf>,
}

fn find_root(home: &Path, xdg: Option<&Path>, flatpak: bool) -> Option<PathBuf> {
    let base = if flatpak { home.join(".var/app").join(STEAM) } else { home.to_owned() };
    let data =
        if flatpak { Some(base.join("data/Steam")) } else { xdg.filter(|p| p.is_absolute()).map(|p| p.join("Steam")) };
    [base.join(".steam/root"), base.join(".steam/steam"), base.join(".local/share/Steam")]
        .into_iter()
        .chain(data)
        .chain([base.join(".steam/debian-installation"), base.join(".local/share/steam")])
        .find(|path| path.join("steamapps").is_dir())
}

/// Use exactly the same installation for game discovery, launches and the session log.
/// Prefer an initialized Flatpak over a native launcher that has never run.
fn steam() -> Option<SteamInstall> {
    let home = env::var_os("HOME").map(PathBuf::from).filter(|p| p.is_absolute());
    let xdg = env::var_os("XDG_DATA_HOME").map(PathBuf::from);
    let root = |flatpak| home.as_deref().and_then(|h| find_root(h, xdg.as_deref(), flatpak));
    let native = NATIVE_STEAM.into_iter().find_map(executable).map(|program| SteamInstall {
        program,
        flatpak: false,
        root: root(false),
    });
    if native.as_ref().is_some_and(|s| s.root.is_some()) {
        return native;
    }
    if let Some(program) = executable("flatpak") {
        let data = root(true);
        if (native.is_none() || data.is_some()) && flatpaks().iter().any(|id| id == STEAM) {
            return Some(SteamInstall { program, flatpak: true, root: data });
        }
    }
    native
}

pub fn steam_dir() -> Option<PathBuf> {
    steam()?.root
}

impl SteamInstall {
    fn command(&self, game: Option<u32>) -> Command {
        let mut cmd = Command::new(&self.program);
        if self.flatpak {
            cmd.args(["run", STEAM]);
        }
        match game {
            Some(id) => cmd.arg(format!("steam://rungameid/{id}")),
            None => cmd.arg("steam://open/bigpicture"),
        };
        cmd
    }
}

const LOG_CHUNK: usize = 64 * 1024;
const CHECKPOINT: usize = 128;

struct LogFile {
    file: File,
    identity: (u64, u64),
    offset: u64,
    // Verify a small suffix even when a truncate and rewrite has already
    // passed the old EOF between two polls. Never print log contents.
    tail: Vec<u8>,
}

impl LogFile {
    fn open(path: &Path, skip_history: bool) -> io::Result<Self> {
        let file = File::options().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY).open(path)?;
        let info = file.metadata()?;
        if !info.is_file() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let offset = if skip_history { info.len() } else { 0 };
        let len = offset.min(CHECKPOINT as u64);
        let mut tail = vec![0; len as usize];
        file.read_exact_at(&mut tail, offset - len)?;
        Ok(Self { file, identity: (info.dev(), info.ino()), offset, tail })
    }

    fn append(&mut self, partial: &mut Vec<u8>) -> io::Result<usize> {
        if !self.tail.is_empty() {
            let mut check = [0; CHECKPOINT];
            let before = self.offset - self.tail.len() as u64;
            let n = self.file.read_at(&mut check[..self.tail.len()], before)?;
            if check[..n] != self.tail[..] {
                self.offset = 0;
                self.tail.clear();
                partial.clear();
            }
        }
        let mut chunk = [0; LOG_CHUNK];
        let n = self.file.read_at(&mut chunk, self.offset)?;
        self.offset += n as u64;
        partial.extend_from_slice(&chunk[..n]);
        let suffix = &chunk[n.saturating_sub(CHECKPOINT)..n];
        self.tail.drain(..(self.tail.len() + suffix.len()).saturating_sub(CHECKPOINT));
        self.tail.extend_from_slice(suffix);
        Ok(n)
    }
}

/// Steam can create its log only after it receives the launch URI. Skip
/// history on the initial file, then follow newly created files from byte 0.
struct GameLog {
    path: PathBuf,
    file: Option<LogFile>,
    started: bool,
    start: String,
    end: String,
    partial: Vec<u8>,
}

impl GameLog {
    fn follow(root: &Path, id: u32) -> Option<Self> {
        let path = root.join("logs/gameprocess_log.txt");
        let file = match LogFile::open(&path, true) {
            Ok(file) => Some(file),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(_) => return None,
        };
        Some(Self {
            path,
            file,
            started: false,
            start: format!("AppID {id} adding PID "),
            end: format!("Remove {id} from running list"),
            partial: Vec::new(),
        })
    }

    fn ended(&mut self) -> bool {
        if let Some(file) = &mut self.file {
            // Drain the old handle before switching, even if Steam renamed it
            // between the start and exit events. Don't join partial lines from
            // two files. A complete start event still belongs to this session.
            if file.append(&mut self.partial).is_ok_and(|n| n > 0) {
                return self.consume();
            }
            let Ok(info) = self.path.metadata() else { return false };
            if file.identity == (info.dev(), info.ino()) {
                return false;
            }
        }
        let Ok(mut file) = LogFile::open(&self.path, false) else { return false };
        self.partial.clear();
        let read = file.append(&mut self.partial);
        self.file = Some(file);
        read.is_ok_and(|n| n > 0) && self.consume()
    }

    fn consume(&mut self) -> bool {
        if self.partial.is_empty() {
            return false;
        }
        let mut consumed = 0;
        for line in self.partial.split_inclusive(|b| *b == b'\n') {
            if !line.ends_with(b"\n") {
                break;
            }
            consumed += line.len();
            let text = String::from_utf8_lossy(line);
            let Some((_, message)) = text.trim_end().split_once("] ") else { continue };
            if message.starts_with(self.start.as_str()) {
                self.started = true;
            }
            if self.started && message == self.end {
                return true;
            }
        }
        self.partial.drain(..consumed);
        if self.partial.len() >= LOG_CHUNK {
            self.partial.clear();
        }
        false
    }
}

enum Watch {
    Program,
    // Only a Steam game log or an explicit stop ends these.
    Shared(Option<GameLog>),
    Ended,
}

pub struct Running {
    child: Option<Child>,
    watch: Watch,
}

enum Tracking {
    Program,
    Shared,
    Game { root: PathBuf, id: u32 },
}

pub(crate) struct Prepared {
    command: Command,
    tracking: Tracking,
}

/// Resolve the installation once before the desktop changes. In particular,
/// never block on another Flatpak query after the last cancellation check.
pub(crate) fn prepare(target: &Target) -> Result<Prepared, String> {
    match target {
        Target::Game(0) => Err("invalid Steam app ID".into()),
        Target::Steam | Target::Game(_) => {
            let install = steam().ok_or("Steam is not installed")?;
            let game = if let Target::Game(id) = target { Some(*id) } else { None };
            let command = install.command(game);
            let tracking = match (install.root, game) {
                (Some(root), Some(id)) => Tracking::Game { root, id },
                _ => Tracking::Shared,
            };
            Ok(Prepared { command, tracking })
        }
        Target::Program { path, args } => prepare_program(path, args, executable),
    }
}

fn prepare_program(
    path: &Path,
    args: &[String],
    resolve: impl Fn(&str) -> Option<PathBuf>,
) -> Result<Prepared, String> {
    if !crate::programs::executable(path) {
        return Err("Program is missing or not executable".into());
    }
    let tracking = if shared_client(path, args, resolve) { Tracking::Shared } else { Tracking::Program };
    let mut command = Command::new(path);
    command.args(args);
    Ok(Prepared { command, tracking })
}

impl Prepared {
    pub(crate) fn launch(mut self) -> Result<Running, String> {
        // Ignore Steam log activity that took place during display confirmation.
        let watch = match self.tracking {
            Tracking::Program => Watch::Program,
            Tracking::Shared => Watch::Shared(None),
            Tracking::Game { root, id } => Watch::Shared(GameLog::follow(&root, id)),
        };
        // Ctrl+C in our terminal must reach only the session. A shared client can
        // outlive us, and the program may itself spawn games that we do not own.
        let child = self
            .command
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("launch: {e}"))?;
        Ok(Running { child: Some(child), watch })
    }
}

fn stop_child(child: &mut Child) -> Result<(), String> {
    if child.try_wait().map_err(|e| e.to_string())?.is_some() {
        return Ok(());
    }
    let pid = child.id() as libc::pid_t;
    // SAFETY: this positive PID belongs to our unreaped child. No other thread
    // waits on the handle or can release this PID. Never signal the process group.
    if pid <= 0 || unsafe { libc::kill(pid, libc::SIGTERM) } != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        if child.try_wait().map_err(|e| e.to_string())?.is_some() {
            return Ok(());
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err("Program is still running after SIGTERM".into());
        }
        std::thread::sleep(remaining.min(Duration::from_millis(10)));
    }
}

impl Running {
    pub fn finished(&mut self) -> Result<bool, String> {
        if let Some(child) = &mut self.child
            && let Some(status) = child.try_wait().map_err(|e| e.to_string())?
        {
            self.child = None;
            if !status.success() {
                self.watch = Watch::Ended;
                return Err(format!("launcher: {status}"));
            }
            if matches!(self.watch, Watch::Program) {
                self.watch = Watch::Ended;
            }
        }
        if let Watch::Shared(Some(log)) = &mut self.watch
            && log.ended()
        {
            self.watch = Watch::Ended;
        }
        Ok(matches!(self.watch, Watch::Ended))
    }

    pub fn stop(&mut self) -> Result<(), String> {
        // Never kill a shared Steam, Heroic or Lutris client, or close its UI.
        // Only send a graceful termination request to the direct child we own.
        let result = match (&self.watch, &mut self.child) {
            (Watch::Program, Some(child)) => stop_child(child),
            _ => Ok(()),
        };
        self.watch = Watch::Ended;
        self.reap();
        result
    }

    fn reap(&mut self) {
        let Some(mut child) = self.child.take() else { return };
        if !matches!(child.try_wait(), Ok(Some(_))) {
            // A shared client may live for hours. Restore the desktop immediately.
            let _ = std::thread::Builder::new().name("launcher-wait".into()).spawn(move || {
                let _ = child.wait();
            });
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.reap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write, os::unix::fs::symlink};

    fn temp(label: &str) -> PathBuf {
        env::temp_dir().join(format!("cm-launch-{label}-{}", std::process::id()))
    }

    #[test]
    fn icons_require_the_detected_program_and_exact_arguments() {
        let resolve = |name: &str| Some(Path::new("/usr/bin").join(name));
        let names = |path: &str, args: &[&str]| {
            icon_names(
                &Target::Program { path: path.into(), args: args.iter().map(|a| a.to_string()).collect() },
                resolve,
            )
        };
        assert_eq!(names("/usr/bin/heroic", &[]).unwrap()[0], "heroic.png");
        assert_eq!(names("/usr/bin/lutris", &[]).unwrap()[0], "lutris.png");
        assert_eq!(names("/usr/bin/flatpak", &["run", HEROIC]).unwrap()[0], "com.heroicgameslauncher.hgl.png");
        assert_eq!(names("/usr/bin/flatpak", &["run", LUTRIS]).unwrap()[0], "net.lutris.Lutris.png");
        assert_eq!(names("/custom/heroic", &[]), None);
        assert_eq!(names("/usr/bin/lutris", &["lutris:rungameid/1"]), None);
        assert_eq!(names("/usr/bin/flatpak", &["run", "some.other.App"]), None);
        assert_eq!(names("/usr/bin/flatpak", &["run", LUTRIS, "game"]), None);
        assert_eq!(icon(&Target::Game(42)), None);
    }

    #[test]
    fn user_and_flatpak_icons_override_system_pixmaps_only_for_bounded_pngs() {
        const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x04\0\0\0\xb5\x1c\x0c\x02\
            \0\0\0\x0bIDAT\x78\xda\x63\x64\xf8\x0f\0\x01\x05\x01\x01\x27\x18\xe3\x66\0\0\0\0IEND\xaeB\x60\x82";
        let home = temp("icon roots");
        fs::create_dir(&home).unwrap();
        let data = home.join("xdg data");
        let flatpak = home.join(".local/share/flatpak/exports/share");
        let system = home.join("system");
        let dirs = env::join_paths([Path::new("relative"), &system, &system]).unwrap();
        let mut roots = icon_roots(Some(home.clone()), Some(data.clone()), Some(dirs));
        assert_eq!(roots.pop(), Some("/var/lib/flatpak/exports/share".into()));
        assert_eq!(roots, [data.clone(), data.join("flatpak/exports/share"), flatpak.clone(), system.clone()]);
        let defaults = icon_roots(None, Some("relative".into()), None);
        assert_eq!(defaults[0], Path::new("/usr/local/share"));
        assert_eq!(defaults[1], Path::new("/usr/share"));

        let names = icon_names(&Target::Steam, |_| panic!("must not launch Steam")).unwrap();
        let local = data.join("icons/hicolor/256x256/apps/steam.png");
        let exported = flatpak.join("icons/hicolor/128x128/apps/com.valvesoftware.Steam.png");
        let pixmap = system.join("pixmaps/steam.png");
        for file in [&local, &exported, &pixmap] {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
        }
        fs::write(&pixmap, PNG).unwrap();
        assert_eq!(find_icon(&roots, names), Some(pixmap.clone()));
        std::os::unix::fs::symlink(&pixmap, &exported).unwrap();
        fs::write(&local, PNG).unwrap();
        assert_eq!(find_icon(&roots, names), Some(local.clone()));
        let mut huge = PNG.to_vec();
        huge[16..20].copy_from_slice(&1025u32.to_be_bytes());
        fs::write(&local, huge).unwrap();
        assert_eq!(find_icon(&roots, names), Some(exported));
        fs::write(&local, &PNG[..PNG.len() - 1]).unwrap();
        assert!(!bounded_png(&local));
        let mut sparse = File::create(&local).unwrap();
        sparse.write_all(PNG).unwrap();
        sparse.seek(SeekFrom::Start(4 << 20)).unwrap();
        sparse.write_all(&PNG[PNG.len() - 12..]).unwrap();
        assert!(!bounded_png(&local));
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn steam_uris_are_single_arguments_for_both_installations() {
        let mut steam = SteamInstall { program: "/usr/games/steam".into(), flatpak: false, root: None };
        let big_picture = steam.command(None);
        assert_eq!(big_picture.get_args().collect::<Vec<_>>(), ["steam://open/bigpicture"]);
        steam.program = "/usr/bin/flatpak".into();
        steam.flatpak = true;
        let game = steam.command(Some(730));
        assert_eq!(game.get_args().collect::<Vec<_>>(), ["run", STEAM, "steam://rungameid/730"]);
        assert!(prepare(&Target::Game(0)).is_err());
    }

    #[test]
    fn library_resolution_keeps_native_and_flatpak_data_separate() {
        let home = temp("Steam roots");
        let sandbox = home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam");
        fs::create_dir_all(sandbox.join("steamapps")).unwrap();
        let xdg = home.join("custom data");
        assert_eq!(find_root(&home, Some(&xdg), false), None);
        assert_eq!(find_root(&home, None, true), Some(sandbox.clone()));
        fs::create_dir_all(xdg.join("Steam/steamapps")).unwrap();
        assert_eq!(find_root(&home, Some(&xdg), false), Some(xdg.join("Steam")));
        assert_eq!(find_root(&home, Some(&xdg), true), Some(sandbox));
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn game_must_start_and_end_after_the_request_even_with_split_log_lines() {
        let root = temp("log");
        fs::create_dir_all(root.join("logs")).unwrap();
        let mut output = File::create(root.join("logs/gameprocess_log.txt")).unwrap();
        writeln!(output, "[old] AppID 730 adding PID 123").unwrap();
        let mut watch = GameLog::follow(&root, 730).unwrap();
        writeln!(output, "[now] Remove 730 from running list").unwrap();
        writeln!(output, "[now] AppID 7300 adding PID 99").unwrap();
        writeln!(output, "[now] Remove 730 from running list").unwrap();
        assert!(!watch.ended());
        write!(output, "[now] AppID 730 add").unwrap();
        assert!(!watch.ended());
        writeln!(output, "ing PID 345 as a tracked process").unwrap();
        writeln!(output, "[now] Remove 7300 from running list").unwrap();
        writeln!(output, "[now] AppID 730 no longer tracking PID 345").unwrap();
        assert!(!watch.ended());
        writeln!(output, "[now] Remove 730 from running list").unwrap();
        assert!(watch.ended());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn cold_steam_creates_the_log_after_the_launch_request() {
        let root = temp("late log");
        let path = root.join("logs/gameprocess_log.txt");
        let mut watch = GameLog::follow(&root, 42).unwrap();
        assert!(!watch.ended());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "[now] AppID 42 adding PID 8\n[now] Remove 42 from running list\n").unwrap();
        assert!(watch.ended());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn truncated_log_restarts_at_zero_even_when_it_grows_beyond_the_old_offset() {
        let root = temp("truncated log");
        let path = root.join("logs/gameprocess_log.txt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        for old in [b"old history\n".as_slice(), &[b'x'; 300]] {
            fs::write(&path, old).unwrap();
            let mut watch = GameLog::follow(&root, 42).unwrap();
            fs::write(&path, "[now] AppID 42 adding PID 8\n[now] Remove 42 from running list\n").unwrap();
            assert!(watch.ended());
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rotating_the_log_preserves_a_complete_start_but_not_an_unfinished_line() {
        let root = temp("rotated log");
        let path = root.join("logs/gameprocess_log.txt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut old = File::create(&path).unwrap();
        let mut watch = GameLog::follow(&root, 42).unwrap();
        write!(old, "[now] AppID 42 adding PID 8\n[now] Remove 42 from ").unwrap();
        fs::rename(&path, root.join("old.txt")).unwrap();
        assert!(!watch.ended());
        let mut new = File::create(&path).unwrap();
        write!(new, "running list\n[now] Remove 420 from running list\n").unwrap();
        assert!(!watch.ended());
        writeln!(new, "[now] Remove 42 from running list").unwrap();
        assert!(watch.ended());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn steam_events_during_display_confirmation_are_history_at_launch() {
        let root = temp("launch boundary");
        let path = root.join("logs/gameprocess_log.txt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let plan = Prepared {
            command: Command::new("/usr/bin/true"),
            tracking: Tracking::Game { root: root.clone(), id: 42 },
        };
        let mut log = File::create(path).unwrap();
        writeln!(log, "[old] AppID 42 adding PID 3\n[old] Remove 42 from running list").unwrap();
        let mut session = plan.launch().unwrap();
        assert!(!poll_exit(&mut session).unwrap());
        writeln!(log, "[now] AppID 42 adding PID 8\n[now] Remove 42 from running list").unwrap();
        assert!(session.finished().unwrap());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn explicit_steam_commands_keep_literal_arguments_and_shared_client_protection() {
        let root = temp("explicit Steam");
        fs::create_dir_all(&root).unwrap();
        let steam = root.join("steam");
        let alias = root.join("my-client");
        let flatpak = root.join("flatpak");
        symlink("/usr/bin/true", &steam).unwrap();
        symlink(&steam, &alias).unwrap();
        symlink("/usr/bin/false", &flatpak).unwrap();
        let resolve = |name: &str| match name {
            "steam" => Some(steam.clone()),
            "flatpak" => Some(flatpak.clone()),
            _ => None,
        };
        let args = ["literal $HOME; another word".to_owned()];
        for path in [steam.as_path(), alias.as_path(), Path::new("/usr/bin/true")] {
            let plan = prepare_program(path, &args, resolve).unwrap();
            assert!(matches!(plan.tracking, Tracking::Shared));
            assert_eq!(plan.command.get_args().collect::<Vec<_>>(), [args[0].as_str()]);
        }
        let args = ["run".to_owned(), STEAM.to_owned(), "steam://open/bigpicture".to_owned()];
        let plan = prepare_program(&flatpak, &args, resolve).unwrap();
        assert!(matches!(plan.tracking, Tracking::Shared));
        assert_eq!(plan.command.get_args().collect::<Vec<_>>(), ["run", STEAM, "steam://open/bigpicture"]);
        let other = prepare_program(&flatpak, &["run".into(), "some.other.App".into()], resolve).unwrap();
        assert!(matches!(other.tracking, Tracking::Program));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn heroic_and_lutris_are_shared_clients_however_they_are_started() {
        let root = temp("shared clients");
        let script = |name: &str| {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, "#!/bin/sh\n").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
            path
        };
        let heroic = script("heroic");
        let lutris = script("lutris");
        let flatpak = script("flatpak");
        let unrelated = script("game");
        let alias = root.join("my heroic");
        symlink(&heroic, &alias).unwrap();
        let resolve = |name: &str| match name {
            "heroic" => Some(heroic.clone()),
            "lutris" => Some(lutris.clone()),
            "flatpak" => Some(flatpak.clone()),
            _ => None,
        };
        let shared = |path: &Path, args: &[&str]| {
            let args: Vec<_> = args.iter().map(|a| a.to_string()).collect();
            matches!(prepare_program(path, &args, resolve).unwrap().tracking, Tracking::Shared)
        };
        assert!(shared(&heroic, &[]) && shared(&alias, &[]) && shared(&lutris, &["lutris:rungameid/1"]));
        assert!(shared(&flatpak, &["run", HEROIC]) && shared(&flatpak, &["run", "--user", LUTRIS]));
        assert!(!shared(&flatpak, &["run", "some.other.App", HEROIC]));
        assert!(!shared(&unrelated, &["run", HEROIC]));
        for id in SHARED_FLATPAKS {
            let real = script(&format!("app/{id}/export/bin/{id}"));
            let export = root.join("exports/bin").join(id);
            fs::create_dir_all(export.parent().unwrap()).unwrap();
            symlink(&real, &export).unwrap();
            let link = root.join(format!("link to {id}"));
            symlink(&export, &link).unwrap();
            assert!(shared(&export, &[]) && shared(&link, &[]), "{id}");
            assert_eq!(is_steam_path(&export), id == STEAM);
            let detected = Target::Program { path: flatpak.clone(), args: vec!["run".into(), id.into()] };
            assert!(is_alias(&export, &detected) && is_alias(&link, &detected));
            assert!(!is_alias(&unrelated, &detected) && !is_alias(&flatpak, &detected));
        }
        assert!(!shared(&script("exports/bin/some.other.App"), &[]));
        let detected = Target::Program { path: heroic.clone(), args: Vec::new() };
        assert!(is_alias(&heroic, &detected) && is_alias(&alias, &detected));
        assert!(!is_alias(&lutris, &detected) && !is_alias(&heroic, &Target::Steam));
        // Two apps behind one dispatcher are not each other.
        let dispatcher = script("firejail");
        let (one, two) = (root.join("one"), root.join("two"));
        symlink(&dispatcher, &one).unwrap();
        symlink(&dispatcher, &two).unwrap();
        assert!(same_program(&one, &one) && !same_program(&one, &two));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn stopping_a_session_never_signals_a_shared_client() {
        let marker = temp("shared client survived");
        let child = Command::new("/bin/sh").args(["-c", "sleep 0.5; : > \"$0\""]).arg(&marker).spawn().unwrap();
        let mut session = Running { child: Some(child), watch: Watch::Shared(None) };
        session.stop().unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while !marker.exists() {
            assert!(Instant::now() < deadline, "the client was terminated");
            std::thread::sleep(Duration::from_millis(10));
        }
        fs::remove_file(marker).unwrap();
    }

    fn poll_exit(running: &mut Running) -> Result<bool, String> {
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            let done = running.finished()?;
            if done || running.child.is_none() {
                return Ok(done);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("child exit timeout");
    }

    #[test]
    fn program_arguments_remain_literal_and_launch_failures_propagate() {
        let literal = "an argument with spaces, $HOME and ;";
        let ok =
            Target::Program { path: "/usr/bin/test".into(), args: vec![literal.into(), "=".into(), literal.into()] };
        let mut session = prepare(&ok).unwrap().launch().unwrap();
        assert_eq!(poll_exit(&mut session), Ok(true));
        assert!(session.child.is_none());
        let bad = Target::Program { path: "/usr/bin/false".into(), args: vec![] };
        let mut session = prepare(&bad).unwrap().launch().unwrap();
        assert!(poll_exit(&mut session).is_err());
        assert!(session.child.is_none());
        assert!(prepare(&Target::Program { path: temp("missing"), args: vec![] }).is_err());
    }

    #[test]
    fn a_successful_steam_handoff_waits_for_explicit_stop() {
        let child = Command::new("/usr/bin/true").spawn().unwrap();
        let mut session = Running { child: Some(child), watch: Watch::Shared(None) };
        assert_eq!(poll_exit(&mut session), Ok(false));
        assert!(session.child.is_none());
        session.stop().unwrap();
        assert!(session.finished().unwrap());
    }

    #[test]
    fn stopping_a_program_leaves_other_instances_alone() {
        let target = Target::Program { path: "/usr/bin/sleep".into(), args: vec!["5".into()] };
        let mut first = prepare(&target).unwrap().launch().unwrap();
        let mut second = prepare(&target).unwrap().launch().unwrap();
        let pid = first.child.as_ref().unwrap().id() as libc::pid_t;
        // SAFETY: getpgid only queries our live child's process group.
        assert_eq!(unsafe { libc::getpgid(pid) }, pid);
        first.stop().unwrap();
        assert!(first.finished().unwrap());
        assert!(!second.finished().unwrap());
        second.stop().unwrap();
        second.stop().unwrap();
    }

    fn ready_child(script: &str) -> Child {
        // Wait for an explicit signal that the child installed its handler.
        let mut child = Command::new("/bin/sh").args(["-c", script]).stdout(Stdio::piped()).spawn().unwrap();
        let mut ready = [0; 1];
        child.stdout.take().unwrap().read_exact(&mut ready).unwrap();
        assert_eq!(ready, [b'x']);
        child
    }

    #[test]
    fn a_program_that_handles_termination_is_reaped_before_returning() {
        let mut child = ready_child("trap 'exit 23' TERM; printf x; for i in 1 2 3 4 5 6; do sleep 0.2; done");
        stop_child(&mut child).unwrap();
        assert_eq!(child.try_wait().unwrap().unwrap().code(), Some(23));
    }

    #[test]
    fn a_program_that_ignores_termination_has_a_bounded_wait_and_is_not_force_killed() {
        let mut child = ready_child("trap '' TERM; printf x; exec /usr/bin/sleep 2");
        assert!(stop_child(&mut child).is_err());
        assert!(child.try_wait().unwrap().is_none());
        assert!(child.wait().unwrap().success());
    }
}
