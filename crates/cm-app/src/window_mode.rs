//! The main window's presentation. Session overlays and Windows Gaming Home
//! temporarily own the window, but never change the user's preference.
use cm_core::config::WindowMode::{self, Fullscreen, Maximized, Windowed};
use cm_platform::{shell_win, windows_os::{self, ScreenRect}};
use gpui::{AppContext, Context, Window};

use crate::{home::{Console, View}, settings::{Value, WINDOW_MODE}};

pub(crate) const MODES: [(WindowMode, &str); 3] =
    [(Windowed, "Janela"), (Maximized, "Maximizado"), (Fullscreen, "Tela cheia sem bordas")];

pub(crate) fn choice() -> Value { Value::Choice(MODES.map(|(_, label)| label).to_vec(), 0) }

pub(crate) fn index(mode: WindowMode) -> usize {
    MODES.iter().position(|&(m, _)| m == mode).unwrap()
}

fn actual(w: &Window) -> WindowMode {
    if w.is_fullscreen() { Fullscreen } else if w.is_maximized() { Maximized } else { Windowed }
}

/// GPUI changes fullscreen asynchronously and restores the previous window
/// style first. A second step may be needed to reach the requested mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step { Enter, Leave, Maximize, Restore }

impl Step {
    fn between(from: WindowMode, to: WindowMode) -> Option<Self> {
        if from == to { return None; }
        Some(match (from, to) {
            (Fullscreen, _) => Self::Leave,
            (_, Fullscreen) => Self::Enter,
            (_, Maximized) => Self::Maximize,
            (_, Windowed) => Self::Restore,
        })
    }

    fn complete(self, mode: WindowMode) -> bool {
        match self {
            Self::Enter => mode == Fullscreen,
            Self::Leave => mode != Fullscreen,
            Self::Maximize => mode == Maximized,
            Self::Restore => mode == Windowed,
        }
    }
}

pub(crate) struct Presentation {
    mode: WindowMode,
    pending: Option<Step>,
    desktop_screen: Option<ScreenRect>,
    pending_screen: Option<ScreenRect>,
}

impl Presentation {
    pub(crate) fn new(mode: WindowMode) -> Self {
        // GPUI applies the initial WindowBounds when the window first appears.
        Self { mode, pending: Step::between(Windowed, mode), desktop_screen: None, pending_screen: None }
    }

    /// Save this before the session can disable displays or change resolution.
    pub(crate) fn home_screen(&self) -> Option<ScreenRect> {
        self.desktop_screen.filter(|_| self.mode == Fullscreen)
    }

    fn advance(&mut self, current: WindowMode) -> Option<Step> {
        if self.pending.is_some_and(|step| !step.complete(current)) { return None; }
        self.pending = Step::between(current, self.mode);
        self.pending
    }
}

impl Console {
    /// GPUI enters fullscreen asynchronously. On the way back, Windows may
    /// still have the app minimized or hidden until it is shown from the tray.
    pub(crate) fn target_screen(&mut self, w: &Window, screen: Option<ScreenRect>) {
        self.presentation.pending_screen = screen;
        self.place_fullscreen(w);
    }

    pub(crate) fn place_fullscreen(&mut self, w: &Window) {
        if !w.is_fullscreen() || !shell_win::window_on_desktop(w) { return; }
        if self.owns_window() { crate::stage::reset_session_fullscreen(w); }
        if let Some(target) = self.presentation.pending_screen.take() { cm_platform::move_window_to(w, target); }
        if self.owns_window() && self.presentation.mode == Fullscreen {
            self.presentation.desktop_screen = windows_os::window_rect(w);
        }
    }

    pub(crate) fn sync_window_picker(&mut self) {
        let mut rows = self.system.iter_mut().flat_map(|c| &mut c.sections).flat_map(|s| &mut s.rows);
        if let Some(row) = rows.find(|r| r.title == WINDOW_MODE)
            && let Value::Choice(_, selected) = &mut row.value {
            *selected = index(self.presentation.mode);
        }
    }

    fn owns_window(&self) -> bool {
        self.running.is_none() && !matches!(self.view, View::Guide { .. } | View::Launch { .. } | View::Confirm)
            && !crate::stage::is_gaming_home()
    }

