//! Linux launchers. Steam accepts a URI even when its client is already open. In that
//! case the process we spawn is a messenger, not the game or the Big Picture window.

use std::{
    env,
    ffi::OsString,
    fs::File,
    io::{Read, Seek, SeekFrom},
    os::unix::{
        fs::{OpenOptionsExt, PermissionsExt},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::OnceLock,
};

use super::command;

const STEAM: &str = "com.valvesoftware.Steam";
const HEROIC: &str = "com.heroicgameslauncher.hgl";
const LUTRIS: &str = "net.lutris.Lutris";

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
    let native = ["steam", "steam-runtime", "steam-native"]
        .into_iter()
        .find_map(executable)
        .map(|program| SteamInstall { program, flatpak: false, root: root(false) });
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

pub fn steam_available() -> bool {
    steam().is_some()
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

/// Steam's registry.vdf no longer reliably reports RunningAppID on Linux. Follow
/// only new records for the requested ID. If the log is unavailable or changes
/// format, keep the session alive until the user explicitly ends it.
struct GameLog {
    file: File,
    started: bool,
    start: String,
    end: String,
    partial: Vec<u8>,
}

impl GameLog {
    fn follow(root: &Path, id: u32) -> Option<Self> {
        let path = root.join("logs/gameprocess_log.txt");
        if !path.is_file() {
            return None;
        }
        let mut file = File::open(path).ok()?;
        file.seek(SeekFrom::End(0)).ok()?;
        Some(Self {
            file,
            started: false,
            start: format!("AppID {id} adding PID "),
            end: format!("Remove {id} from running list"),
            partial: Vec::new(),
        })
    }

    fn ended(&mut self) -> bool {
        // Never load the full file, or expose commands and arguments in the diagnostic report.
        let Ok(bytes) = self.file.by_ref().take(64 * 1024).read_to_end(&mut self.partial) else { return false };
        if bytes == 0 {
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
        if self.partial.len() >= 64 * 1024 {
            self.partial.clear();
        }
        false
    }
}

enum Watch {
    Program,
    Steam(Option<GameLog>),
    Ended,
}

pub struct Running {
    child: Option<Child>,
    watch: Watch,
}

pub fn launch(target: &Target) -> Result<Running, String> {
    let (mut cmd, watch) = match target {
        Target::Game(0) => return Err("invalid Steam app ID".into()),
        Target::Steam | Target::Game(_) => {
            let install = steam().ok_or("Steam is not installed")?;
            let game = if let Target::Game(id) = target { Some(*id) } else { None };
            let log = game.and_then(|id| GameLog::follow(install.root.as_deref()?, id));
            (install.command(game), Watch::Steam(log))
        }
        Target::Program { path, args } => {
            let mut cmd = Command::new(path);
            cmd.args(args);
            (cmd, Watch::Program)
        }
    };
    // Ctrl+C in our terminal must reach only the session. A Steam instance can
    // outlive us, and the program may itself spawn games that we do not own.
    let child = cmd
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("launch: {e}"))?;
    Ok(Running { child: Some(child), watch })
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
        if let Watch::Steam(Some(log)) = &mut self.watch
            && log.ended()
        {
            self.watch = Watch::Ended;
        }
        Ok(matches!(self.watch, Watch::Ended))
    }

    pub fn stop(&mut self) -> Result<(), String> {
        // Never kill the shared Steam client or close another user's Big Picture UI.
        // Only send a graceful termination request to the direct child we own.
        if matches!(self.watch, Watch::Program)
            && let Some(child) = &mut self.child
            && child.try_wait().map_err(|e| e.to_string())?.is_none()
        {
            let pid = child.id() as libc::pid_t;
            // SAFETY: this positive PID belongs to our unreaped child. No
            // other thread waits on the handle or can release this PID.
            if pid <= 0 || unsafe { libc::kill(pid, libc::SIGTERM) } != 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
        }
        self.watch = Watch::Ended;
        self.reap();
        Ok(())
    }

    fn reap(&mut self) {
        let Some(mut child) = self.child.take() else { return };
        if !matches!(child.try_wait(), Ok(Some(_))) {
            // A Steam client may live for hours. Restore the desktop immediately.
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
    use std::{
        fs,
        io::Write,
        time::{Duration, Instant},
    };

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
        assert!(launch(&Target::Game(0)).is_err());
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
        let mut session = launch(&ok).unwrap();
        assert_eq!(poll_exit(&mut session), Ok(true));
        assert!(session.child.is_none());
        let bad = Target::Program { path: "/usr/bin/false".into(), args: vec![] };
        let mut session = launch(&bad).unwrap();
        assert!(poll_exit(&mut session).is_err());
        assert!(session.child.is_none());
        assert!(launch(&Target::Program { path: temp("missing"), args: vec![] }).is_err());
    }

    #[test]
    fn a_successful_steam_handoff_waits_for_explicit_stop() {
        let child = Command::new("/usr/bin/true").spawn().unwrap();
        let mut session = Running { child: Some(child), watch: Watch::Steam(None) };
        assert_eq!(poll_exit(&mut session), Ok(false));
        assert!(session.child.is_none());
        session.stop().unwrap();
        assert!(session.finished().unwrap());
    }

    #[test]
    fn stopping_a_program_leaves_other_instances_alone() {
        let target = Target::Program { path: "/usr/bin/sleep".into(), args: vec!["5".into()] };
        let mut first = launch(&target).unwrap();
        let mut second = launch(&target).unwrap();
        let pid = first.child.as_ref().unwrap().id() as libc::pid_t;
        // SAFETY: getpgid only queries our live child's process group.
        assert_eq!(unsafe { libc::getpgid(pid) }, pid);
        first.stop().unwrap();
        assert!(first.finished().unwrap());
        assert!(!second.finished().unwrap());
        second.stop().unwrap();
        second.stop().unwrap();
    }
}
