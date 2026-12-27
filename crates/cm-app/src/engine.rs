//! The console session: switch the desk to the game screen, open the launcher, follow it until it
//! closes, put everything back. Runs on its own thread; the UI gets [`Event`]s and sends [`Command`]s.
//!
//! Screens, audio and HDR go through a [`Desk`]. `SimulatedDesk` only writes down what it would do,
//! so the whole flow is tested without touching the owner's screens; the real one lands after its
//! own careful tests (docs/v2/PLANO.md, passo 3a).

use std::{
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};

use cm_core::{
    config::{DisplayMode, SessionAutomation},
    session::{self, Journal, Launcher},
    tv::{TvControl, TvRestore},
};
use futures::channel::mpsc as fmpsc;
use cm_platform::automation::{self, Trigger};

use crate::{i18n::{t, tf}, startup_log as log, video};

// declared here, not in main.rs: the session extras belong to the engine and nothing else uses them
#[path = "session_extras.rs"]
pub mod session_extras;
use session_extras::{Extras, Restore, Side};

/// Screens, audio and HDR. Every call that changes something has its undo in `restore`.
pub trait Desk: Send {
    /// Saves the current display configuration somewhere `restore` can read it; returns where.
    fn backup(&mut self) -> Result<String, String>;
    fn restore(&mut self, backup: &str) -> Result<(), String>;
    fn desktop_available(&self) -> bool { self.simulated() }
    /// During a timed start, activate the display before moving the desktop to it.
    fn prepare_screen(&mut self, _id: &str) -> bool { true }
    fn try_session_mode(&mut self, id: &str, mode: &DisplayMode) -> Result<(), String> { self.set_mode(id, mode) }
    // Only the real desk is allowed to contact devices or run local programs.
    fn automate(&mut self, _stored: &str, _event: Trigger) -> Result<(), automation::Error> { Ok(()) }
    /// Turns the game screen on (if needed) and makes it the primary one.
    fn focus(&mut self, id: &str) -> Result<(), String>;
    fn hide(&mut self, ids: &[String]) -> Result<(), String>;
    fn set_mode(&mut self, id: &str, mode: &DisplayMode) -> Result<(), String>;
    /// True when HDR was off and is now on (so the restore turns it off again).
    fn hdr_on(&mut self, id: &str) -> Result<bool, String>;
    fn hdr_off(&mut self, id: &str) -> Result<(), String>;
    fn audio_default(&mut self) -> Option<String>;
    fn set_audio(&mut self, id: &str) -> Result<(), String>;
    /// The game screen's rectangle, to put the launcher's window there.
    fn screen_rect(&mut self, id: &str) -> Option<(i32, i32, i32, i32)>;
    /// The mode / HDR state a screen has now (read only; None = can't tell). A game's own settings
    /// go back to these when it closes.
    fn current_mode(&mut self, _id: &str) -> Option<DisplayMode> { None }
    fn hdr_state(&mut self, _id: &str) -> Option<bool> { None }
    /// Windows' VRR setting text (None: the value is not there), and writing it back (None removes it).
    fn vrr_read(&mut self) -> Option<String> { None }
    fn vrr_write(&mut self, _text: Option<&str>) -> Result<(), String> { Ok(()) }
    /// Turns the TV on and to the PC's input (Sistema → TV); only logged when it fails, never stops the session.
    fn tv_on(&mut self, _tv: &TvControl, _data_dir: &Path) {}
    /// The going-back step the journal holds: the user's command, then standby if on.
    fn tv_back(&mut self, _step: &TvRestore, _data_dir: &Path) {}
    fn simulated(&self) -> bool { false }
}

/// Changes nothing: logs each step. Used until the real desk is tested on the owner's PC.
#[derive(Default)]
pub struct SimulatedDesk { hdr: bool, vrr: Option<String>, first_probe: Option<Instant>, mode: Option<DisplayMode> }

impl Desk for SimulatedDesk {
    fn prepare_screen(&mut self, _: &str) -> bool {
        let delay = std::env::var("CM2_SIMULATED_SCREEN_DELAY_MS").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        self.first_probe.get_or_insert_with(Instant::now).elapsed() >= Duration::from_millis(delay)
    }
    fn backup(&mut self) -> Result<String, String> { log("sessão (simulada): backup das telas"); Ok("simulated".into()) }
    fn restore(&mut self, _: &str) -> Result<(), String> { log("sessão (simulada): telas restauradas"); Ok(()) }
    fn focus(&mut self, id: &str) -> Result<(), String> { log(&format!("sessão (simulada): tela de jogo {id}")); Ok(()) }
    fn hide(&mut self, ids: &[String]) -> Result<(), String> { log(&format!("sessão (simulada): desligar {ids:?}")); Ok(()) }
    fn set_mode(&mut self, id: &str, m: &DisplayMode) -> Result<(), String> {
        log(&format!("sessão (simulada): {id} em {}x{}@{}", m.width, m.height, m.frequency));
        self.mode = Some(m.clone());
        Ok(())
    }
    fn current_mode(&mut self, _: &str) -> Option<DisplayMode> { self.mode.clone() }
    fn hdr_on(&mut self, id: &str) -> Result<bool, String> { log(&format!("sessão (simulada): HDR em {id}")); let was = std::mem::replace(&mut self.hdr, true); Ok(!was) }
    fn hdr_off(&mut self, id: &str) -> Result<(), String> { log(&format!("sessão (simulada): HDR desligado em {id}")); self.hdr = false; Ok(()) }
    fn hdr_state(&mut self, _: &str) -> Option<bool> { Some(self.hdr) }
    fn vrr_read(&mut self) -> Option<String> { self.vrr.clone() }
    fn vrr_write(&mut self, text: Option<&str>) -> Result<(), String> { log(&format!("sessão (simulada): VRR {}", text.map(|t| format!("= {t}")).unwrap_or_else(|| "sem valor".into()))); self.vrr = text.map(str::to_string); Ok(()) }
    fn audio_default(&mut self) -> Option<String> { None }
    fn set_audio(&mut self, id: &str) -> Result<(), String> { log(&format!("sessão (simulada): áudio {id}")); Ok(()) }
    // never talks to a TV: tests run next to the owner's
    fn tv_on(&mut self, tv: &TvControl, _: &Path) { log(&format!("sessão (simulada): TV ligaria ({}) e trocaria para \"{}\"", tv.provider, tv.input_shell())); }
    fn tv_back(&mut self, step: &TvRestore, _: &Path) { log(&format!("sessão (simulada): TV ao voltar ao PC: {:?}", cm_core::tv::adb::restore_commands(&step.restore_command, step.standby))); }
    fn screen_rect(&mut self, _: &str) -> Option<(i32, i32, i32, i32)> { std::env::var_os("CM2_SIMULATED_CONFIRM").and_then(|_| cm_platform::primary_rect()) }
    fn simulated(&self) -> bool { true }
}