    fn remember_mode(&mut self, mode: WindowMode, cx: &mut Context<Self>) {
        self.presentation.mode = mode;
        self.sync_window_picker();
        if self.config.window_mode != mode {
            self.config.set_window_mode(mode);
            self.save_config();
        }
        cx.notify();
    }

    pub(crate) fn toggle_window_mode(&mut self, cx: &mut Context<Self>) {
        let mode = if self.presentation.mode == Fullscreen { self.config.windowed_mode() } else { Fullscreen };
        self.choose_window_mode(mode, cx);
    }

    pub(crate) fn choose_window_mode(&mut self, mode: WindowMode, cx: &mut Context<Self>) {
        if !self.owns_window() { return self.sync_window_picker(); }
        let Some(window) = self.window else { return };
        self.remember_mode(mode, cx);
        // Settings can also be activated by a controller, outside a window callback.
        cx.spawn(async move |this, cx| {
            let _ = cx.update_window(window, |_, w, cx| {
                let _ = this.update(cx, |c, _| c.apply_window_mode(w));
            });
        }).detach();
    }

    fn apply_window_mode(&mut self, w: &Window) {
        if !self.owns_window() || !shell_win::window_on_desktop(w) { return; }
        match self.presentation.advance(actual(w)) {
            Some(Step::Enter | Step::Leave) => w.toggle_fullscreen(),
            Some(Step::Maximize) => w.zoom_window(),
            Some(Step::Restore) => shell_win::unmaximize(w),
            None => {}
        }
    }

    pub(crate) fn window_resized(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.place_fullscreen(w);
        if !self.owns_window() || !shell_win::window_on_desktop(w) { return; }
        if self.presentation.pending.is_some() { return self.apply_window_mode(w); }
        // Capture the native maximize/restore buttons, never a temporary fullscreen.
        let mode = actual(w);
        if mode != self.presentation.mode && mode != Fullscreen && self.presentation.mode != Fullscreen {
            self.remember_mode(mode, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_window_modes_round_trip_through_appearance() {
        for (mode, label) in MODES {
            let mut config = cm_core::config::Config::default();
            config.set_window_mode(mode);
            let mut system = crate::settings::system();
            let appearance = system.iter_mut().find(|c| c.title == "Aparência").unwrap();
            crate::bind::load(&mut appearance.sections, &config);
            let row = appearance.sections.iter().flat_map(|s| &s.rows).find(|r| r.title == WINDOW_MODE).unwrap();
            assert_eq!(row.value.text(), Some(label));
        }
    }

    #[test]
    fn leaving_fullscreen_can_restore_either_state_before_applying_the_picker() {
        for (restore, target, next) in [(Maximized, Windowed, Step::Restore), (Windowed, Maximized, Step::Maximize)] {
            let mut p = Presentation::new(Fullscreen);
            assert_eq!(p.advance(Fullscreen), None);
            p.mode = target;
            assert_eq!(p.advance(Fullscreen), Some(Step::Leave));
            assert_eq!(p.advance(Fullscreen), None);
            assert_eq!(p.advance(restore), Some(next));
            assert_eq!(p.advance(target), None);
            assert!(p.pending.is_none());
        }
    }

    #[test]
    fn a_second_toggle_in_flight_is_applied_once_after_resizing() {
        let mut p = Presentation::new(Windowed);
        p.mode = Fullscreen;
        assert_eq!(p.advance(Windowed), Some(Step::Enter));
        p.mode = Windowed;
        assert_eq!(p.advance(Windowed), None);
        assert_eq!(p.advance(Fullscreen), Some(Step::Leave));
        assert_eq!(p.advance(Windowed), None);
        assert!(p.pending.is_none());
    }

    #[test]
    fn only_a_borderless_home_requests_a_screen_after_a_session() {
        let portrait = (1920, -440, 3000, 1480);
        let mut p = Presentation::new(Fullscreen);
        p.desktop_screen = Some(portrait);
        p.pending_screen = Some((0, 0, 1920, 1080));
        assert_eq!(p.home_screen(), Some(portrait));
        for mode in [Windowed, Maximized] {
            p.mode = mode;
            assert_eq!(p.home_screen(), None);
        }
    }
}
