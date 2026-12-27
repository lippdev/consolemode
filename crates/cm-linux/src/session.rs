//! A single user session with a write-ahead recovery file. The renderer never owns
//! the desktop, and no executable name, launch argument or command enters recovery.
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    os::unix::{net::UnixDatagram, process::CommandExt},
    process::{Child, Command as Process, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, TryRecvError},
    },
    thread,
    time::{Duration, Instant},
};

use crate::{
    audio,
    display::{self, Layout},
    launcher::{self, Target},
    storage::{self, Control, Paths, Settings},
};

pub const CONFIRM_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Confirm,
    Stop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Confirm,
    Running,
    Restoring,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    Busy,
    Profile,
    Display,
    Audio,
    Launch,
    SteamMissing,
    Unconfirmed,
    Restore,
}

type Result<T> = std::result::Result<T, Problem>;

fn problem(kind: Problem) -> impl FnOnce(String) -> Problem {
    move |message| {
        eprintln!("Console Mode ({kind:?}): {message}");
        kind
    }
}

fn state_error(e: io::Error) -> Problem {
    let kind = if e.kind() == io::ErrorKind::WouldBlock { Problem::Busy } else { Problem::Profile };
    problem(kind)(e.to_string())
}

static ENDING: AtomicBool = AtomicBool::new(false);

/// The CLI can be terminated from a shortcut or interactive terminal. The GUI
/// closes through its own stop handler and has the same fallback watchdog.
pub fn handle_terminal_signals() {
    extern "C" fn mark_ending(_: libc::c_int) {
        ENDING.store(true, Ordering::Relaxed);
    }
    // SAFETY: an extern C signal handler which only writes a lock-free atomic flag.
    unsafe {
        libc::signal(libc::SIGTERM, mark_ending as *const () as libc::sighandler_t);
        libc::signal(libc::SIGINT, mark_ending as *const () as libc::sighandler_t);
    }
}

pub fn send(paths: &Paths, command: Command) -> io::Result<()> {
    let socket = UnixDatagram::unbound()?;
    socket.set_nonblocking(true)?;
    let message: &[u8] = match command {
        Command::Confirm => b"confirm",
        Command::Stop => b"stop",
    };
    socket.send_to(message, &paths.socket)?;
    Ok(())
}

fn poll(control: &Control, commands: &Receiver<Command>) -> Option<Command> {
    if ENDING.load(Ordering::Relaxed) {
        return Some(Command::Stop);
    }
    match commands.try_recv() {
        Ok(command) => return Some(command),
        Err(TryRecvError::Disconnected) => return Some(Command::Stop),
        Err(TryRecvError::Empty) => {}
    }
    let mut bytes = [0; 16];
    match control.socket.recv(&mut bytes) {
        Ok(n) => match &bytes[..n] {
            b"stop" => Some(Command::Stop),
            b"confirm" => Some(Command::Confirm),
            _ => None,
        },
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => None,
        Err(_) => Some(Command::Stop),
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    version: u8,
    display: Option<Layout>,
    sink: Option<String>,
}

impl Journal {
    fn capture(settings: &Settings) -> Result<Self> {
        if settings.exclusive && settings.display.is_empty() || !settings.mode.is_empty() && !settings.exclusive {
            return Err(Problem::Display);
        }
        let display = if settings.display.is_empty() {
            None
        } else {
            let layout = display::snapshot().map_err(problem(Problem::Display))?;
            if !layout.outputs().iter().any(|o| o.id == settings.display) {
                return Err(Problem::Display);
            }
            Some(layout)
        };
        // Hotplugging HDMI can change the default even without an explicit audio choice.
        let sink = if settings.sink.is_empty() && display.is_none() {
            None
        } else {
            let default =
                audio::outputs().ok().and_then(|outputs| outputs.into_iter().find(|o| o.default).map(|o| o.id));
            if default.is_none() && !settings.sink.is_empty() {
                return Err(Problem::Audio);
            }
            default
        };
        Ok(Self { version: 1, display, sink })
    }

    fn empty(&self) -> bool {
        self.display.is_none() && self.sink.is_none()
    }

    fn restore(&mut self, paths: &Paths) -> io::Result<()> {
        // Both steps must be attempted even when the first one fails. HDMI comes
        // back with the screens, so restore the original audio output last.
        if let Some(layout) = &self.display {
            match layout.restore() {
                Ok(()) => self.display = None,
                Err(e) => eprintln!("Não foi possível restaurar as telas: {e}"),
            }
        }
        if let Some(id) = &self.sink {
            match audio::set_default(id) {
                Ok(()) if self.display.is_none() => self.sink = None,
                // Retrying a pending HDMI layout can change the default again.
                Ok(()) => {}
                Err(e) => eprintln!("Não foi possível restaurar o áudio: {e}"),
            }
        }
        self.persist_remaining(paths)
    }

    fn persist_remaining(&self, paths: &Paths) -> io::Result<()> {
        if !self.empty() {
            storage::write_json(&paths.journal(), self)?;
            return Err(io::Error::other("Desktop restoration pending"));
        }
        fs::remove_file(paths.journal())?;
        File::open(&paths.state)?.sync_all()
    }
}

fn recover_locked(paths: &Paths) -> io::Result<()> {
    if let Some(mut old) = storage::read_json::<Journal>(&paths.journal())? {
        if old.version != 1 || old.empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Unsupported session journal"));
        }
        old.restore(paths)?;
    }
    Ok(())
}