/// Everything a session needs, decided by the UI from the config and the card that was played.
#[derive(Clone, Debug)]
pub struct Plan {
    pub use_fse: bool,
    pub focus: String,
    pub hide: Vec<String>,
    pub mode: Option<DisplayMode>,
    pub hdr: bool,
    /// Windows' variable refresh rate setting on for the session (config `vrrEnable`).
    pub vrr: bool,
    pub audio: String,
    pub launcher: Launcher,
    pub playnite_path: String,
    /// Steam game to open inside Big Picture, if a game card was played.
    pub steam_game: Option<u32>,
    pub close_launcher: bool,
    /// The game screen/mode was never confirmed: ask before launching, roll back if nobody answers.
    pub needs_confirm: bool,
    /// RTSS, pointer, desktop icons and per-game profiles (session_extras.rs).
    pub extras: Extras,
    /// The card's name, to say "<name> fechou" when a custom app closes (empty: the process name).
    pub card_name: String,
    /// Turning the TV on and to the PC's input (config `tv`).
    pub tv: TvControl,
    pub automation: SessionAutomation,
}

#[derive(Debug)]
pub enum Event {
    ActionFailed(automation::Error),
    /// Remaining discovery time. Zero clears the countdown before switching displays.
    Waiting(u64),
    Restoring,
    /// Step `n` of the opening is done (0 screen, 1 other screens, 2 audio/HDR, 3 launcher).
    Step(usize),
    /// Asks "can you see this?" on the game screen (its rectangle in pixels, to put the window there); answer
    /// with `Command::Confirmed`.
    Confirm(Option<(i32, i32, i32, i32)>),
    Confirmed,
    /// HDR of the game screen as it is now (None: Windows can't tell), for the session menu.
    Hdr(Option<bool>),
    /// Windows' VRR as it is now, for the session menu.
    Vrr(Option<bool>),
    Running,
    Ended(String),
    Failed(String),
    RestoreFailed(String),
}

/// `SetFps`: the session menu's FPS panel (0 = no limit), applied through RTSS right away.
pub enum Command { Stop, Confirmed(bool), SetFps(u32), /// The session menu's HDR toggle.
    SetHdr(bool), /// The session menu's VRR toggle.
    SetVrr(bool) }

pub const CONFIRM_TIMEOUT: Duration = Duration::from_secs(15);

pub struct Handle { pub events: fmpsc::UnboundedReceiver<Event>, pub commands: mpsc::Sender<Command> }

pub fn start(plan: Plan, desk: Box<dyn Desk>, journal: PathBuf) -> Handle {
    let (etx, erx) = fmpsc::unbounded();
    let (ctx, crx) = mpsc::channel();
    std::thread::Builder::new().name("session".into()).spawn(move || run(plan, desk, journal, etx, crx)).expect("session thread");
    Handle { events: erx, commands: ctx }
}

