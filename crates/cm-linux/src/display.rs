//! Plasma 6 (KScreen on Wayland) and native X11. Persist only the original layout,
//! never a shell command. Mode IDs are local to the compositor and may change between
//! boots, so recovery looks up the saved dimensions and exact refresh rate again.

use std::{env, thread, time::Duration};

use serde::{Deserialize, Serialize};

mod kscreen;
mod xrandr;

type Run<'a> = dyn FnMut(&str, &[String]) -> Result<String, String> + 'a;

#[derive(Clone, Debug)]
pub struct Output {
    pub id: String,
    pub label: String,
    pub active: bool,
    pub primary: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum Backend {
    KScreen,
    Xrandr,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Layout {
    backend: Backend,
    heads: Vec<Head>,
    // X11 may have a larger virtual screen than the occupied rectangles.
    framebuffer: Option<(u32, u32)>,
    // Unplugged X11 outputs still holding a CRTC or the primary flag. Live only.
    #[serde(skip)]
    stale: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Head {
    name: String,
    active: bool,
    priority: u32,
    x: i32,
    y: i32,
    rotation: Rotation,
    scale: f64,
    // Active mode, or a candidate for activation on an inactive connector.
    mode: Option<Mode>,
    // Only the live probe may supply capabilities or command arguments.
    #[serde(skip)]
    modes: Vec<Mode>,
    #[serde(skip)]
    can_toggle: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum Rotation {
    Normal,
    Left,
    Inverted,
    Right,
}

impl Rotation {
    fn arg(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Left => "left",
            Self::Inverted => "inverted",
            Self::Right => "right",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Mode {
    id: String,
    width: u32,
    height: u32,
    millihz: u32,
}

impl Mode {
    fn new(id: String, width: u32, height: u32, hz: f64) -> Result<Self, String> {
        // Xvfb and some virtual monitors report a zero refresh rate.
        if !(1..=65535).contains(&width)
            || !(1..=65535).contains(&height)
            || !(0.0..=10000.0).contains(&hz)
            || !valid_name(&id)
        {
            return Err("Invalid display mode".into());
        }
        Ok(Self { id, width, height, millihz: (hz * 1000.).round() as u32 })
    }

    fn hz(&self) -> String {
        let whole = self.millihz / 1000;
        let fraction = self.millihz % 1000;
        if fraction == 0 {
            return whole.to_string();
        }
        format!("{whole}.{fraction:03}").trim_end_matches('0').to_owned()
    }

    fn key(&self) -> String {
        format!("{}x{}@{}", self.width, self.height, self.hz())
    }

    fn same_as(&self, other: &Self) -> bool {
        (self.width, self.height, self.millihz) == (other.width, other.height, other.millihz)
    }
}

// In particular, neither flags nor dots separating kscreen-doctor operations are allowed.
fn valid_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && !value.starts_with('-')
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_:".contains(&b))
}

impl Head {
    fn matches(&self, live: &Self) -> bool {
        self.active == live.active
            && (!self.active
                || (self.priority == live.priority && self.x == live.x && self.y == live.y
                && self.rotation == live.rotation && (self.scale - live.scale).abs() < 0.0001
                // Preserve the native ID when two modes advertise the same
                // dimensions and refresh. Only a unique replacement is safe.
                && self.resolve(live).is_ok_and(|wanted| {
                    live.mode.as_ref().is_some_and(|current| current.id == wanted.id)
                })))
    }

    // The selector is data only. Only the identifier from the live monitor
    // can become an argument to xrandr or kscreen-doctor.
    fn selected_mode(&self, key: &str) -> Result<&Mode, String> {
        let mut matches = self.modes.iter().filter(|m| m.millihz != 0 && m.key() == key);
        match (matches.next(), matches.next()) {
            (Some(mode), None) => Ok(mode),
            _ => Err(format!("Game mode is missing or ambiguous on {}", self.name)),
        }
    }

    fn resolve<'a>(&self, live: &'a Self) -> Result<&'a Mode, String> {
        let wanted = self.mode.as_ref().ok_or_else(|| format!("No mode for {}", self.name))?;
        let mut candidates = live.modes.iter().filter(|m| m.same_as(wanted));
        if let Some(mode) = candidates.clone().find(|m| m.id == wanted.id) {
            return Ok(mode);
        }
        if let (Some(mode), None) = (candidates.next(), candidates.next()) {
            return Ok(mode);
        }
        Err(format!("Saved mode is missing or ambiguous on {}", self.name))
    }

    fn size(&self) -> (i32, i32) {
        let Some(mode) = &self.mode else { return (0, 0) };
        let (w, h) = match self.rotation {
            Rotation::Left | Rotation::Right => (mode.height, mode.width),
            _ => (mode.width, mode.height),
        };
        ((w as f64 / self.scale).ceil() as i32, (h as f64 / self.scale).ceil() as i32)
    }
}

impl Backend {
    fn detect(session: &str, desktop: &str, wayland: bool, x11: bool) -> Result<Self, String> {
        // DISPLAY is normally set on Wayland too. Never address Xwayland as real outputs.
        if session.eq_ignore_ascii_case("wayland") || wayland {
            if wayland && desktop.split(':').any(|d| d.eq_ignore_ascii_case("kde") || d.eq_ignore_ascii_case("plasma"))
            {
                return Ok(Self::KScreen);
            }
        } else if x11 && (session.is_empty() || session.eq_ignore_ascii_case("x11")) {
            return Ok(Self::Xrandr);
        }
        Err("Display switching requires Plasma Wayland or a native X11 session".into())
    }

    fn current() -> Result<Self, String> {
        let set = |key| env::var_os(key).is_some_and(|s| !s.is_empty());
        Self::detect(
            &env::var("XDG_SESSION_TYPE").unwrap_or_default(),
            &env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
            set("WAYLAND_DISPLAY") || set("WAYLAND_SOCKET"),
            set("DISPLAY"),
        )
    }

    fn parse(self, run: &mut Run<'_>) -> Result<Layout, String> {
        match self {
            Self::KScreen => kscreen::parse(&run("kscreen-doctor", &["-j".into()])?),
            Self::Xrandr => xrandr::parse(&run("xrandr", &["--query".into(), "--verbose".into()])?),
        }
    }

    /// A desktop which is safe to save and to switch away from.
    fn read(self, run: &mut Run<'_>) -> Result<Layout, String> {
        let layout = self.parse(run)?;
        if !layout.stale.is_empty() {
            return Err("Unsupported RandR connection".into());
        }
        layout.validate()?;
        Ok(layout)
    }

    /// Restoration starts from whatever is there now, even an unplugged TV with
    /// every monitor still switched off.
    fn read_live(self, run: &mut Run<'_>) -> Result<Layout, String> {
        let layout = self.parse(run)?;
        layout.validate_outputs()?;
        Ok(layout)
    }
}

pub fn snapshot() -> Result<Layout, String> {
    Backend::current()?.read(&mut super::command::run)
}

impl Layout {
    pub fn outputs(&self) -> Vec<Output> {
        self.heads
            .iter()
            .map(|h| {
                let mut label = h.name.clone();
                if let Some(m) = &h.mode {
                    label.push_str(&format!(" · {}×{}", m.width, m.height));
                    if m.millihz != 0 {
                        label.push_str(&format!(" · {} Hz", m.hz()));
                    }
                }
                Output { id: h.name.clone(), label, active: h.active, primary: h.active && h.priority == 1 }
            })
            .collect()
    }

    /// A saved preference is independent of compositor-local mode IDs. Don't
    /// offer an unknown rate or a timing that refers to multiple native modes.
    pub fn available_modes(&self, target: &str) -> Vec<(String, String)> {
        let Some(head) = self.head(target) else {
            return Vec::new();
        };
        let mut modes: Vec<_> = head.modes.iter().filter(|m| m.millihz != 0).collect();
        modes.sort_unstable_by_key(|m| std::cmp::Reverse((m.width, m.height, m.millihz)));
        modes
            .chunk_by(|a, b| a.same_as(b))
            .filter_map(|group| {
                let [m] = group else {
                    return None;
                };
                Some((m.key(), format!("{} × {} · {} Hz", m.width, m.height, m.hz())))
            })
            .collect()
    }

    pub fn backend(&self) -> &'static str {
        match self.backend {
            Backend::KScreen => "kscreen-doctor",
            Backend::Xrandr => "xrandr",
        }
    }

    pub fn apply(&self, target: &str, exclusive: bool) -> Result<(), String> {
        self.apply_with_preflight(target, exclusive, || Ok(()))
    }

    /// Persist recovery state only after validating the live desktop and preparing
    /// the first command. The callback runs once even for a two-stage handover,
    /// and never for a no-op. Its failure prevents any display mutation.
    pub fn apply_with_preflight(
        &self,
        target: &str,
        exclusive: bool,
        before_change: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        self.apply_game(target, exclusive, "", before_change)
    }

    pub fn apply_game(
        &self,
        target: &str,
        exclusive: bool,
        mode: &str,
        before_change: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        if Backend::current()? != self.backend {
            return Err("Display backend changed".into());
        }
        self.apply_with(target, exclusive, mode, before_change, &mut super::command::run)
    }

    fn apply_with(
        &self,
        target: &str,
        exclusive: bool,
        mode: &str,
        before_change: impl FnOnce() -> Result<(), String>,
        run: &mut Run<'_>,
    ) -> Result<(), String> {
        self.validate()?;
        let desired = self.for_game(target, exclusive, mode)?;
        let live = self.backend.read(run)?;
        if !self.matches(&live) {
            return Err("Display layout changed before launch".into());
        }
        live.check_selection(target, mode)?;
        live.transition_after(&desired, false, before_change, run)
    }

    /// Rebuild the intended layout from the original snapshot. A game may not
    /// launch if a user or the compositor changed it during confirmation.
    pub fn verify_game(&self, target: &str, exclusive: bool, mode: &str) -> Result<(), String> {
        if Backend::current()? != self.backend {
            return Err("Display backend changed".into());
        }
        self.verify_with(target, exclusive, mode, &mut super::command::run)
    }

    fn verify_with(&self, target: &str, exclusive: bool, mode: &str, run: &mut Run<'_>) -> Result<(), String> {
        self.validate()?;
        let expected = self.for_game(target, exclusive, mode)?;
        let actual = self.backend.read(run)?;
        actual.check_selection(target, mode)?;
        if !expected.matches(&actual) {
            return Err("Game display layout changed during confirmation".into());
        }
        Ok(())
    }

    fn check_selection(&self, target: &str, mode: &str) -> Result<(), String> {
        let output = self.head(target).ok_or("Game display is not connected")?;
        if !mode.is_empty() {
            output.selected_mode(mode)?;
        }
        Ok(())
    }

    /// Re-read the current compositor before using a possibly old journal. A failure
    /// leaves the original snapshot available to retry after reconnecting the displays.
    pub fn restore(&self) -> Result<(), String> {
        if Backend::current()? != self.backend {
            return Err("Display backend changed".into());
        }
        self.restore_with(&mut super::command::run)
    }

    fn restore_with(&self, run: &mut Run<'_>) -> Result<(), String> {
        self.validate()?;
        let live = self.backend.read_live(run)?;
        let (target, missing) = self.restore_target(&live);
        // With none of the saved monitors back, keep whatever is showing a picture.
        let restored =
            if target.active().next().is_some() { live.known_to(&target).transition(&target, run) } else { Ok(()) };
        if missing.is_empty() {
            return restored;
        }
        let waiting = format!("Reconnect {}", missing.join(", "));
        Err(match restored {
            Ok(()) => waiting,
            Err(e) => format!("{waiting}: {e}"),
        })
    }

    /// What can be restored now. Every saved output which is ready comes back and
    /// anything else is left alone. Also names the saved outputs still waiting.
    fn restore_target(&self, live: &Self) -> (Self, Vec<String>) {
        let mut missing = Vec::new();
        let mut target = self.clone();
        target.heads.retain(|saved| {
            // A connected TV in standby may not offer its saved mode yet.
            let ready = live
                .head(&saved.name)
                .is_some_and(|now| !saved.active || (now.active || now.can_toggle) && saved.resolve(now).is_ok());
            if saved.active && !ready {
                missing.push(saved.name.clone());
            }
            ready
        });
        let untouched: Vec<_> = live.active().filter(|h| target.head(&h.name).is_none()).collect();
        // xrandr refuses a screen too small for an output which stays enabled.
        if let Some((width, height)) = &mut target.framebuffer {
            for h in &untouched {
                let (w, rows) = h.size();
                *width = (*width).max((h.x + w) as u32);
                *height = (*height).max((h.y + rows) as u32);
            }
        }
        // Close the gap left by an absent monitor, unless another one may occupy it.
        if !missing.is_empty() && untouched.is_empty() {
            let x = target.active().map(|h| h.x).min().unwrap_or(0);
            let y = target.active().map(|h| h.y).min().unwrap_or(0);
            for h in target.heads.iter_mut().filter(|h| h.active) {
                h.x -= x;
                h.y -= y;
            }
        }
        target.compact_priorities();
        (target, missing)
    }

    /// Hide the outputs which restoration leaves alone, such as a new monitor.
    fn known_to(mut self, target: &Self) -> Self {
        self.heads.retain(|h| target.head(&h.name).is_some());
        self.compact_priorities();
        self
    }

    // Plasma ranks must stay contiguous after leaving outputs out.
    fn compact_priorities(&mut self) {
        if self.backend != Backend::KScreen {
            return;
        }
        let mut ranked: Vec<_> = self.heads.iter_mut().filter(|h| h.active).collect();
        ranked.sort_by_key(|h| h.priority);
        for (h, priority) in ranked.into_iter().zip(1..) {
            h.priority = priority;
        }
    }

    fn head(&self, name: &str) -> Option<&Head> {
        self.heads.iter().find(|h| h.name == name)
    }

    fn active(&self) -> impl Iterator<Item = &Head> {
        self.heads.iter().filter(|h| h.active)
    }

    // Metadata which may become a command argument, active or not.
    fn validate_outputs(&self) -> Result<(), String> {
        if self.heads.len() + self.stale.len() > 100 || !self.stale.iter().all(|name| valid_name(name)) {
            return Err("Invalid or unsupported output metadata".into());
        }
        for (i, h) in self.heads.iter().enumerate() {
            if !valid_name(&h.name)
                || h.name == "activeOutput"
                || h.name.starts_with("XWAYLAND")
                || h.name.starts_with("0x")
                || h.name.bytes().all(|b| b.is_ascii_digit())
                || h.priority > 100
                || h.mode.as_ref().is_some_and(|m| !(1..=65535).contains(&m.width) || !(1..=65535).contains(&m.height))
                || self.heads[..i].iter().any(|other| other.name == h.name)
                || !(0.25..=8.0).contains(&h.scale)
                || !(0..=65535).contains(&h.x)
                || !(0..=65535).contains(&h.y)
            {
                return Err("Invalid or unsupported output metadata".into());
            }
            let mut ids = std::collections::HashSet::new();
            if h.modes.iter().any(|m| !ids.insert(&m.id)) {
                return Err("Duplicate display mode identifier".into());
            }
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), String> {
        if self.active().next().is_none() {
            return Err("No safe active display layout".into());
        }
        self.validate_outputs()?;
        let mut priorities = Vec::new();
        for (i, h) in self.heads.iter().enumerate().filter(|(_, h)| h.active) {
            if let Some((width, height)) = self.framebuffer {
                let (w, rows) = h.size();
                if h.scale != 1. || h.x + w > width as i32 || h.y + rows > height as i32 {
                    return Err("Invalid RandR geometry".into());
                }
            }
            if h.mode.is_none() || self.heads[..i].iter().any(|o| o.active && (o.x, o.y) == (h.x, h.y)) {
                return Err("Mirrored outputs or unknown active mode".into());
            }
            priorities.push(h.priority);
        }
        priorities.sort_unstable();
        match (self.backend, self.framebuffer) {
            (Backend::KScreen, None) if priorities.iter().copied().eq(1..=priorities.len() as u32) => Ok(()),
            (Backend::Xrandr, Some((1..=65535, 1..=65535))) if priorities.iter().sum::<u32>() <= 1 => Ok(()),
            _ => Err("Invalid display priorities or framebuffer".into()),
        }
    }

    fn matches(&self, live: &Self) -> bool {
        self.backend == live.backend
            && self.framebuffer == live.framebuffer
            && live.stale.is_empty()
            && self.active().count() == live.active().count()
            && self.active().all(|h| live.head(&h.name).is_some_and(|o| h.matches(o)))
    }

    // Add the connector next to the rightmost output, without moving the existing
    // desktop. This also stages a handover when the two active sets are disjoint.
    fn extend(&mut self, name: &str, requested: Option<&Head>) -> Result<(), String> {
        let (x, y) = self.active().map(|h| (h.x + h.size().0, h.y)).max().ok_or("No active display")?;
        let priority = if self.backend == Backend::KScreen { self.active().count() as u32 + 1 } else { 0 };
        let h = self.heads.iter_mut().find(|o| o.name == name).ok_or("Display disconnected")?;
        if !h.can_toggle {
            return Err("Output cannot be enabled safely".into());
        }
        if let Some(saved) = requested {
            h.mode = Some(saved.resolve(h)?.clone());
            h.rotation = saved.rotation;
            h.scale = saved.scale;
        }
        if h.mode.is_none() {
            return Err("No preferred display mode".into());
        }
        h.active = true;
        h.x = x;
        h.y = y;
        h.priority = priority;
        if let Some((w, height)) = &mut self.framebuffer {
            let (width, rows) = h.size();
            *w = (*w).max((x + width) as u32);
            *height = (*height).max((y + rows) as u32);
        }
        self.validate()
    }

    fn for_game(&self, target: &str, exclusive: bool, mode: &str) -> Result<Self, String> {
        let mut desired = self.clone();
        let head = desired.heads.iter_mut().find(|h| h.name == target).ok_or("Game display is not connected")?;
        if !mode.is_empty() {
            if !exclusive {
                return Err("A game mode requires exclusive output".into());
            }
            head.mode = Some(head.selected_mode(mode)?.clone());
        }
        if !head.active {
            desired.extend(target, None)?;
        }
        let old_priority = desired.head(target).ok_or("Unknown output")?.priority;
        let mut framebuffer = None;
        for h in desired.heads.iter_mut().filter(|h| h.active) {
            if h.name == target {
                h.priority = 1;
                if exclusive {
                    h.x = 0;
                    h.y = 0;
                    let (w, height) = h.size();
                    framebuffer = Some((w as u32, height as u32));
                }
            } else if exclusive {
                h.active = false;
                h.priority = 0;
            } else if self.backend == Backend::Xrandr {
                h.priority = 0;
            } else if h.priority < old_priority {
                h.priority += 1;
            }
        }
        if exclusive && self.backend == Backend::Xrandr {
            desired.framebuffer = framebuffer;
        }
        desired.validate()?;
        Ok(desired)
    }

    fn args(&self, desired: &Self) -> Result<Vec<String>, String> {
        // Never turn off an unknown display that was plugged in during play.
        for h in self.active() {
            let to = desired.head(&h.name).ok_or("A new active output appeared")?;
            if !to.active && !h.can_toggle {
                return Err("Output cannot be disabled".into());
            }
        }
        for h in desired.active() {
            let live = self.head(&h.name).ok_or_else(|| format!("Reconnect {}", h.name))?;
            if !live.active && !live.can_toggle {
                return Err("Cannot reactivate display".into());
            }
            h.resolve(live)?;
        }
        match self.backend {
            Backend::KScreen => kscreen::args(self, desired),
            Backend::Xrandr => xrandr::args(self, desired),
        }
    }

    // Restoration only. `self` must already be limited to the outputs in `desired`.
    fn transition(&self, desired: &Self, run: &mut Run<'_>) -> Result<(), String> {
        self.transition_after(desired, true, || Ok(()), run)
    }

    fn transition_after(
        &self,
        desired: &Self,
        restoring: bool,
        before_change: impl FnOnce() -> Result<(), String>,
        run: &mut Run<'_>,
    ) -> Result<(), String> {
        if desired.matches(self) {
            return Ok(());
        }
        let args = self.args(desired)?;
        // With every screen off there is no picture to protect by staging.
        if self.active().next().is_none() || self.active().any(|h| desired.head(&h.name).is_some_and(|d| d.active)) {
            before_change()?;
            return self.execute(args, desired, restoring, run).map(|_| ());
        }
        // Enabling a previously inactive TV can fail for lack of bandwidth or a
        // sleeping connector. Require a verified active output before disabling the old one.
        let target = desired.active().next().ok_or("No target output")?;
        let mut both = self.clone();
        both.extend(&target.name, Some(target))?;
        let staged_args = self.args(&both)?;
        before_change()?;
        let staged = self.execute(staged_args, &both, restoring, run)?;
        staged.execute(staged.args(desired)?, desired, restoring, run).map(|_| ())
    }

    fn execute(&self, args: Vec<String>, desired: &Self, restoring: bool, run: &mut Run<'_>) -> Result<Self, String> {
        run(self.backend(), &args)?;
        // A zero exit status does not mean the compositor accepted every change.
        for attempt in 0..6 {
            if attempt > 0 {
                thread::sleep(Duration::from_millis(180));
            }
            let actual =
                if restoring { self.backend.read_live(run)?.known_to(desired) } else { self.backend.read(run)? };
            if desired.matches(&actual) {
                return Ok(actual);
            }
        }
        Err("The display server did not confirm the requested layout".into())
    }
}

#[cfg(test)]
mod tests;