pub fn recover(paths: &Paths) -> Result<()> {
    if !paths.recovery_pending() {
        return Ok(());
    }
    let _lock = paths.lock().map_err(state_error)?;
    recover_locked(paths).map_err(|e| problem(Problem::Restore)(e.to_string()))
}

/// A separate process waits on a private pipe. Normal completion sends a byte.
/// EOF means the parent disappeared without finishing the restore.
struct Watchdog(Child);

impl Watchdog {
    fn arm() -> io::Result<Self> {
        let mut child = Process::new(std::env::current_exe()?)
            .arg("--recovery-guard")
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut ready = [0u8; 1];
        let mut pipe = child.stdout.take().expect("piped stdout");
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut connected = false;
        if crate::command::nonblocking(&pipe).is_ok() {
            loop {
                match pipe.read(&mut ready) {
                    Ok(1) if ready == [1] => {
                        connected = true;
                        break;
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline => {
                        thread::sleep(Duration::from_millis(10));
                    }
                    _ => break,
                }
            }
        }
        if !connected {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::other("Could not start the recovery guard"));
        }
        Ok(Self(child))
    }

    fn disarm(mut self) {
        if let Some(mut pipe) = self.0.stdin.take() {
            let _ = pipe.write_all(&[1]);
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            match self.0.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) => thread::sleep(Duration::from_millis(10)),
                Err(_) => break,
            }
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn guard(paths: &Paths) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(&[1])?;
    out.flush()?;
    drop(out);
    let mut signal = [0u8; 1];
    if io::stdin().read_exact(&mut signal).is_err() {
        // A compositor may still be settling after the last request.
        thread::sleep(Duration::from_millis(800));
        if recover(paths).is_err() {
            thread::sleep(Duration::from_secs(2));
            recover(paths).map_err(|_| io::Error::other("Recovery pending"))?;
        }
    }
    Ok(())
}