/// Discovery and mode changes share a single budget, even if changing the topology
/// resets the mode. Never re-run the webhook, launch the app or replay the session here.
fn wait_for_screen(
    started: Instant, timeout: Duration, mut ready: impl FnMut() -> Result<bool, String>, rx: &mpsc::Receiver<Command>,
    mut progress: impl FnMut(u64),
) -> Result<(), String> {
    let deadline = started + timeout;
    let mut last = 0;
    let mut mode_error = None;
    loop {
        if matches!(rx.try_recv(), Ok(Command::Stop) | Err(mpsc::TryRecvError::Disconnected)) {
            return Err(t("Sessão encerrada").into());
        }
        if timeout.is_zero() { return Ok(()); }
        if Instant::now() < deadline {
            match ready() {
                Ok(true) => {
                    // A driver call can finish after the user cancelled the countdown.
                    if matches!(rx.try_recv(), Ok(Command::Stop) | Err(mpsc::TryRecvError::Disconnected)) {
                        return Err(t("Sessão encerrada").into());
                    }
                    if last != 0 { progress(0); }
                    return Ok(());
                }
                Ok(false) => {}
                Err(e) => {
                    if mode_error.is_none() { log(&format!("sessão: aguardando o modo de vídeo ({e})")); }
                    mode_error = Some(e);
                }
            }
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            if let Some(e) = mode_error {
                log(&format!("sessão: modo não aplicado no prazo ({e})"));
                return Err(tf("O Windows não aplicou o modo de vídeo em {0} s.", &[&timeout.as_secs()]));
            }
            return Err(tf("O Windows não detectou a tela de jogo em {0} s.", &[&timeout.as_secs()]));
        }
        let seconds = left.as_secs() + u64::from(left.subsec_nanos() > 0);
        if last != seconds { progress(seconds); last = seconds; }
        let interval = if mode_error.is_some() { Duration::from_secs(1) } else { Duration::from_millis(300) };
        match rx.recv_timeout(left.min(interval)) {
            Ok(Command::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => return Err(t("Sessão encerrada").into()),
            _ => {}
        }
    }
}

fn run_action(desk: &mut dyn Desk, stored: &str, event: Trigger) -> Result<(), automation::Error> {
    if stored.is_empty() { return Ok(()); }
    let action = match event { Trigger::Start => "início", Trigger::Stop => "saída" };
    let result = desk.automate(stored, event);
    match &result {
        Ok(()) => log(&format!("automação: {action} concluída")),
        Err(e) => log(&format!("automação: falha na ação de {action} ({e:?})")),
    }
    result
}

fn run(plan: Plan, mut desk: Box<dyn Desk>, journal_path: PathBuf, tx: fmpsc::UnboundedSender<Event>, rx: mpsc::Receiver<Command>) {
    let send = |e: Event| { let _ = tx.unbounded_send(e); };
    log(&format!("sessão: início, foco={}, esconder={:?}, iniciador={}", plan.focus, plan.hide, plan.launcher.mode()));
    // the game screen is never among the ones turned off
    let mut plan = plan;
    plan.hide.retain(|h| !h.eq_ignore_ascii_case(&plan.focus));

    // Never overwrite an unfinished (or unreadable) recovery record.
    if journal_path.try_exists().unwrap_or(true) {
        return send(Event::RestoreFailed(t("Reabra o Console Mode para concluir a restauração da sessão").into()));
    }

    let needs_fse = plan.use_fse && !desk.simulated() && crate::gaming_home::active() != Some(true);
    if needs_fse && (crate::gaming_home::supported() != Some(true) || crate::gaming_home::active().is_none()) {
        return send(Event::Failed(t("Não foi possível iniciar a sessão com FSE").into()));
    }
    if plan.use_fse && !desk.simulated() && !cm_platform::fse_win::status().is_ok_and(|s| s.registered && s.selected) {
        return send(Event::Failed(t(crate::gaming_home::HOME_REQUIRED).into()));
    }

    // 1. the journal, before anything changes: without it there is no way back after a crash
    let backup = match desk.backup() { Ok(b) => b, Err(e) => return send(Event::Failed(tf("Não deu para guardar o setup das telas: {0}", &[&e]))) };
    let mut journal = Journal { started_at: Journal::now(), launcher: plan.launcher.mode().into(), displays_backup: backup.clone(), audio_before: desk.audio_default().unwrap_or_default(), ..Default::default() };
    // icons and pointer are read before the screens change, and go in the journal with the rest
    let data_dir = journal_path.parent().unwrap_or(std::path::Path::new(".")).to_path_buf();
    let mut side = Side::new(plan.extras.clone(), desk.simulated(), &data_dir, plan.launcher == Launcher::Xbox, plan.steam_game);
    side.snapshot(&mut journal);
    // the TV's going-back step goes in the journal before the TV is touched, so a crash still does it
    journal.tv = plan.tv.restore_step();
    if let Err(e) = session::write_journal(&journal_path, &journal) {
        return send(Event::Failed(tf("Não deu para gravar o diário da sessão ({0}); nada foi alterado", &[&e])));
    }
    // An unavailable integration must not prevent play if the screen is already usable.
    if let Err(e) = run_action(desk.as_mut(), &plan.automation.on_start, Trigger::Start) {
        send(Event::ActionFailed(e));
    }
    // wake the TV and switch it to the PC first, so the game screen is there when it is turned on
    if plan.tv.is_enabled() { desk.tv_on(&plan.tv, &data_dir); }

    // 2. the desk; any failure from here on puts it back
    let undo = |desk: &mut Box<dyn Desk>, journal: &mut Journal, side: &mut Side, why: String| {
        send(Event::Restoring);
        send(finish_session(desk.as_mut(), side, journal, &journal_path, &plan, Err(why)));
    };
    let started = Instant::now();
    let timeout = plan.automation.wait();
    let progress = |seconds| send(Event::Waiting(seconds));
    if let Err(e) = wait_for_screen(started, timeout, || {
        if !desk.prepare_screen(&plan.focus) { return Ok(false); }
        if let Some(mode) = &plan.mode { desk.try_session_mode(&plan.focus, mode)?; }
        Ok(true)
    }, &rx, progress) {
        return undo(&mut desk, &mut journal, &mut side, e);
    }
    side.hide_icons(&journal);
    if let Err(e) = desk.focus(&plan.focus) { return undo(&mut desk, &mut journal, &mut side, tf("A tela de jogo não ligou: {0}", &[&e])); }
    send(Event::Step(0));
    if !plan.hide.is_empty() { if let Err(e) = desk.hide(&plan.hide) { return undo(&mut desk, &mut journal, &mut side, tf("Não deu para desligar as outras telas: {0}", &[&e])); } }
    send(Event::Step(1));
    let mut mode_applied = true;
    if let Some(m) = &plan.mode {
        if timeout.is_zero() {
            // Keep the original single, best-effort attempt when extra waiting is disabled.
            if let Err(e) = desk.set_mode(&plan.focus, m) {
                mode_applied = false;
                log(&format!("sessão: modo não aplicado: {e}"));
            }
        } else if !desk.current_mode(&plan.focus).is_some_and(|actual| m.is_met_by(&actual)) {
            if let Err(e) = wait_for_screen(started, timeout,
                || desk.try_session_mode(&plan.focus, m).map(|()| true), &rx, progress) {
                return undo(&mut desk, &mut journal, &mut side, e);
            }
        }
    }
    if plan.hdr && desk.hdr_state(&plan.focus) == Some(false) {
        journal.hdr_turned_on = plan.focus.clone();
        if let Err(e) = session::write_journal(&journal_path, &journal) {
            journal.hdr_turned_on.clear();
            log(&format!("HDR: não deu para gravar o diário ({e}); não aplicado"));
        } else if let Err(e) = desk.hdr_on(&plan.focus) {
            // The OS operation may have partially succeeded; keep the undo record.
            log(&format!("sessão: HDR não ligou: {e}"));
        }
    }
    if plan.vrr { video::apply_vrr(desk.as_mut(), &mut journal, &journal_path); }
    send(Event::Hdr(desk.hdr_state(&plan.focus)));
    send(Event::Vrr(Some(cm_core::video_features::vrr_enabled(&desk.vrr_read().unwrap_or_default()))));
    if !plan.audio.is_empty() && !journal.audio_before.is_empty() {
        if let Err(e) = desk.set_audio(&plan.audio) { log(&format!("sessão: áudio não trocou: {e}")); }
    } else if !plan.audio.is_empty() {
        log("sessão: áudio não trocou porque não foi possível guardar a saída anterior");
    }
    send(Event::Step(2));

    // 3. a setup nobody confirmed yet: ask on the game screen, roll back if nobody answers
    // (a simulated desk skips it, unless a test asks for it with CM2_SIMULATED_CONFIRM)
    if plan.needs_confirm && (!desk.simulated() || std::env::var_os("CM2_SIMULATED_CONFIRM").is_some()) {
        send(Event::Confirm(desk.screen_rect(&plan.focus)));
        let answer = rx.recv_timeout(CONFIRM_TIMEOUT);
        if !matches!(answer, Ok(Command::Confirmed(true))) {
            return undo(&mut desk, &mut journal, &mut side, t("A tela de jogo não foi confirmada; tudo voltou como estava").into());
        }
        // Windows may accept a nearby mode, or fall back when HDR starts. The user's
        // answer then covers this session, not a future attempt at the requested mode.
        if mode_applied && confirmed_mode_matches(desk.as_mut(), &plan.focus, plan.mode.as_ref()) {
            send(Event::Confirmed);
        }
    }

    if needs_fse && crate::gaming_home::active() != Some(true) {
        // Recheck after screen confirmation: the selection may have changed while preparing.
        if !cm_platform::fse_win::status().is_ok_and(|s| s.registered && s.selected) {
            return undo(&mut desk, &mut journal, &mut side, t(crate::gaming_home::HOME_REQUIRED).into());
        }
        journal.exit_fse = true;
        if session::write_journal(&journal_path, &journal).is_err() {
            return undo(&mut desk, &mut journal, &mut side, t("Não foi possível iniciar a sessão com FSE").into());
        }
        log("sessão: solicitando o FSE com a Home do Console Mode");
        if let Err(error) = crate::gaming_home::session_state(true) {
            log(&format!("sessão: FSE não entrou: {error}"));
            return undo(&mut desk, &mut journal, &mut side, t("Não foi possível iniciar a sessão com FSE").into());
        }
        if !cm_platform::fse_win::status().is_ok_and(|s| s.selected) {
            return undo(&mut desk, &mut journal, &mut side, t("O Windows não manteve a Home escolhida. A FSE continua usando a Home definida pelo sistema.").into());
        }
    }
    if matches!(rx.try_recv(), Ok(Command::Stop) | Err(mpsc::TryRecvError::Disconnected)) {
        return undo(&mut desk, &mut journal, &mut side, t("Sessão encerrada").into());
    }

    // RTSS: the frame limit and the counter, once the screen is confirmed
    side.start_fps(&mut journal, &journal_path);

    // 4. the launcher
    let mut watch = Watch::new(&plan.launcher, &plan.card_name);
    let mut playnite = None;
    match &plan.launcher {
        Launcher::BigPicture => {
            if !cm_platform::launch::start_big_picture() {
                return undo(&mut desk, &mut journal, &mut side, tf("Não deu para abrir {0}", &[&plan.card_name]));
            }
            if let Some(id) = plan.steam_game { std::thread::sleep(Duration::from_millis(1500)); cm_platform::launch::open(&format!("steam://rungameid/{id}")); }
        }
        Launcher::Xbox => {
            if crate::gaming_home::active() == Some(true) {
                cm_platform::launch::open("msxbox:");
            } else {
                cm_platform::launch::start_xbox();
            }
        }
        Launcher::Playnite => {
            playnite = cm_platform::launch::start_playnite(&plan.playnite_path);
            if playnite.is_none() {
                return undo(&mut desk, &mut journal, &mut side, tf("Não deu para abrir {0}", &[&plan.card_name]));
            }
        }
        Launcher::Custom { path, args, .. } => {
            watch.custom_pid = cm_platform::launch::start_exe(path, args);
            if watch.custom_pid.is_none() { return undo(&mut desk, &mut journal, &mut side, tf("Não deu para abrir {0}", &[&path])); }
        }
    }
    side.launched();
    send(Event::Step(3));
    send(Event::Running);
    log("sessão: iniciador aberto, acompanhando");

    // 5. follow the launcher until it closes or the user ends the session
    let rect = desk.screen_rect(&plan.focus);
    let handoff_deadline = Instant::now() + Duration::from_secs(15);
    let mut focus_launcher = plan.use_fse && !desk.simulated() && plan.steam_game.is_none();
    let reason = loop {
        match rx.recv_timeout(Duration::from_millis(if watch.appeared { 2000 } else { 1500 })) {
            Ok(Command::Stop) => break t("Sessão encerrada").to_string(),
            Ok(Command::SetFps(fps)) => side.set_fps_live(fps, &mut journal, &journal_path),
            Ok(Command::SetVrr(on)) => { let state = video::vrr_from_menu(desk.as_mut(), &mut journal, &journal_path, on); send(Event::Vrr(state)); }
            Ok(Command::SetHdr(on)) => { let state = video::hdr_from_menu(desk.as_mut(), &mut journal, &journal_path, &plan.focus, on); send(Event::Hdr(state)); }
            Ok(Command::Confirmed(_)) | Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break t("O app fechou").to_string(),
        }
        if focus_launcher && Instant::now() < handoff_deadline {
            if let Some(window) = watch.launcher_window() {
                use cm_platform::launch as l;
                if l::fse_foreground() == l::FseForeground::Xbox {
                    cm_platform::session_menu_win::activate(window.hwnd);
                }
                let ready = plan.launcher != Launcher::BigPicture || l::fullscreen_big_picture(&window);
                if ready {
                    focus_launcher = false;
                }
            }
        }
        if let Some(why) = watch.tick(rect) { break why; }
        side.tick(desk.as_mut(), &mut journal, &journal_path, &plan.focus, watch.appeared);
    };
    log(&format!("sessão: fim ({reason}); restaurando"));
    send(Event::Restoring);
    if plan.close_launcher && playnite.is_some_and(|app| app.request_close(watch.window)) {
        log("restauração: solicitado o fechamento do Playnite aberto pela sessão");
    }
    send(finish_session(desk.as_mut(), &mut side, &mut journal, &journal_path, &plan, Ok(reason)));
}

fn confirmed_mode_matches(desk: &mut dyn Desk, focus: &str, requested: Option<&DisplayMode>) -> bool {
    requested.is_none_or(|mode| desk.current_mode(focus).is_some_and(|actual| mode.is_met_by(&actual)))
}

/// Ends the session: a game profile still in effect is undone, then everything is put back.
fn finish_session(desk: &mut dyn Desk, side: &mut Side, journal: &mut Journal, journal_path: &Path, plan: &Plan, outcome: Result<String, String>) -> Event {
    let launcher_started = outcome.is_ok();
    // JoyChromium opened from the menu leaves full screen and stays as a window (1.7: first thing of the restore)
    crate::helper_apps::session_ended();
    side.finish(desk, journal, journal_path, &plan.focus);
    let r = Restore {
        sim: desk.simulated(), data_dir: side.data_dir(), big_picture: launcher_started && plan.launcher == Launcher::BigPicture,
        steam_to_tray: plan.close_launcher, parks: side.parks(), counter: side.counter(),
    };
    let restored = restore(desk, journal, journal_path, &r);
    // Pair the start and stop even on cancellation, but never turn off a projector
    // before Windows is done with its display. An optional tool cannot hold up the TV.
    let exit_action = if matches!(restored, RestoreOutcome::Complete | RestoreOutcome::ExtrasArchived { .. })
        && (launcher_started || !plan.automation.on_start.is_empty()) {
        run_action(desk, &plan.automation.on_stop, Trigger::Stop)
    } else { Ok(()) };
    if let Some(warning) = restored.warning() {
        return Event::RestoreFailed(warning.into());
    }
    match outcome {
        Ok(reason) => match exit_action {
            Ok(()) => Event::Ended(reason),
            Err(e) => Event::Failed(crate::tv::action_error(e).into()),
        },
        Err(why) => Event::Failed(why),
    }
}

#[derive(Debug, PartialEq)]
pub enum RestoreOutcome { Complete, Archived, ExtrasArchived { icons: bool, rtss: bool }, Pending }

impl RestoreOutcome {
    pub fn warning(&self) -> Option<&'static str> {
        match self {
            Self::Complete => None,
            Self::Archived => Some(t("Confira as telas do PC. O Windows não confirmou a restauração. O backup foi preservado.")),
            Self::ExtrasArchived { icons: true, rtss: true } => Some(t("Confira os ícones da área de trabalho e o limite de FPS no RTSS. O backup foi preservado.")),
            Self::ExtrasArchived { icons: true, .. } => Some(t("Confira se os ícones da área de trabalho estão visíveis. O backup foi preservado.")),
            Self::ExtrasArchived { .. } => Some(t("Confira o limite de FPS no RTSS. O backup foi preservado.")),
            Self::Pending => Some(t("Reabra o Console Mode para concluir a restauração da sessão")),
        }
    }
}

