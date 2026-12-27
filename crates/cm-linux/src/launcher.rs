//! Linux launchers. Steam accepts a URI even when its client is already open. In that
//! case the process we spawn is a messenger, not the game or the Big Picture window.

use std::{
    env,
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    os::unix::{fs::PermissionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

use super::command;

const STEAM: &str = "com.valvesoftware.Steam";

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
    if executable("flatpak").is_none() { return Vec::new(); }
    command::run("flatpak", &["list".into(), "--app".into(), "--columns=application".into()])
        .map(|list| list.lines().map(|s| s.trim().to_owned()).collect())
        .unwrap_or_default()
}

fn flatpak_target(installed: &[String], id: &str) -> Option<Target> {
    if !installed.iter().any(|app| app == id) { return None; }
    Some(Target::Program { path: executable("flatpak")?, args: vec!["run".into(), id.into()] })
}

/// One entry per app, preferring the native installation. No .desktop Exec lines
/// are interpreted and no user config or launcher is executed during discovery.
pub fn detected_programs() -> Vec<(&'static str, Target)> {
    let installed = flatpaks();
    [
        ("Heroic Games Launcher", "heroic", "com.heroicgameslauncher.hgl"),
        ("Lutris", "lutris", "net.lutris.Lutris"),
    ].into_iter().filter_map(|(label, name, id)| {
        let target = executable(name)
            .map(|path| Target::Program { path, args: Vec::new() })
            .or_else(|| flatpak_target(&installed, id))?;
        Some((label, target))
    }).collect()
}

#[derive(Debug)]
struct SteamInstall {
    program: PathBuf,
    flatpak: bool,
    root: Option<PathBuf>,
}

fn find_root(home: &Path, xdg: Option<&Path>, flatpak: bool) -> Option<PathBuf> {
    let base = if flatpak { home.join(".var/app").join(STEAM) } else { home.to_owned() };
    let data = if flatpak { Some(base.join("data/Steam")) }
        else { xdg.filter(|p| p.is_absolute()).map(|p| p.join("Steam")) };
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
    let native = ["steam", "steam-runtime", "steam-native"].into_iter().find_map(executable)
        .map(|program| SteamInstall { program, flatpak: false, root: root(false) });
    if native.as_ref().is_some_and(|s| s.root.is_some()) { return native; }
    if let Some(program) = executable("flatpak") {
        let data = root(true);
        if (native.is_none() || data.is_some()) && flatpaks().iter().any(|id| id == STEAM) {
            return Some(SteamInstall { program, flatpak: true, root: data });
        }
    }
    native
}

pub fn steam_available() -> bool { steam().is_some() }
pub fn steam_dir() -> Option<PathBuf> { steam()?.root }

impl SteamInstall {
    fn command(&self, game: Option<u32>) -> Command {
        let mut cmd = Command::new(&self.program);
        if self.flatpak { cmd.args(["run", STEAM]); }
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
        if !path.is_file() { return None; }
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
        if bytes == 0 { return false; }
        let mut consumed = 0;
        for line in self.partial.split_inclusive(|b| *b == b'\n') {
            if !line.ends_with(b"\n") { break; }
            consumed += line.len();
            let text = String::from_utf8_lossy(line);
            let Some((_, message)) = text.trim_end().split_once("] ") else { continue };
            if message.starts_with(self.start.as_str()) { self.started = true; }
            if self.started && message == self.end { return true; }
        }
        self.partial.drain(..consumed);
        if self.partial.len() >= 64 * 1024 { self.partial.clear(); }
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
    let child = cmd.process_group(0).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn().map_err(|e| format!("launch: {e}"))?;
    Ok(Running { child: Some(child), watch })
}

impl Running {
    pub fn finished(&mut self) -> Result<bool, String> {
        if let Some(child) = &mut self.child {
            if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                self.child = None;
                if !status.success() {
                    self.watch = Watch::Ended;
                    return Err(format!("launcher: {status}"));
                }
                if matches!(self.watch, Watch::Program) { self.watch = Watch::Ended; }
            }
        }
        if let Watch::Steam(Some(log)) = &mut self.watch {
            if log.ended() { self.watch = Watch::Ended; }
        }
        Ok(matches!(self.watch, Watch::Ended))
    }

    pub fn stop(&mut self) -> Result<(), String> {
        // Never kill the shared Steam client or close another user's Big Picture UI.
        // Only send a graceful termination request to the direct child we own.
        if matches!(self.watch, Watch::Program) {
            if let Some(child) = &mut self.child {
                if child.try_wait().map_err(|e| e.to_string())?.is_none() {
                    let pid = child.id() as libc::pid_t;
                    // SAFETY: this positive PID belongs to our unreaped child. No
                    // other thread waits on the handle or can release this PID.
                    if pid <= 0 || unsafe { libc::kill(pid, libc::SIGTERM) } != 0 {
                        return Err(std::io::Error::last_os_error().to_string());
                    }
                }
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
    fn drop(&mut self) { self.reap(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Write, time::{Duration, Instant}};

    fn temp(label: &str) -> PathBuf {
        env::temp_dir().join(format!("cm-launch-{label}-{}", std::process::id()))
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
            if done || running.child.is_none() { return Ok(done); }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("child exit timeout");
    }

    #[test]
    fn program_arguments_remain_literal_and_launch_failures_propagate() {
        let literal = "an argument with spaces, $HOME and ;";
        let ok = Target::Program { path: "/usr/bin/test".into(), args: vec![literal.into(), "=".into(), literal.into()] };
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