/// Calling this on a worker thread keeps display negotiation and child waits off GPUI.
pub fn run(
    paths: &Paths,
    settings: &Settings,
    target: &Target,
    commands: Receiver<Command>,
    mut notify: impl FnMut(Phase),
) -> Result<()> {
    let _lock = paths.lock().map_err(state_error)?;
    recover_locked(paths).map_err(|e| problem(Problem::Restore)(e.to_string()))?;
    // Do not silently ignore an unreadable profile to perform a one-click launch.
    paths.load().map_err(state_error)?;
    if matches!(target, Target::Steam | Target::Game(_)) && !launcher::steam_available() {
        return Err(Problem::SteamMissing);
    }
    if let Target::Program { path, .. } = target
        && !crate::programs::executable(path)
    {
        return Err(Problem::Launch);
    }
    let control = paths.listen().map_err(state_error)?;
    let mut journal = Journal::capture(settings)?;
    let watchdog = (!journal.empty()).then(Watchdog::arm).transpose().map_err(state_error)?;
    let mut persisted = false;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if poll(&control, &commands) == Some(Command::Stop) {
            return Ok(());
        }
        if let Some(layout) = &journal.display {
            layout
                .apply_game(&settings.display, settings.exclusive, &settings.mode, || {
                    storage::write_json(&paths.journal(), &journal).map_err(|e| e.to_string())?;
                    persisted = true;
                    Ok(())
                })
                .map_err(problem(Problem::Display))?;
            // A stale confirmation sent before the prompt must never approve a later mode.
            while let Some(cmd) = poll(&control, &commands) {
                if cmd == Command::Stop {
                    return Ok(());
                }
            }
            let deadline = Instant::now() + CONFIRM_TIMEOUT;
            notify(Phase::Confirm);
            loop {
                let answer = poll(&control, &commands);
                if answer == Some(Command::Stop) {
                    return Ok(());
                }
                if Instant::now() >= deadline {
                    return Err(Problem::Unconfirmed);
                }
                if answer == Some(Command::Confirm) {
                    break;
                }
                thread::sleep(Duration::from_millis(40));
            }
            layout
                .verify_game(&settings.display, settings.exclusive, &settings.mode)
                .map_err(problem(Problem::Display))?;
        }
        if !settings.sink.is_empty() {
            if !persisted {
                // The selected output was already active or this is an audio-only
                // session. Never undo monitor changes that we did not make.
                journal.display = None;
                storage::write_json(&paths.journal(), &journal).map_err(state_error)?;
                persisted = true;
            }
            audio::set_default(&settings.sink).map_err(problem(Problem::Audio))?;
        }
        if poll(&control, &commands) == Some(Command::Stop) {
            return Ok(());
        }
        let mut running = launcher::launch(target).map_err(problem(Problem::Launch))?;
        notify(Phase::Running);
        loop {
            if running.finished().map_err(problem(Problem::Launch))? {
                return Ok(());
            }
            if poll(&control, &commands) == Some(Command::Stop) {
                return running.stop().map_err(problem(Problem::Launch));
            }
            thread::sleep(Duration::from_millis(100));
        }
    }))
    .unwrap_or(Err(Problem::Launch));
    notify(Phase::Restoring);
    if let Some(guard) = watchdog {
        let restored = if persisted {
            journal.restore(paths).or_else(|_| {
                if journal.empty() {
                    return journal.persist_remaining(paths);
                }
                thread::sleep(Duration::from_millis(500));
                journal.restore(paths)
            })
        } else {
            Ok(())
        };
        guard.disarm();
        restored.map_err(|e| problem(Problem::Restore)(e.to_string()))?;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{path::PathBuf, sync::mpsc};

    fn isolated(name: &str) -> Paths {
        let state = std::env::temp_dir().join(format!("cm-{name}-{}", std::process::id()));
        fs::create_dir(&state).unwrap();
        Paths { config: state.join("settings.json"), socket: state.join("session.sock"), state }
    }

    #[test]
    fn a_session_with_no_device_changes_owns_only_its_child() {
        let paths = isolated("child");
        let (tx, rx) = mpsc::channel();
        let mut events = vec![];
        let target = Target::Program { path: PathBuf::from("/usr/bin/sleep"), args: vec!["60".into()] };
        run(&paths, &Settings::default(), &target, rx, |event| {
            events.push(event);
            if event == Phase::Running {
                assert!(paths.lock().is_err());
                send(&paths, Command::Stop).unwrap();
            }
        })
        .unwrap();
        drop(tx);
        assert_eq!(events, [Phase::Running, Phase::Restoring]);
        assert!(!paths.socket.exists() && !paths.recovery_pending());
        fs::remove_dir_all(paths.state).unwrap();
    }

    #[test]
    fn an_invalid_or_newer_journal_prevents_changes_and_survives() {
        let paths = isolated("invalid");
        for bytes in ["{", "{}", r#"{"version":2,"sink":"headset"}"#, r#"{"version":1,"program":"sh"}"#] {
            fs::write(paths.journal(), bytes).unwrap();
            assert_eq!(recover(&paths), Err(Problem::Restore));
            assert_eq!(fs::read_to_string(paths.journal()).unwrap(), bytes);
        }
        fs::remove_dir_all(paths.state).unwrap();
    }

    #[test]
    fn a_failed_step_is_retained_and_a_successful_retry_removes_the_journal() {
        let paths = isolated("recover");
        let mut journal = Journal { version: 1, display: None, sink: Some("headphones".into()) };
        assert!(journal.persist_remaining(&paths).is_err());
        let stored: Journal = storage::read_json(&paths.journal()).unwrap().unwrap();
        assert_eq!(stored.sink, journal.sink);
        journal.sink = None;
        journal.persist_remaining(&paths).unwrap();
        assert!(!paths.recovery_pending());
        fs::remove_dir_all(paths.state).unwrap();
    }

    #[test]
    fn no_implicit_monitor_for_exclusive_mode() {
        let options = Settings { exclusive: true, ..Default::default() };
        assert_eq!(Journal::capture(&options).unwrap_err(), Problem::Display);
    }
}