/// Puts the desk back as the journal says; the journal is deleted only when that worked.
/// Same order as 1.7: Big Picture and Steam's window, HDR, screens, audio, then icons, pointer, RTSS.
fn restore(desk: &mut dyn Desk, j: &Journal, journal_path: &Path, r: &Restore) -> RestoreOutcome {
    if r.big_picture {
        if !cm_platform::launch::close_big_picture(6000) { log("restauração: Big Picture não fechou"); }
        session_extras::steam_to_tray(r.steam_to_tray, r.sim);
    }
    restore_with_fse(desk, j, journal_path, r, |exit, home| {
        let fse_restored = !exit || r.sim || crate::gaming_home::active() == Some(false)
            || crate::gaming_home::session_state(false).map_err(|error| log(&format!("restauração: FSE não saiu: {error}"))).is_ok();
        let home_restored = home.is_none_or(|home| r.sim || (fse_restored
            && cm_platform::fse_win::restore_session_home(home.previous.as_deref())
                .map_err(|error| log(&format!("restauração: a Home anterior não voltou: {error}"))).is_ok()));
        (fse_restored, home_restored)
    })
}

fn restore_with_fse(
    desk: &mut dyn Desk, j: &Journal, journal_path: &Path, r: &Restore,
    restore_fse: impl FnOnce(bool, Option<&session::FseHomeRestore>) -> (bool, bool),
) -> RestoreOutcome {
    let (fse_restored, home_restored) = restore_fse(j.exit_fse, j.fse_home.as_ref());
    let (hdr_on_restored, hdr_off_restored) = video::restore_hdr(desk, j);
    let vrr_restored = video::restore_vrr(desk, j);
    let screens = if j.displays_backup.is_empty() { Ok(()) } else { desk.restore(&j.displays_backup) };
    let audio = if j.audio_before.is_empty() { Ok(()) } else { desk.set_audio(&j.audio_before) };
    let mut rest = j.remaining_after_restore(screens.is_ok(), audio.is_ok(), fse_restored, home_restored);
    session_extras::restore_extras(r, j, &mut rest);
    if let Some(step) = &j.tv { desk.tv_back(step, r.data_dir); }
    if let Err(error) = &screens { log(&format!("restauração: as telas não voltaram por completo ({error})")); }
    if let Err(error) = &audio { log(&format!("restauração: o áudio não voltou ({error})")); }

    if !hdr_on_restored { rest.hdr_turned_on = j.hdr_turned_on.clone(); }
    if !hdr_off_restored { rest.hdr_turned_off = j.hdr_turned_off.clone(); }
    if !vrr_restored { rest.vrr = j.vrr.clone(); }
    let other_steps_done = fse_restored && home_restored && audio.is_ok()
        && hdr_on_restored && hdr_off_restored && vrr_restored;
    persist_restore(desk, journal_path, j, &rest, screens.is_ok(), other_steps_done)
}

