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
    Confirm(Instant),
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

#[derive(Clone, Debug, Serialize, Deserialize)]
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
        // A display change can reroute HDMI before the user confirms it. A
        // pure audio change captures its original sink later, at preflight.
        let sink = if display.is_some() {
            let default = audio::current_default().ok().flatten();
            if default.is_none() && !settings.sink.is_empty() {
                return Err(Problem::Audio);
            }
            default
        } else {
            None
        };
        Ok(Self { version: 1, display, sink })
    }

    fn empty(&self) -> bool {
        self.display.is_none() && self.sink.is_none()
    }

    fn stage(self, paths: &Paths, pending: &mut Option<Self>) -> Result<()> {
        storage::write_json(&paths.journal(), &self).map_err(state_error)?;
        *pending = Some(self);
        Ok(())
    }

    fn stage_audio(paths: &Paths, pending: &mut Option<Self>, previous: Option<&str>) -> Result<()> {
        // A monitor switch already saved both devices, including the sink
        // that was active before HDMI changed the default.
        if pending.is_some() {
            return Ok(());
        }
        let sink = previous.ok_or(Problem::Audio)?.to_owned();
        Self { version: 1, display: None, sink: Some(sink) }.stage(paths, pending)
    }

    fn restore(&mut self, paths: &Paths, settle_audio: bool) -> io::Result<()> {
        // Both steps must be attempted even when the first one fails. HDMI comes
        // back with the screens, so restore the original audio output last.
        if let Some(layout) = &self.display {
            match layout.restore() {
                Ok(()) => self.display = None,
                Err(e) => eprintln!("Não foi possível restaurar as telas: {e}"),
            }
        }
        let settle = settle_audio && self.display.is_none();
        self.restore_sink(|id| audio::restore_default(id, settle), audio::exists);
        self.persist_remaining(paths)
    }

    fn restore_sink(
        &mut self,
        select: impl FnOnce(&str) -> std::result::Result<(), String>,
        exists: impl FnOnce(&str) -> std::result::Result<bool, String>,
    ) {
        let Some(id) = self.sink.clone() else { return };
        match select(&id) {
            Ok(()) if self.display.is_none() => self.sink = None,
            // Retrying a pending HDMI layout can change the default again.
            Ok(()) => {}
            Err(e) => {
                // An unplugged headset must not block every later session. An
                // unreachable sound server proves nothing, so keep the journal then.
                if self.display.is_none() && exists(&id) == Ok(false) {
                    eprintln!("Aviso: a saída de áudio original \"{id}\" não existe mais e não será restaurada ({e}).");
                    self.sink = None;
                } else {
                    eprintln!("Não foi possível restaurar o áudio: {e}");
                }
            }
        }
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
        // A partial recovery can leave only the sink in the journal while
        // the display server is still finishing an earlier HDMI transition.
        old.restore(paths, true)?;
    }
    Ok(())
}

