//! Console Mode on Linux. The desktop worker owns the session and its recovery
//! record. Closing the GPUI window asks it to stop, then waits for its result.

mod view;

use std::{
    path::{Path, PathBuf},
    sync::mpsc::Sender,
    time::{Duration, Instant},
};

use cm_linux::launcher::Target;
use futures::StreamExt;
use gpui::{
    AnyWindowHandle, App, Bounds, Context, FocusHandle, KeyDownEvent, KeyUpEvent, TitlebarOptions, Window,
    WindowBounds, WindowDecorations, WindowOptions, prelude::*, px, size,
};

use super::{
    Card, Choice, Command, Event, Model, Settings,
    input::{self, Input, Key},
};
use crate::i18n::t;

const APP_ID: &str = "io.github.lippdev.ConsoleMode";
const CONFIRM_SECONDS: u64 = cm_linux::session::CONFIRM_TIMEOUT.as_secs();

pub fn run(fullscreen: bool, quit_after: Option<u64>) {
    let (playing, mut inputs) = input::spawn();
    gpui_platform::application().run(move |cx: &mut App| {
        cm_ui::init(cx);
        cm_ui::set_theme(2);
        cx.set_app_identity(APP_ID, "Console Mode");
        let display = cx.primary_display();
        let width = display
            .as_ref()
            .map(|d| {
                let area = d.bounds().size;
                (area.width * 0.8).min(area.height * 0.8 * 16. / 9.)
            })
            .unwrap_or(px(1280.));
        let bounds = Bounds::centered(display.as_ref().map(|d| d.id()), size(width, width * 9. / 16.), cx);
        let options = WindowOptions {
            window_bounds: Some(if fullscreen {
                WindowBounds::Fullscreen(bounds)
            } else {
                WindowBounds::Windowed(bounds)
            }),
            window_min_size: Some(size(px(640.), px(360.))),
            window_decorations: Some(WindowDecorations::Server),
            titlebar: Some(TitlebarOptions { title: Some("Console Mode".into()), ..Default::default() }),
            app_id: Some(APP_ID.into()),
            ..Default::default()
        };
        let window = cx
            .open_window(options, |window, cx| {
                let panel = cx.new(|cx| Panel::new(window.window_handle(), playing, cx));
                panel.read(cx).focus.clone().focus(window, cx);
                let weak = panel.downgrade();
                window.on_window_should_close(cx, move |_, cx| {
                    // We quit explicitly, after any outstanding desktop work completes.
                    weak.update(cx, |panel, cx| panel.request_quit(cx)).is_err()
                });
                panel
            })
            .expect("Não foi possível abrir a janela do Console Mode");
        cx.activate(true);
        cx.spawn(async move |cx| {
            while let Some(input) = inputs.next().await {
                if window
                    .update(cx, |panel, window, cx| match input {
                        Input::Connected { name, playstation } => {
                            panel.controller = Some(name);
                            panel.playstation = playstation;
                            cx.notify();
                        }
                        Input::Disconnected => {
                            panel.controller = None;
                            panel.playstation = false;
                            cx.notify();
                        }
                        Input::Accept(released) if accepts_pad(Key::Accept, window.is_window_active(), panel.phase) => {
                            panel.accept(released, window, cx);
                        }
                        Input::Press(key) if accepts_pad(key, window.is_window_active(), panel.phase) => {
                            panel.press(key, window, cx);
                        }
                        _ => {}
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        if let Some(seconds) = quit_after {
            cx.spawn(async move |cx| {
                cx.background_executor().timer(Duration::from_secs(seconds)).await;
                let _ = window.update(cx, |panel, _, cx| panel.request_quit(cx));
            })
            .detach();
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Loading,
    Ready,
    Picking(Instant),
    ConfirmRemoval,
    Saving,
    Starting,
    Confirm(Instant),
    Running,
    Restoring,
}

fn accepts_pad(key: Key, focused: bool, phase: Phase) -> bool {
    match key {
        Key::ExitSession => phase == Phase::Running,
        Key::Remove => focused && phase == Phase::Ready,
        _ => focused && phase != Phase::Running,
    }
}

fn accepts_keyboard(key: Key, held: bool) -> bool {
    !held || matches!(key, Key::Left | Key::Right | Key::Up | Key::Down)
}

fn keyboard_key(name: &str) -> Option<Key> {
    Some(match name {
        "left" => Key::Left,
        "right" => Key::Right,
        "up" => Key::Up,
        "down" => Key::Down,
        "enter" | "space" => Key::Accept,
        "escape" | "backspace" => Key::Back,
        "delete" => Key::Remove,
        "tab" | "pageup" | "pagedown" => Key::Tab,
        "f5" => Key::Refresh,
        "f11" => Key::Fullscreen,
        _ => return None,
    })
}

// GPUI's X11 client reports auto-repeat as ordinary key-downs (`is_held` stays
// false) and drops the key-ups in between, so remember which accept key is down.
// Losing focus must not forget it: a screen switch can move focus away and back
// while Enter is still held. A missed release only costs the next press.
#[derive(Default)]
struct HeldAccept(Option<String>);

impl HeldAccept {
    fn down(&mut self, name: &str, key: Key, held: bool) -> bool {
        if held {
            return accepts_keyboard(key, true);
        }
        let accept = key == Key::Accept;
        let repeat = accept && self.0.is_some();
        // Any other key takes over the auto-repeat, so Enter cannot repeat again.
        self.0 = accept.then(|| name.to_owned());
        accepts_keyboard(key, repeat)
    }

    fn up(&mut self, name: &str) {
        if self.0.as_deref() == Some(name) {
            self.0 = None;
        }
    }
}

#[derive(Default)]
struct DisplayPrompt {
    rendered: Option<Instant>,
    mouse_down: Option<Instant>,
}

impl DisplayPrompt {
    fn begin_click(&mut self, single: bool, now: Instant) {
        self.mouse_down = single.then_some(now);
    }

    // A short guard after the first frame absorbs rapid taps during the mode
    // switch. Only this prompt requires a fresh input. Cancel is always available.
    fn accepts(&self, since: Instant, input: Option<Instant>, now: Instant) -> bool {
        let (Some(rendered), Some(input)) = (self.rendered, input) else { return false };
        rendered >= since
            && input.saturating_duration_since(rendered) >= Duration::from_millis(200)
            && input <= now
            && now.saturating_duration_since(since) < cm_linux::session::CONFIRM_TIMEOUT
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Display,
    Exclusive,
    Mode,
    Sound,
    Scan,
    Save,
}

const ROWS: [Row; 6] = [Row::Display, Row::Exclusive, Row::Mode, Row::Sound, Row::Scan, Row::Save];

impl Row {
    fn step(self, forward: bool) -> Self {
        let i = ROWS.iter().position(|r| *r == self).unwrap_or_default();
        ROWS[(i + if forward { 1 } else { ROWS.len() - 1 }) % ROWS.len()]
    }
}

// Empty means leave that part of the desktop untouched. If a saved device is
// missing, the first action clears it rather than choosing some unrelated one.
fn cycle(current: &str, entries: &[Choice], forward: bool) -> String {
    let i = if current.is_empty() {
        0
    } else if let Some(index) = entries.iter().position(|item| item.id == current) {
        index + 1
    } else {
        return String::new();
    };
    let next = (i + if forward { 1 } else { entries.len() }) % (entries.len() + 1);
    if next == 0 { String::new() } else { entries[next - 1].id.clone() }
}

impl Card {
    fn custom_path(&self) -> Option<&Path> {
        match &self.target {
            Target::Program { path, .. } if self.custom => Some(path),
            _ => None,
        }
    }
}

enum LibraryChange {
    Refresh,
    Add(PathBuf),
    Remove(PathBuf),
}

impl LibraryChange {
    fn apply(self) -> Result<(Model, Option<Target>), String> {
        // Adding a launcher only saves its entry. Launches require a separate
        // activation from Home after the portal and this write have finished.
        let added = match self {
            Self::Refresh => None,
            Self::Add(path) => Some(super::add_program(path)?),
            Self::Remove(path) => {
                super::remove_program(path)?;
                None
            }
        };
        Ok((super::load(), added))
    }
}

impl Model {
    // Home always starts with Welcome. The final tile belongs to the UI and
    // can never be passed to the session engine as a real launcher.
    fn add_index(&self) -> usize {
        self.cards.len() + 1
    }

    fn refreshed_selection(&self, old: Option<&Model>, index: usize, added: Option<&Target>) -> usize {
        if let Some(target) = added {
            // Choosing an already detected native launcher just selects that
            // existing card. It remains protected from the Remove action.
            return self
                .cards
                .iter()
                .position(|card| &card.target == target)
                .map_or_else(|| self.add_index(), |i| i + 1);
        }
        let Some(old) = old else { return 0 };
        if index == old.add_index() {
            return self.add_index();
        }
        index
            .checked_sub(1)
            .and_then(|i| old.cards.get(i))
            .and_then(|card| self.cards.iter().position(|new| new.custom == card.custom && new.target == card.target))
            .map_or(0, |i| i + 1)
    }

    fn has_screen(&self, settings: &Settings) -> bool {
        !settings.display.is_empty() && self.screens.iter().any(|d| d.id == settings.display)
    }

    fn mode_choices(&self, settings: &Settings) -> &[Choice] {
        if !settings.exclusive || !self.has_screen(settings) {
            return &[];
        }
        self.modes.get(&settings.display).map(Vec::as_slice).unwrap_or_default()
    }

    fn cycle_screen(&self, settings: &mut Settings, forward: bool) {
        settings.display = cycle(&settings.display, &self.screens, forward);
        // Never carry a TV's exclusive mode or timing over to another target.
        settings.exclusive = false;
        settings.mode.clear();
    }

    fn toggle_exclusive(&self, settings: &mut Settings) {
        settings.exclusive = self.has_screen(settings) && !settings.exclusive;
        settings.mode.clear();
    }

    fn cycle_mode(&self, settings: &mut Settings, forward: bool) {
        let modes = self.mode_choices(settings);
        if !modes.is_empty() {
            settings.mode = cycle(&settings.mode, modes, forward);
        }
    }
}

struct Panel {
    focus: FocusHandle,
    window: AnyWindowHandle,
    model: Option<Model>,
    // Hero selection zero is always Welcome. Cards start at one.
    selected: usize,
    previous: usize,
    transition: usize,
    wheel: f32,
    draft: Option<Settings>,
    row: Row,
    phase: Phase,
    display_prompt: DisplayPrompt,
    held_accept: HeldAccept,
    commands: Option<Sender<Command>>,
    playing: input::Playing,
    controller: Option<String>,
    playstation: bool,
    notice: Option<String>,
    quitting: bool,
    first_paint: bool,
}

impl Panel {
    fn new(window: AnyWindowHandle, playing: input::Playing, cx: &mut Context<Self>) -> Self {
        let mut panel = Self {
            focus: cx.focus_handle(),
            window,
            model: None,
            selected: 0,
            previous: 0,
            transition: 0,
            wheel: 0.,
            draft: None,
            row: Row::Display,
            phase: Phase::Loading,
            display_prompt: DisplayPrompt::default(),
            held_accept: HeldAccept::default(),
            commands: None,
            playing,
            controller: None,
            playstation: false,
            notice: None,
            quitting: false,
            first_paint: true,
        };
        panel.refresh(cx);
        panel
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.update_library(LibraryChange::Refresh, cx);
    }

    fn update_library(&mut self, change: LibraryChange, cx: &mut Context<Self>) {
        self.phase = if matches!(change, LibraryChange::Refresh) { Phase::Loading } else { Phase::Saving };
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async move { change.apply() }).await;
            let _ = this.update(cx, |panel, cx| {
                panel.phase = Phase::Ready;
                match result {
                    Ok((model, added)) => {
                        eprintln!("Linux: library ready");
                        panel.selected =
                            model.refreshed_selection(panel.model.as_ref(), panel.selected, added.as_ref());
                        panel.previous = panel.selected;
                        panel.notice = model.warning.clone();
                        panel.model = Some(model);
                    }
                    Err(e) => {
                        panel.notice = Some(e);
                        panel.quitting = false;
                    }
                }
                if panel.quitting {
                    cx.quit();
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn card(&self, selected: usize) -> Option<&Card> {
        self.model.as_ref()?.cards.get(selected.checked_sub(1)?)
    }

    fn adding(&self) -> bool {
        self.model.as_ref().is_some_and(|model| self.selected == model.add_index())
    }

    fn removable(&self) -> Option<&Path> {
        if self.draft.is_some() {
            return None;
        }
        self.card(self.selected)?.custom_path()
    }

    fn pick_program(&mut self, cx: &mut Context<Self>) {
        let picking = Phase::Picking(Instant::now());
        self.phase = picking;
        let selection = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t("Adicionar app").into()),
        });
        cx.spawn(async move |this, cx| {
            let result = selection.await;
            let _ = this.update(cx, |panel, cx| {
                // Ignore late portal responses after cancellation or window close.
                if panel.phase != picking || panel.quitting {
                    return;
                }
                panel.phase = Phase::Ready;
                match result {
                    Ok(Ok(Some(mut paths))) if paths.len() == 1 => {
                        panel.update_library(LibraryChange::Add(paths.remove(0)), cx);
                    }
                    Ok(Ok(None)) => {}
                    _ => {
                        panel.notice = Some(
                            t("O seletor de arquivos está indisponível. Verifique o portal do ambiente gráfico.")
                                .into(),
                        )
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn select(&mut self, selected: usize, cx: &mut Context<Self>) {
        if self.phase != Phase::Ready || self.draft.is_some() {
            return;
        }
        if selected == self.selected || self.model.as_ref().is_none_or(|m| selected > m.add_index()) {
            return;
        }
        self.previous = self.selected;
        self.selected = selected;
        self.transition += 1;
        self.notice = None;
        let transition = self.transition;
        // Remove the old image after the fade so it isn't decoded again on
        // returning from Settings or retained throughout a gaming session.
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(cm_ui::motion::BACKDROP)).await;
            let _ = this.update(cx, |panel, cx| {
                if panel.transition == transition {
                    panel.previous = panel.selected;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn edit(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.phase != Phase::Ready {
            return;
        }
        self.draft = self.model.as_ref().filter(|_| on).map(|m| m.settings.clone());
        self.row = Row::Display;
        self.notice = None;
        cx.notify();
    }

    fn change(&mut self, row: Row, forward: bool, cx: &mut Context<Self>) {
        let (Some(model), Some(settings)) = (&self.model, &mut self.draft) else { return };
        self.row = row;
        self.notice = None;
        match row {
            Row::Display => model.cycle_screen(settings, forward),
            Row::Exclusive | Row::Mode if !model.has_screen(settings) => {
                self.notice = Some(t("Escolha a tela de jogo em Sessão antes de jogar").into());
            }
            Row::Exclusive => model.toggle_exclusive(settings),
            Row::Mode => model.cycle_mode(settings, forward),
            Row::Sound => settings.sink = cycle(&settings.sink, &model.sinks, forward),
            Row::Scan => self.refresh(cx),
            Row::Save => self.save(cx),
        }
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(settings) = self.draft.clone() else { return };
        self.phase = Phase::Saving;
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async move { super::save(&settings) }).await;
            let _ = this.update(cx, |panel, cx| {
                panel.phase = Phase::Ready;
                match result {
                    Ok(()) => {
                        if let (Some(m), Some(settings)) = (&mut panel.model, panel.draft.take()) {
                            m.settings = settings;
                        }
                        panel.notice = Some(t("Tudo pronto").into());
                        if panel.quitting {
                            cx.quit();
                        }
                    }
                    Err(e) => {
                        panel.notice = Some(e);
                        panel.quitting = false;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn launch(&mut self, cx: &mut Context<Self>) {
        let (Some(m), Some(card)) = (&self.model, self.card(self.selected)) else { return };
        let mut session = match super::start(m.settings.clone(), card.target.clone()) {
            Ok(session) => session,
            Err(e) => {
                self.notice = Some(e);
                return;
            }
        };
        self.commands = Some(session.commands);
        self.phase = Phase::Starting;
        let window = self.window;
        cx.spawn(async move |this, cx| {
            while let Some(event) = session.events.next().await {
                let done = matches!(event, Event::Finished(_));
                let reveal = done || matches!(event, Event::Confirm(_));
                let running = matches!(event, Event::Running);
                let Ok(phase) = this.update(cx, |panel, cx| {
                    panel.handle_event(event, cx);
                    panel.phase
                }) else {
                    return;
                };
                if running && phase == Phase::Running {
                    let _ = cx.update_window(window, |_, window, _| window.minimize_window());
                } else if reveal && phase != Phase::Restoring {
                    let _ = cx.update_window(window, |_, window, _| window.activate_window());
                }
                if done {
                    return;
                }
            }
            // The worker disappeared without acknowledging recovery.
            let _ = this.update(cx, |panel, cx| {
                panel.handle_event(
                    Event::Finished(Err(t("Reabra o Console Mode para concluir a restauração da sessão").into())),
                    cx,
                );
            });
            let _ = cx.update_window(window, |_, window, _| window.activate_window());
        })
        .detach();
        cx.notify();
    }

    fn handle_event(&mut self, event: Event, cx: &mut Context<Self>) {
        match event {
            Event::Finished(result) => {
                self.commands = None;
                self.playing.set(false);
                self.phase = Phase::Ready;
                match result {
                    Ok(()) => {
                        self.notice = Some(t("Sessão encerrada").into());
                        if self.quitting {
                            cx.quit();
                        }
                    }
                    Err(e) => {
                        self.quitting = false;
                        self.notice = Some(e);
                    }
                }
            }
            // A close or Cancel can be queued before the worker finishes probing.
            _ if self.phase == Phase::Restoring => return,
            Event::Confirm(since) => {
                self.display_prompt = DisplayPrompt::default();
                self.phase = Phase::Confirm(since);
                cx.spawn(async move |this, cx| {
                    for _ in 0..CONFIRM_SECONDS {
                        cx.background_executor().timer(Duration::from_secs(1)).await;
                        if !this
                            .update(cx, |panel, cx| {
                                if panel.phase != Phase::Confirm(since) {
                                    return false;
                                }
                                cx.notify();
                                true
                            })
                            .unwrap_or(false)
                        {
                            return;
                        }
                    }
                })
                .detach();
            }
            Event::Running => {
                self.playing.set(true);
                self.phase = Phase::Running;
            }
            Event::Restoring => self.phase = Phase::Restoring,
        }
        cx.notify();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        if self.phase == Phase::Restoring {
            return;
        }
        if let Some(tx) = &self.commands {
            self.phase = Phase::Restoring;
            let _ = tx.send(Command::Stop);
            cx.notify();
        }
    }

    fn request_quit(&mut self, cx: &mut Context<Self>) {
        self.quitting = true;
        match self.phase {
            Phase::Ready | Phase::Picking(_) | Phase::ConfirmRemoval => cx.quit(),
            _ => self.stop(cx),
        }
    }

    fn keyboard(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.control && event.keystroke.key == "q" {
            return self.request_quit(cx);
        }
        let name = event.keystroke.key.as_str();
        let Some(key) = keyboard_key(name) else { return };
        // Holding Enter while the display switches must never confirm it.
        if !self.held_accept.down(name, key, event.is_held) {
            return;
        }
        if key == Key::Accept {
            return self.accept(Some(Instant::now()), window, cx);
        }
        self.press(key, window, cx);
    }

    fn key_up(&mut self, event: &KeyUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.held_accept.up(&event.keystroke.key);
    }

    fn accept(&mut self, input: Option<Instant>, window: &mut Window, cx: &mut Context<Self>) {
        let Phase::Confirm(since) = self.phase else {
            return self.press(Key::Accept, window, cx);
        };
        if !window.is_window_active() || !self.display_prompt.accepts(since, input, Instant::now()) {
            return;
        }
        self.phase = Phase::Starting;
        if let Some(tx) = &self.commands {
            let _ = tx.send(Command::Confirm);
        }
        cx.notify();
    }

    fn press(&mut self, key: Key, window: &mut Window, cx: &mut Context<Self>) {
        if key == Key::Fullscreen {
            return window.toggle_fullscreen();
        }
        match self.phase {
            Phase::Loading | Phase::Saving | Phase::Restoring => return,
            Phase::Picking(_) | Phase::ConfirmRemoval => {
                if key == Key::Back {
                    self.phase = Phase::Ready;
                } else if self.phase == Phase::ConfirmRemoval
                    && key == Key::Accept
                    && let Some(path) = self.removable().map(Path::to_owned)
                {
                    self.update_library(LibraryChange::Remove(path), cx);
                }
                cx.notify();
                return;
            }
            Phase::Starting | Phase::Running | Phase::Confirm(_) => {
                if matches!(key, Key::Back | Key::ExitSession) {
                    self.stop(cx);
                }
                // Only accept() has evidence that the input followed the prompt.
                // A late callback from an old Home button must do nothing here.
                return;
            }
            Phase::Ready => {}
        }
        self.notice = None;
        match key {
            Key::Tab => self.edit(self.draft.is_none(), cx),
            Key::Refresh => self.refresh(cx),
            Key::Remove if self.removable().is_some() => self.phase = Phase::ConfirmRemoval,
            Key::Back if self.draft.is_some() => self.edit(false, cx),
            Key::Back if self.selected > 0 => self.select(0, cx),
            Key::Back if window.is_fullscreen() => window.toggle_fullscreen(),
            Key::Up | Key::Down if self.draft.is_some() => self.row = self.row.step(key == Key::Down),
            // Save and Scan have nothing to cycle; select() ignores them while editing.
            Key::Left | Key::Right if self.draft.is_some() && !matches!(self.row, Row::Save | Row::Scan) => {
                self.change(self.row, key == Key::Right, cx)
            }
            Key::Accept if self.draft.is_some() => self.change(self.row, true, cx),
            Key::Left => self.select(self.selected.saturating_sub(1), cx),
            Key::Right => self.select(self.selected + 1, cx),
            Key::Accept if self.selected == 0 => self.edit(true, cx),
            Key::Accept if self.adding() => self.pick_program(cx),
            Key::Accept => self.launch(cx),
            _ => {}
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screens() -> Model {
        let choice = |id: &str| Choice { id: id.into(), label: id.into() };
        Model {
            cards: Vec::new(),
            screens: vec![choice("DP-1"), choice("HDMI-A-1")],
            modes: std::collections::HashMap::from([
                ("DP-1".into(), vec![choice("2560x1440@165"), choice("1920x1080@59.94")]),
                ("HDMI-A-1".into(), vec![choice("3840x2160@120")]),
            ]),
            settings: Settings::default(),
            sinks: Vec::new(),
            warning: None,
            backend: "KScreen".into(),
        }
    }

    fn test_card(target: Target, custom: bool) -> Card {
        Card { target, custom, name: "Same name".into(), cover: None, hero: None }
    }

    #[test]
    fn only_the_users_programs_offer_removal() {
        let path = Path::new("/games/My app");
        let program = || Target::Program { path: path.to_owned(), args: Vec::new() };
        assert_eq!(test_card(program(), true).custom_path(), Some(path));
        for protected in
            [test_card(program(), false), test_card(Target::Steam, false), test_card(Target::Game(42), true)]
        {
            assert!(protected.custom_path().is_none());
        }
        assert!(accepts_pad(Key::Remove, true, Phase::Ready));
        assert!(!accepts_pad(Key::Remove, false, Phase::Ready));
        assert!(!accepts_pad(Key::Remove, true, Phase::ConfirmRemoval));
        assert!(!accepts_pad(Key::Remove, true, Phase::Running));
    }

    #[test]
    fn welcome_steam_and_add_keep_their_places_as_the_library_changes() {
        let mut before = screens();
        before.cards = vec![test_card(Target::Steam, false), test_card(Target::Game(42), false)];
        let mut after = screens();
        let path = Path::new("/games/My app");
        let program = Target::Program { path: path.to_owned(), args: Vec::new() };
        after.cards =
            vec![test_card(Target::Steam, false), test_card(program, true), test_card(Target::Game(42), false)];
        assert_eq!(before.add_index(), 3);
        assert_eq!(after.add_index(), 4);
        for (old, expected) in [(0, 0), (1, 1), (2, 3), (3, 4)] {
            assert_eq!(after.refreshed_selection(Some(&before), old, None), expected);
        }
        assert_eq!(after.refreshed_selection(Some(&before), 3, Some(&after.cards[1].target)), 2);
        assert_eq!(after.refreshed_selection(Some(&before), 3, Some(&Target::Steam)), 1);
        // Removing the selected app returns to Welcome instead of silently
        // choosing a different launcher now occupying its index.
        assert_eq!(before.refreshed_selection(Some(&after), 2, None), 0);
    }

    #[test]
    fn choosing_a_display_or_enabling_exclusive_does_not_pick_a_mode() {
        let model = screens();
        let mut draft = Settings::default();
        model.toggle_exclusive(&mut draft);
        assert!(!draft.exclusive);
        model.cycle_screen(&mut draft, true);
        model.cycle_mode(&mut draft, true);
        assert_eq!(draft.display, "DP-1");
        assert!(draft.mode.is_empty() && model.mode_choices(&draft).is_empty());
        model.toggle_exclusive(&mut draft);
        assert!(draft.exclusive && draft.mode.is_empty());
        model.cycle_mode(&mut draft, false);
        assert_eq!(draft.mode, "1920x1080@59.94");
        model.cycle_mode(&mut draft, true);
        assert!(draft.mode.is_empty());
        assert_eq!(Row::Exclusive.step(true), Row::Mode);
        assert_eq!(Row::Mode.step(true), Row::Sound);
    }

    #[test]
    fn a_timing_cannot_follow_a_screen_change_or_exclusive_toggle() {
        let model = screens();
        let mut draft = Settings { sink: "HDMI".into(), ..Settings::default() };
        model.cycle_screen(&mut draft, true);
        model.toggle_exclusive(&mut draft);
        model.cycle_mode(&mut draft, true);
        assert_eq!(draft.mode, "2560x1440@165");
        model.cycle_screen(&mut draft, true);
        assert_eq!(draft.display, "HDMI-A-1");
        assert!(!draft.exclusive && draft.mode.is_empty());
        model.toggle_exclusive(&mut draft);
        model.cycle_mode(&mut draft, true);
        assert_eq!(draft.mode, "3840x2160@120");
        model.toggle_exclusive(&mut draft);
        assert!(!draft.exclusive && draft.mode.is_empty());
        assert_eq!(draft.sink, "HDMI");
    }

    #[test]
    fn disconnected_devices_or_obsolete_timings_never_select_a_substitute() {
        let mut model = screens();
        let mut draft =
            Settings { display: "DP-1".into(), exclusive: true, mode: "1920x1080@50".into(), ..Settings::default() };
        model.cycle_mode(&mut draft, true);
        assert!(draft.mode.is_empty());
        model.screens.clear(); // Simulate a stale modes cache after hot-unplug.
        model.cycle_mode(&mut draft, false);
        assert!(draft.mode.is_empty() && model.mode_choices(&draft).is_empty());
    }

    #[test]
    fn device_choices_include_an_explicit_no_change_and_handle_disconnects() {
        let devices = ["DP-1", "HDMI-A-1"].map(|id| Choice { id: id.into(), label: id.into() });
        assert_eq!(cycle("", &devices, true), "DP-1");
        assert_eq!(cycle("", &devices, false), "HDMI-A-1");
        assert_eq!(cycle("HDMI-A-1", &devices, true), "");
        assert_eq!(cycle("another TV", &devices, true), "");
        assert_eq!(cycle("HDMI-A-1", &[], false), "");
        assert_eq!(cycle("", &[], true), "");
        assert_eq!(Row::Display.step(false), Row::Save);
        assert_eq!(Row::Save.step(true), Row::Display);
    }

    #[test]
    fn display_confirmation_rejects_queued_and_held_input_until_a_fresh_press() {
        let since = Instant::now();
        let painted = since + Duration::from_millis(700);
        let later = painted + Duration::from_secs(1);
        let mut prompt = DisplayPrompt::default();
        assert!(!prompt.accepts(since, Some(later), later));
        prompt.rendered = Some(painted);
        // No release on the pad, an A from before painting, or a second rapid tap.
        assert!(!prompt.accepts(since, None, later));
        assert!(!prompt.accepts(since, Some(since), later));
        assert!(!prompt.accepts(since, Some(painted + Duration::from_millis(100)), later));
        assert!(prompt.accepts(since, Some(later), later));
        assert!(!prompt.accepts(since, Some(later), since + cm_linux::session::CONFIRM_TIMEOUT));
        assert!(!prompt.accepts(later, Some(later), later));
        assert!(!accepts_keyboard(Key::Accept, true));
        assert!(accepts_keyboard(Key::Accept, false));
        assert!(accepts_keyboard(Key::Right, true));
    }

    #[test]
    fn x11_repeats_cannot_confirm_a_screen_until_enter_is_released() {
        let since = Instant::now();
        let painted = since + Duration::from_millis(700);
        let later = painted + Duration::from_secs(1);
        let prompt = DisplayPrompt { rendered: Some(painted), mouse_down: None };
        let confirms = |fresh: bool| prompt.accepts(since, fresh.then_some(later), later);
        let mut keys = HeldAccept::default();
        // Enter starts Play and stays down while the screen switches.
        assert!(keys.down("enter", Key::Accept, false));
        for _ in 0..3 {
            assert!(!confirms(keys.down("enter", Key::Accept, false)));
        }
        // Neither another key's release nor a real held flag arms it again.
        keys.up("left");
        assert!(!confirms(keys.down("enter", Key::Accept, false)));
        assert!(!confirms(keys.down("enter", Key::Accept, true)));
        keys.up("enter");
        assert!(confirms(keys.down("enter", Key::Accept, false)));
        // With Space taking over the repeat, releasing Enter changes nothing.
        assert!(!confirms(keys.down("space", Key::Accept, false)));
        keys.up("enter");
        assert!(!confirms(keys.down("space", Key::Accept, false)));
        keys.up("space");
        assert!(confirms(keys.down("space", Key::Accept, false)));
        // A release lost to another window is forgotten on any other key.
        assert!(keys.down("right", Key::Right, false));
        assert!(keys.down("right", Key::Right, true));
        assert!(confirms(keys.down("enter", Key::Accept, false)));
    }

    #[test]
    fn display_confirmation_needs_a_new_single_click_on_the_prompt() {
        let since = Instant::now();
        let later = since + Duration::from_secs(1);
        let mut prompt = DisplayPrompt { rendered: Some(since), mouse_down: None };
        prompt.begin_click(true, since);
        assert!(!prompt.accepts(since, prompt.mouse_down, later));
        prompt.begin_click(true, later);
        assert!(prompt.accepts(since, prompt.mouse_down, later));
        prompt.begin_click(false, later);
        assert!(!prompt.accepts(since, prompt.mouse_down, later));
    }

    #[test]
    fn background_game_play_cannot_confirm_a_screen_or_launch_again() {
        assert!(!accepts_pad(Key::Accept, false, Phase::Ready));
        assert!(!accepts_pad(Key::Accept, false, Phase::Confirm(Instant::now())));
        assert!(accepts_pad(Key::Accept, true, Phase::Confirm(Instant::now())));
        assert!(!accepts_pad(Key::Back, true, Phase::Running));
        assert!(!accepts_pad(Key::ExitSession, false, Phase::Starting));
        assert!(accepts_pad(Key::ExitSession, false, Phase::Running));
    }
}