fn persist_restore(desk: &dyn Desk, journal_path: &Path, j: &Journal, rest: &Journal, screens_done: bool, other_steps_done: bool) -> RestoreOutcome {
    let icons = rest.desktop_icons_hidden;
    let rtss = rest.rtss.is_some();
    let complete = screens_done && other_steps_done && !icons && !rtss;
    let persisted = if complete { session::delete_journal(journal_path) }
        else { session::write_journal(journal_path, rest) };
    match persisted {
        Ok(()) => {
            // Keep the backup if the recovery record could not be updated or removed.
            if screens_done && !desk.simulated() {
                remove_desk_backup(journal_path, Path::new(&j.displays_backup));
            }
            if complete {
                log("restauração: concluída");
                return RestoreOutcome::Complete;
            }
            // A stale display layout can never match after a monitor is removed. Don't replay
            // it forever or let the next session overwrite the only copy of the old setup.
            // Never retire a pending audio, HDR, VRR or Home repair along with a stale layout.
            // A removed RTSS installation must not lock out Play forever. Preserve the old
            // limit and icon visibility in the archive and surface the specific warning.
            let extras_only = screens_done && (icons || rtss);
            if other_steps_done && (extras_only || (!screens_done && desk.desktop_available())) {
                match session::archive_journal(journal_path) {
                    Ok(path) => {
                        log(&format!("restauração: backup preservado em {}", path.display()));
                        return if extras_only { RestoreOutcome::ExtrasArchived { icons, rtss } } else { RestoreOutcome::Archived };
                    }
                    Err(e) => log(&format!("restauração: falha ao arquivar o diário ({e})")),
                }
            }
            log("restauração: o diário fica para a próxima abertura");
            RestoreOutcome::Pending
        }
        Err(error) => {
            log(&format!("restauração: não foi possível atualizar o diário ({error}); preservando o backup"));
            RestoreOutcome::Pending
        }
    }
}

/// WinDesk writes an absolute, canonical `desk-<pid>-<timestamp>.ccd` next to the
/// journal. Never delete an unrelated path supplied by an old or damaged record.
fn remove_desk_backup(journal: &Path, backup: &Path) {
    let Some(name) = backup.file_name().and_then(|n| n.to_str()) else { return };
    let Some((pid, stamp)) = name.strip_prefix("desk-").and_then(|s| s.strip_suffix(".ccd")).and_then(|s| s.split_once('-')) else { return };
    if pid.parse::<u32>().is_err() || stamp.parse::<u128>().is_err() { return; }
    let Some(dir) = journal.parent().and_then(|p| p.canonicalize().ok()) else { return };
    if backup.parent() == Some(dir.as_path()) { let _ = std::fs::remove_file(backup); }
}

/// Following one launcher (1.7's Tick, the exit rules are in cm_core::session).
struct Watch {
    launcher: Launcher,
    appeared: bool,
    absent: u32,
    moved: u32,
    window: isize,
    missing_since: Option<Instant>,
    custom_pid: Option<u32>,
    custom_name: String,
    /// The card's name for the "closed" message (empty: the process name).
    card_name: String,
    handed_off: bool,
    gone_since: Option<Instant>,
    launched: Instant,
    timeout_logged: bool,
}

impl Watch {
    fn new(l: &Launcher, card_name: &str) -> Self {
        let custom_name = match l { Launcher::Custom { path, watch, .. } => session::watched_process(path, watch), _ => String::new() };
        Watch { launcher: l.clone(), appeared: false, absent: 0, moved: 0, window: 0, missing_since: None, custom_pid: None, custom_name, card_name: card_name.to_string(), handed_off: false, gone_since: None, launched: Instant::now(), timeout_logged: false }
    }

    /// Some(reason) when the session is over.
    fn launcher_window(&self) -> Option<cm_platform::launch::Win> {
        use cm_platform::launch as l;
        match &self.launcher {
            Launcher::BigPicture => l::big_picture_window(),
            Launcher::Playnite => l::playnite_window(),
            Launcher::Custom { .. } => l::process_windows(&self.custom_name).into_iter().max_by_key(|w| w.area()),
            Launcher::Xbox => None,
        }
    }

    fn tick(&mut self, rect: Option<(i32, i32, i32, i32)>) -> Option<String> {
        use cm_platform::launch as l;
        match &self.launcher {
            // Xbox mode has no window to follow: it ends from the session menu
            Launcher::Xbox => None,
            Launcher::BigPicture => {
                match l::big_picture_window() {
                    Some(w) => {
                        if !self.appeared { log("sessão: Big Picture apareceu"); }
                        self.appeared = true;
                        self.absent = 0;
                        if let Some(r) = rect { if self.moved < 8 && !centered_on(&w, r) { l::move_to(w.hwnd, r); self.moved += 1; } }
                        None
                    }
                    None => { if self.appeared { self.absent += 1; } session::big_picture_exit(self.appeared, self.absent).then(|| t("O Big Picture fechou").into()) }
                }
            }
            Launcher::Playnite => {
                let showing = l::playnite_window();
                if let Some(w) = &showing { if !self.appeared { log("sessão: Playnite apareceu"); } self.appeared = true; self.window = w.hwnd; }
                if !self.appeared { return None; }
                let put_away = showing.is_none() && l::is_put_away(self.window);
                if showing.is_some() || put_away { self.missing_since = None; } else if self.missing_since.is_none() { self.missing_since = Some(Instant::now()); }
                let running = l::is_running("Playnite.FullscreenApp");
                session::playnite_exit(running, showing.is_some(), self.missing_since.map(|t| t.elapsed()), put_away).then(|| t("O Playnite fechou").into())
            }
            Launcher::Custom { watch, .. } => {
                let running = l::is_running(&self.custom_name);
                if !running && !self.handed_off && watch.trim().is_empty() {
                    if let Some(pid) = self.custom_pid {
                        if let Some(target) = session::hand_off_target(&l::processes(), pid) {
                            if target != self.custom_name {
                                log(&format!("sessão: {} abriu {target} e fechou; acompanhando {target}", self.custom_name));
                                self.custom_name = target;
                                self.handed_off = true;
                                self.appeared = false;
                                return None;
                            }
                        }
                    }
                }
                if running {
                    if !self.appeared { log(&format!("sessão: processo {} apareceu", self.custom_name)); }
                    self.appeared = true;
                    self.gone_since = None;
                } else if self.appeared {
                    self.gone_since.get_or_insert_with(Instant::now);
                } else if !self.timeout_logged && self.launched.elapsed() > session::CUSTOM_APPEAR_TIMEOUT {
                    self.timeout_logged = true;
                    log(&format!("sessão: {} não apareceu; a sessão continua até ser encerrada pelo menu", self.custom_name));
                }
                session::custom_exit(self.appeared, running, self.gone_since.map(|t| t.elapsed())).then(|| tf("{0} fechou", &[if self.card_name.is_empty() { &self.custom_name } else { &self.card_name }]))
            }
        }
    }
}