/// The explicit escape hatch for a desktop which can no longer be restored, such
/// as after selling a monitor. Never while a session still owns the journal.
pub fn discard_recovery(paths: &Paths) -> Result<()> {
    let _lock = paths.lock().map_err(state_error)?;
    match fs::remove_file(paths.journal()) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(problem(Problem::Profile)(e.to_string())),
    }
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
    let control = paths.listen().map_err(state_error)?;
    // Prepare validates custom executables and resolves the launch command
    // once, before changing devices. A stop can arrive during Flatpak discovery.
    let prepare_error = match target {
        Target::Steam | Target::Game(1..) => Problem::SteamMissing,
        _ => Problem::Launch,
    };
    let prepared = launcher::prepare(target).map_err(problem(prepare_error))?;
    if poll(&control, &commands) == Some(Command::Stop) {
        return Ok(());
    }
    let original = Journal::capture(settings)?;
    let watchdog =
        (!original.empty() || !settings.sink.is_empty()).then(Watchdog::arm).transpose().map_err(state_error)?;
    let mut pending = None;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if poll(&control, &commands) == Some(Command::Stop) {
            return Ok(());
        }
        if let Some(layout) = &original.display {
            // A journal which cannot be written is not a display failure.
            let mut unsaved = None;
            layout
                .apply_game(&settings.display, settings.exclusive, &settings.mode, || {
                    original.clone().stage(paths, &mut pending).map_err(|e| {
                        unsaved = Some(e);
                        format!("{e:?}")
                    })
                })
                .map_err(problem(unsaved.unwrap_or(Problem::Display)))?;
            // A stale confirmation sent before the prompt must never approve a later mode.
            while let Some(cmd) = poll(&control, &commands) {
                if cmd == Command::Stop {
                    return Ok(());
                }
            }
            let since = Instant::now();
            let deadline = since + CONFIRM_TIMEOUT;
            notify(Phase::Confirm(since));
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
        }
        if !settings.sink.is_empty() {
            let (mut stopped, mut unsaved) = (false, None);
            let routed = audio::set_default_with_preflight(
                &settings.sink,
                |previous| {
                    Journal::stage_audio(paths, &mut pending, previous).map_err(|e| {
                        unsaved = Some(e);
                        format!("{e:?}")
                    })
                },
                // Polling consumes the request, so remember it.
                || {
                    stopped |= poll(&control, &commands) == Some(Command::Stop);
                    stopped
                },
            );
            if stopped {
                return Ok(());
            }
            routed.map_err(problem(unsaved.unwrap_or(Problem::Audio)))?;
        }
        if poll(&control, &commands) == Some(Command::Stop) {
            return Ok(());
        }
        // Audio negotiation can take several seconds. Recheck the confirmed
        // layout *after* it, even when only the audio needed a recovery file.
        if let Some(layout) = &original.display {
            layout
                .verify_game(&settings.display, settings.exclusive, &settings.mode)
                .map_err(problem(Problem::Display))?;
        }
        if poll(&control, &commands) == Some(Command::Stop) {
            return Ok(());
        }
        let mut running = prepared.launch().map_err(problem(Problem::Launch))?;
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
        let restored = if let Some(mut journal) = pending {
            let settle_audio = journal.display.is_some();
            journal.restore(paths, settle_audio).or_else(|_| {
                if journal.empty() {
                    return journal.persist_remaining(paths);
                }
                thread::sleep(Duration::from_millis(500));
                journal.restore(paths, settle_audio)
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
    fn only_an_idle_session_can_discard_recovery() {
        let paths = isolated("discard");
        assert_eq!(discard_recovery(&paths), Ok(()));
        // Even a journal which cannot be read can be given up.
        fs::write(paths.journal(), "{").unwrap();
        let lock = paths.lock().unwrap();
        assert_eq!(discard_recovery(&paths), Err(Problem::Busy));
        assert!(paths.recovery_pending());
        drop(lock);
        assert_eq!(discard_recovery(&paths), Ok(()));
        assert!(!paths.recovery_pending());
        fs::create_dir(paths.journal()).unwrap();
        assert_eq!(discard_recovery(&paths), Err(Problem::Profile));
        fs::remove_dir_all(paths.state).unwrap();
    }

    #[test]
    fn a_vanished_sink_releases_the_journal_but_an_unreachable_server_does_not() {
        let paths = isolated("vanished");
        let gone = |_: &str| Err("audio sink unavailable".to_string());
        let mut journal = Journal { version: 1, display: None, sink: Some("headset".into()) };
        for answer in [Ok(true), Err("sound server unreachable".to_string())] {
            journal.restore_sink(gone, |_| answer);
            assert!(journal.persist_remaining(&paths).is_err());
            assert!(paths.recovery_pending());
        }
        // The sink may still return with a screen which has not been restored.
        journal.display = Some(serde_json::from_str(r#"{"backend":"KScreen","heads":[],"framebuffer":null}"#).unwrap());
        journal.restore_sink(gone, |_| panic!("displays are still pending"));
        assert_eq!(journal.sink.as_deref(), Some("headset"));
        journal.display = None;
        journal.restore_sink(gone, |id| {
            assert_eq!(id, "headset");
            Ok(false)
        });
        journal.persist_remaining(&paths).unwrap();
        assert!(!paths.recovery_pending());
        fs::remove_dir_all(paths.state).unwrap();
    }

    #[test]
    fn audio_recovery_only_records_the_first_touched_route() {
        let paths = isolated("route");
        let mut pending = None;
        // Without a known default and without display recovery there is no
        // safe audio change to make.
        assert_eq!(Journal::stage_audio(&paths, &mut pending, None), Err(Problem::Audio));
        assert!(pending.is_none() && !paths.recovery_pending());
        Journal::stage_audio(&paths, &mut pending, Some("desktop")).unwrap();
        Journal::stage_audio(&paths, &mut pending, Some("hdmi")).unwrap();
        let saved: Journal = storage::read_json(&paths.journal()).unwrap().unwrap();
        assert!(saved.display.is_none());
        assert_eq!(saved.sink.as_deref(), Some("desktop"));
        assert_eq!(pending.unwrap().sink, saved.sink);
        fs::remove_dir_all(paths.state).unwrap();
    }

    #[test]
    fn failed_audio_journal_does_not_mark_the_desktop_as_changed() {
        let paths = isolated("route-failure");
        fs::create_dir(paths.journal()).unwrap();
        let mut pending = None;
        assert!(Journal::stage_audio(&paths, &mut pending, Some("desktop")).is_err());
        assert!(pending.is_none());
        fs::remove_dir_all(paths.state).unwrap();
    }

    #[test]
    fn no_implicit_monitor_for_exclusive_mode() {
        let options = Settings { exclusive: true, ..Default::default() };
        assert_eq!(Journal::capture(&options).unwrap_err(), Problem::Display);
    }
}