fn centered_on(w: &cm_platform::launch::Win, r: (i32, i32, i32, i32)) -> bool {
    let (cx, cy) = ((w.rect.0 + w.rect.2) / 2, (w.rect.1 + w.rect.3) / 2);
    cx >= r.0 && cx < r.2 && cy >= r.1 && cy < r.3
}

/// A session that died mid-way (crash, power): undo it before anything else (1.7's recovery).
pub fn recover(desk: &mut dyn Desk, journal_path: &Path) -> RestoreOutcome {
    let Some(j) = session::read_journal(journal_path) else {
        if journal_path.try_exists().unwrap_or(true) {
            log("recuperação: diário ilegível; preservado, novas sessões bloqueadas");
            return RestoreOutcome::Pending;
        }
        return RestoreOutcome::Complete;
    };
    log(&format!("recuperação: sessão de {} ficou aberta; restaurando", j.launcher));
    // it was parked before the crash, or may have been: the pointer goes back if its old spot is on a screen
    let r = Restore { sim: desk.simulated(), data_dir: journal_path.parent().unwrap_or(std::path::Path::new(".")), big_picture: false, steam_to_tray: false, parks: u32::from(j.pointer.is_some()), counter: &cm_platform::rtss::Counter::new() };
    restore(desk, &j, journal_path, &r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cm_core::tv::TvRestore;

    #[test]
    fn a_fallback_mode_is_not_remembered_as_the_requested_mode() {
        let mut desk = SimulatedDesk::default();
        let target = DisplayMode { width: 3840, height: 2160, frequency: 120 };
        assert!(confirmed_mode_matches(&mut desk, "TV", None));
        assert!(!confirmed_mode_matches(&mut desk, "TV", Some(&target)));
        desk.mode = Some(DisplayMode { frequency: 60, ..target.clone() });
        assert!(!confirmed_mode_matches(&mut desk, "TV", Some(&target)));
        desk.mode = Some(DisplayMode { frequency: 119, ..target.clone() });
        assert!(confirmed_mode_matches(&mut desk, "TV", Some(&target)));
    }

    #[test]
    fn discovery_is_optional_immediate_or_bounded() {
        let (_tx, rx) = mpsc::channel();
        wait_for_screen(Instant::now(), Duration::ZERO, || panic!("off must not query the display"), &rx, |_| panic!()).unwrap();
        wait_for_screen(Instant::now(), Duration::from_secs(120), || Ok(true), &rx, |_| panic!("already ready")).unwrap();
        let mut countdown = Vec::new();
        let error = wait_for_screen(Instant::now(), Duration::from_millis(45), || Ok(false), &rx, |s| countdown.push(s));
        assert!(error.is_err());
        assert_eq!(countdown, [1]);
        assert_eq!(SessionAutomation { wait_seconds: 500, ..Default::default() }.wait().as_secs(), 120);
    }

    #[test]
    fn mode_recheck_cannot_extend_the_deadline_or_lose_a_stop_during_a_driver_call() {
        let (tx, rx) = mpsc::channel();
        let expired = Instant::now() - Duration::from_secs(16);
        assert!(wait_for_screen(expired, Duration::from_secs(15), || panic!("deadline expired"), &rx, |_| panic!()).is_err());
        let result = wait_for_screen(Instant::now(), Duration::from_secs(15), || {
            tx.send(Command::Stop).unwrap();
            Ok(true)
        }, &rx, |_| panic!());
        assert!(result.is_err());
    }

    /// Real scripts and engine, simulated CCD. No touching the user's displays, audio or launchers.
    #[derive(Default)]
    struct Projector {
        dir: PathBuf, probes_before_ready: usize, restore_ok: bool,
        mode_failures: usize, applied: Option<DisplayMode>, reset_on_hide: bool,
    }
    impl Projector {
        fn record(&self, step: &str) {
            use std::io::Write;
            let mut file = std::fs::OpenOptions::new().create(true).append(true).open(self.dir.join("trace")).unwrap();
            writeln!(file, "{step}").unwrap();
        }
    }
    impl Desk for Projector {
        fn simulated(&self) -> bool { true }
        fn backup(&mut self) -> Result<String, String> { self.record("backup"); Ok("backup".into()) }
        fn restore(&mut self, _: &str) -> Result<(), String> {
            self.record("restore");
            if self.restore_ok { Ok(()) } else { Err("CCD".into()) }
        }
        fn automate(&mut self, stored: &str, event: Trigger) -> Result<(), automation::Error> {
            automation::execute(stored, event)
        }
        fn prepare_screen(&mut self, id: &str) -> bool {
            assert_eq!(id, "projector");
            self.record("probe");
            if self.probes_before_ready == 0 { return true; }
            self.probes_before_ready -= 1;
            false
        }
        fn focus(&mut self, _: &str) -> Result<(), String> { self.record("focus"); Ok(()) }
        fn hide(&mut self, _: &[String]) -> Result<(), String> {
            self.record("hide");
            if self.reset_on_hide { self.applied = None; }
            Ok(())
        }
        fn current_mode(&mut self, _: &str) -> Option<DisplayMode> { self.applied.clone() }
        fn set_mode(&mut self, _: &str, m: &DisplayMode) -> Result<(), String> {
            if self.mode_failures > 0 {
                self.mode_failures -= 1;
                self.record("rejected");
                return Err("ChangeDisplaySettingsExW: -1".into());
            }
            self.record("mode");
            self.applied = Some(m.clone());
            Ok(())
        }
        fn hdr_on(&mut self, _: &str) -> Result<bool, String> { unreachable!() }
        fn hdr_off(&mut self, _: &str) -> Result<(), String> { unreachable!() }
        fn audio_default(&mut self) -> Option<String> { None }
        fn set_audio(&mut self, _: &str) -> Result<(), String> { unreachable!() }
        fn screen_rect(&mut self, _: &str) -> Option<(i32, i32, i32, i32)> { None }
    }

    fn projector_plan(dir: &Path) -> Plan {
        let file = dir.join("automation.cmd");
        std::fs::write(&file, "@echo %CONSOLEMODE_EVENT%>>trace\r\n").unwrap();
        let action = automation::store(file.to_str().unwrap()).unwrap();
        Plan {
            automation: SessionAutomation { on_start: action.clone(), on_stop: action, wait_seconds: 120 },
            focus: "projector".into(), hide: vec!["pc".into()], use_fse: false, mode: None,
            hdr: false, vrr: false, audio: String::new(), playnite_path: String::new(), steam_game: None,
            close_launcher: false, needs_confirm: false, extras: Extras::default(),
            card_name: String::new(), tv: TvControl::default(),
            launcher: Launcher::Custom { path: std::env::var("ComSpec").unwrap(), args: "/d /c exit 0".into(), watch: String::new() },
        }
    }

    #[test]
    fn session_orders_real_actions_around_delayed_detection_cancel_and_restore() {
        use std::fs;
        for (cancel, restore_ok) in [(false, true), (true, true), (false, false)] {
            let dir = std::env::temp_dir().join(format!("cm2-projector-{}-{cancel}-{restore_ok}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            let journal = dir.join("session.json");
            let plan = projector_plan(&dir);
            let action = plan.automation.on_start.clone();
            let desk = Projector { dir: dir.clone(), probes_before_ready: 2, restore_ok, ..Default::default() };
            let mut handle = start(plan, Box::new(desk), journal.clone());
            let deadline = Instant::now() + Duration::from_secs(12);
            let mut launched = false;
            let mut restoring = false;
            let mut cancelled = false;
            loop {
                assert!(Instant::now() < deadline, "did not finish early");
                match handle.events.try_recv() {
                    Ok(Event::Waiting(s)) if s > 0 && !cancelled => {
                        let state = fs::read_to_string(&journal).unwrap();
                        assert!(!state.contains(&action) && !state.contains("automation.cmd"));
                        if cancel { handle.commands.send(Command::Stop).unwrap(); cancelled = true; }
                    }
                    Ok(Event::Running) => { launched = true; handle.commands.send(Command::Stop).unwrap(); }
                    Ok(Event::Restoring) => restoring = true,
                    Ok(Event::Failed(_)) => { assert!(cancel && restore_ok); break; }
                    Ok(Event::RestoreFailed(_)) => { assert!(!restore_ok); break; }
                    Ok(Event::Ended(_)) => { assert!(!cancel && restore_ok); break; }
                    Ok(_) => {}
                    Err(fmpsc::TryRecvError::Empty) => std::thread::sleep(Duration::from_millis(10)),
                    Err(e) => panic!("engine disconnected: {e}"),
                }
            }
            assert!(restoring);
            assert_eq!(launched, !cancel);
            assert!(!journal.exists());
            assert_eq!(archives(&dir).len(), usize::from(!restore_ok));
            let trace = fs::read_to_string(dir.join("trace")).unwrap();
            let mut expected = vec!["backup", "start", "probe"];
            if !cancel { expected.extend(["probe", "probe", "focus", "hide"]); }
            expected.push("restore");
            if restore_ok { expected.push("stop"); }
            assert_eq!(trace.lines().collect::<Vec<_>>(), expected);
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn live_edid_retries_the_mode_before_hiding_the_pc_and_runs_each_action_once() {
        use std::fs;
        for (wait, cancel, reset) in [(15, false, false), (15, false, true), (1, false, false), (15, true, false), (0, false, false)] {
            let dir = std::env::temp_dir().join(format!("cm2-edid-{}-{wait}-{cancel}-{reset}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            let journal = dir.join("session.json");
            let mut plan = projector_plan(&dir);
            plan.mode = Some(DisplayMode { width: 3840, height: 2160, frequency: 120 });
            plan.automation.wait_seconds = wait;
            let desk = Projector { dir: dir.clone(), mode_failures: 1, restore_ok: true, reset_on_hide: reset, ..Default::default() };
            let mut handle = start(plan, Box::new(desk), journal.clone());
            let deadline = Instant::now() + Duration::from_secs(10);
            let mut running = false;
            let mut waiting = false;
            loop {
                assert!(Instant::now() < deadline);
                match handle.events.try_recv() {
                    Ok(Event::Waiting(s)) => {
                        waiting = s > 0;
                        if cancel && waiting { handle.commands.send(Command::Stop).unwrap(); }
                    }
                    Ok(Event::Running) => {
                        assert!(!waiting && !running);
                        running = true;
                        handle.commands.send(Command::Stop).unwrap();
                    }
                    Ok(Event::Failed(_)) => { assert!(cancel || wait == 1); break; }
                    Ok(Event::Ended(_)) => { assert!(running); break; }
                    Ok(Event::RestoreFailed(e)) => panic!("{e}"),
                    Ok(_) => {}
                    Err(fmpsc::TryRecvError::Empty) => std::thread::sleep(Duration::from_millis(10)),
                    Err(e) => panic!("engine disconnected: {e}"),
                }
            }
            let expected = if wait == 0 {
                "backup start focus hide rejected restore stop"
            } else if cancel || wait == 1 {
                "backup start probe rejected restore stop"
            } else if reset {
                "backup start probe rejected probe mode focus hide mode restore stop"
            } else {
                "backup start probe rejected probe mode focus hide restore stop"
            };
            assert_eq!(running, !cancel && wait != 1);
            assert!(!journal.exists());
            assert_eq!(fs::read_to_string(dir.join("trace")).unwrap().lines().collect::<Vec<_>>().join(" "), expected);
            fs::remove_dir_all(dir).unwrap();
        }
    }

    /// Writes down what the restore asks of it; `screens_ok`: whether the screens come back.
    struct Recorder { calls: Vec<String>, screens_ok: bool, audio_ok: bool, primary: bool }

    impl Desk for Recorder {
        fn desktop_available(&self) -> bool { self.primary }
        fn backup(&mut self) -> Result<String, String> { Ok("b".into()) }
        fn restore(&mut self, _: &str) -> Result<(), String> { self.calls.push("telas".into()); if self.screens_ok { Ok(()) } else { Err("x".into()) } }
        fn focus(&mut self, _: &str) -> Result<(), String> { Ok(()) }
        fn hide(&mut self, _: &[String]) -> Result<(), String> { Ok(()) }
        fn set_mode(&mut self, _: &str, _: &DisplayMode) -> Result<(), String> { Ok(()) }
        fn hdr_on(&mut self, _: &str) -> Result<bool, String> { Ok(false) }
        fn hdr_off(&mut self, _: &str) -> Result<(), String> { Ok(()) }
        fn audio_default(&mut self) -> Option<String> { None }
        fn set_audio(&mut self, _: &str) -> Result<(), String> { self.calls.push("áudio".into()); if self.audio_ok { Ok(()) } else { Err("x".into()) } }
        fn screen_rect(&mut self, _: &str) -> Option<(i32, i32, i32, i32)> { None }
        fn tv_back(&mut self, step: &TvRestore, _: &Path) { self.calls.push(format!("tv {}", step.host)); }
        fn simulated(&self) -> bool { true }
    }

    fn journal_with_tv(dir: &Path) -> (PathBuf, Journal) {
        let _ = std::fs::create_dir_all(dir);
        let path = dir.join("session.json");
        let j = Journal { displays_backup: "backup".into(), launcher: "bigPicture".into(), tv: Some(TvRestore { provider: "androidTv".into(), host: "10.0.0.2".into(), restore_command: String::new(), standby: true }), ..Default::default() };
        session::write_journal(&path, &j).unwrap();
        (path, j)
    }

    #[test]
    fn the_tv_goes_back_after_the_screens_also_when_recovering_from_a_crash() {
        let dir = std::env::temp_dir().join(format!("cm2-engine-tv-{}", std::process::id()));
        let (path, _) = journal_with_tv(&dir);
        let mut desk = Recorder { calls: Vec::new(), screens_ok: true, audio_ok: true, primary: true };
        assert_eq!(recover(&mut desk, &path), RestoreOutcome::Complete);
        assert_eq!(desk.calls, ["telas", "tv 10.0.0.2"]);
        assert_eq!(session::read_journal(&path), None, "done: the journal is gone");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn failed_audio_and_fse_are_retried_without_repeating_successful_display_restore() {
        let dir = std::env::temp_dir().join(format!("cm2-engine-retry-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("session.json");
        let journal = Journal { displays_backup: "backup".into(), audio_before: "output".into(), exit_fse: true,
            fse_home: Some(session::FseHomeRestore { previous: Some("other".into()) }), ..Default::default() };
        session::write_journal(&path, &journal).unwrap();
        let mut desk = Recorder { calls: Vec::new(), screens_ok: true, audio_ok: false, primary: true };
        let counter = cm_platform::rtss::Counter::new();
        let r = Restore { sim: true, data_dir: &dir, big_picture: false, steam_to_tray: false, parks: 0, counter: &counter };
        restore_with_fse(&mut desk, &journal, &path, &r, |exit, home| {
            assert!(exit && home.is_some()); (false, false)
        });
        let pending = session::read_journal(&path).unwrap();
        assert!(pending.displays_backup.is_empty());
        assert_eq!(pending.audio_before, "output");
        assert!(pending.exit_fse && pending.fse_home.is_some());
        assert_eq!(desk.calls, ["telas", "áudio"]);
        desk.audio_ok = true;
        desk.calls.clear();
        restore_with_fse(&mut desk, &pending, &path, &r, |exit, home| {
            assert!(exit && home.is_some()); (true, true)
        });
        assert_eq!(desk.calls, ["áudio"]);
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_primary_keeps_the_journal_without_the_tv_step() {
        let dir = std::env::temp_dir().join(format!("cm2-engine-tv-fail-{}", std::process::id()));
        let (path, _) = journal_with_tv(&dir);
        let mut desk = Recorder { calls: Vec::new(), screens_ok: false, audio_ok: true, primary: false };
        assert_eq!(recover(&mut desk, &path), RestoreOutcome::Pending);
        assert_eq!(desk.calls, ["telas", "tv 10.0.0.2"]);
        let left = session::read_journal(&path).expect("kept for the next start");
        assert_eq!(left.tv, None, "the TV was already sent back: not twice");
        desk.screens_ok = true;
        assert_eq!(recover(&mut desk, &path), RestoreOutcome::Complete);
        assert_eq!(desk.calls, ["telas", "tv 10.0.0.2", "telas"]);
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    fn archives(dir: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path())
            .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with("session-recovery-")).collect()
    }

    #[test]
    fn cleanup_only_removes_a_generated_display_backup_next_to_its_journal() {
        let dir = std::env::temp_dir().join(format!("cm2-backup-scope-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("other")).unwrap();
        let dir = dir.canonicalize().unwrap();
        let journal = dir.join("session.json");
        let ours = dir.join("desk-1-2.ccd");
        for path in [dir.join("other").join("desk-1-2.ccd"), dir.join("profile.ccd"), dir.join("desk-not-ours.ccd"), ours.clone()] {
            std::fs::write(&path, b"sample").unwrap();
            remove_desk_backup(&journal, &path);
            assert_eq!(path.exists(), path != ours);
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn optional_restore_failures_remain_visible_without_blocking_the_next_session() {
        let dir = std::env::temp_dir().join(format!("cm2-recovery-extras-{}", std::process::id()));
        let (path, mut j) = journal_with_tv(&dir);
        j.rtss = Some(session::RtssBackup { framerate_limit: 97, limiter_enabled: true });
        j.desktop_icons_hidden = true;
        let desk = Recorder { calls: Vec::new(), screens_ok: true, audio_ok: true, primary: true };
        let mut rest = j.remaining_after_restore(true, true, true, true);
        rest.rtss = j.rtss.clone();
        rest.desktop_icons_hidden = true;
        let result = persist_restore(&desk, &path, &j, &rest, true, true);
        assert_eq!(result, RestoreOutcome::ExtrasArchived { icons: true, rtss: true });
        assert!(result.warning().is_some());
        assert!(!path.exists());
        let saved = session::read_journal(&archives(&dir)[0]).unwrap();
        assert_eq!(saved.rtss, j.rtss);
        assert!(saved.desktop_icons_hidden && saved.tv.is_none() && saved.displays_backup.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn desktop_alone_does_not_retire_a_failed_audio_restore() {
        let dir = std::env::temp_dir().join(format!("cm2-recovery-audio-{}", std::process::id()));
        let (path, mut j) = journal_with_tv(&dir);
        j.audio_before = "headphones".into();
        session::write_journal(&path, &j).unwrap();
        let mut desk = Recorder { calls: Vec::new(), screens_ok: false, audio_ok: false, primary: true };
        assert_eq!(recover(&mut desk, &path), RestoreOutcome::Pending);
        assert_eq!(session::read_journal(&path).unwrap().audio_before, "headphones");
        assert!(archives(&dir).is_empty());
        desk.audio_ok = true;
        assert_eq!(recover(&mut desk, &path), RestoreOutcome::Archived);
        assert!(session::read_journal(&archives(&dir)[0]).unwrap().audio_before.is_empty());
        assert_eq!(desk.calls, ["telas", "áudio", "tv 10.0.0.2", "telas", "áudio"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn stale_display_restore_keeps_the_backup_without_replaying_or_blocking_again() {
        use std::fs;
        let dir = std::env::temp_dir().join(format!("cm2-recovery-{}", std::process::id()));
        let (path, mut j) = journal_with_tv(&dir);
        let backup = dir.join("old.ccd");
        fs::write(&backup, b"original").unwrap();
        j.displays_backup = backup.to_str().unwrap().into();
        let mut desk = Recorder { calls: Vec::new(), screens_ok: false, audio_ok: true, primary: true };
        for n in 1..=2 {
            session::write_journal(&path, &j).unwrap();
            assert_eq!(recover(&mut desk, &path), RestoreOutcome::Archived);
            assert!(!path.exists());
            assert_eq!(archives(&dir).len(), n);
            let saved = session::read_journal(&archives(&dir)[0]).unwrap();
            assert_eq!(saved.displays_backup, j.displays_backup);
            assert_eq!(saved.tv, None);
            assert_eq!(fs::read(&backup).unwrap(), b"original");
            desk.calls.clear();
            assert_eq!(recover(&mut desk, &path), RestoreOutcome::Complete);
            assert!(desk.calls.is_empty());
        }
        // A fresh start must reach its power-on action, even with both old archives present.
        let plan = projector_plan(&dir);
        let projector = Projector { dir: dir.clone(), restore_ok: true, ..Default::default() };
        let mut handle = start(plan, Box::new(projector), path.clone());
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            assert!(Instant::now() < deadline);
            match handle.events.try_recv() {
                Ok(Event::Running) => handle.commands.send(Command::Stop).unwrap(),
                Ok(Event::Ended(_)) => break,
                Ok(Event::RestoreFailed(e) | Event::Failed(e)) => panic!("{e}"),
                Ok(_) => {}
                Err(fmpsc::TryRecvError::Empty) => std::thread::sleep(Duration::from_millis(10)),
                Err(e) => panic!("engine disconnected: {e}"),
            }
        }
        assert_eq!(fs::read_to_string(dir.join("trace")).unwrap().lines().collect::<Vec<_>>(),
                   ["backup", "start", "probe", "focus", "hide", "restore", "stop"]);
        assert!(!path.exists());
        assert_eq!(archives(&dir).len(), 2);
        assert_eq!(fs::read(&backup).unwrap(), b"original");
        fs::write(&path, b"{").unwrap();
        assert_eq!(recover(&mut desk, &path), RestoreOutcome::Pending);
        assert_eq!(fs::read(&path).unwrap(), b"{");
        fs::remove_dir_all(dir).unwrap();
    }
}
