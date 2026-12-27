//! SDL owns controller handles on one thread. GPUI decides which presses may
//! reach the UI while another app (usually the game) has keyboard focus.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use cm_core::shortcuts::{BACK, HoldTracker, START};
use futures::channel::mpsc;
use sdl3::{
    event::Event,
    gamepad::{Axis, Button, Gamepad, GamepadType},
    joystick::JoystickId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Accept,
    Back,
    Tab,
    Refresh,
    Fullscreen,
    Remove,
    ExitSession,
}

pub enum Input {
    Press(Key),
    // The last time this particular pad was observed with A / cross released.
    // A press already in the UI queue cannot acquire a newer timestamp.
    Accept(Option<Instant>),
    Connected { name: String, playstation: bool },
    Disconnected,
}

fn button_key(button: Button) -> Option<Key> {
    match button {
        Button::DPadUp => Some(Key::Up),
        Button::DPadDown => Some(Key::Down),
        Button::DPadLeft => Some(Key::Left),
        Button::DPadRight => Some(Key::Right),
        Button::South => Some(Key::Accept),
        Button::East => Some(Key::Back),
        Button::LeftShoulder | Button::RightShoulder => Some(Key::Tab),
        Button::West => Some(Key::Refresh),
        Button::North => Some(Key::Fullscreen),
        _ => None,
    }
}

#[derive(Default)]
struct Stick {
    held: Option<Key>,
    next: Duration,
}

impl Stick {
    fn poll(&mut self, x: i16, y: i16, now: Duration) -> Option<Key> {
        let (x, y) = (i32::from(x), i32::from(y));
        let magnitude = x.abs().max(y.abs());
        // Use a lower release threshold to prevent drifting around a boundary.
        if magnitude < 14_000 {
            self.held = None;
            return None;
        }
        if magnitude < 20_000 {
            return None;
        }
        let direction = if x.abs() > y.abs() {
            if x < 0 { Key::Left } else { Key::Right }
        } else if y < 0 {
            Key::Up
        } else {
            Key::Down
        };
        if self.held == Some(direction) {
            if now < self.next {
                return None;
            }
            self.next = now + Duration::from_millis(130);
        } else {
            self.held = Some(direction);
            self.next = now + Duration::from_millis(380);
        }
        Some(direction)
    }
}

struct Device {
    id: JoystickId,
    pad: Gamepad,
    stick: Stick,
    exit: HoldTracker,
    view_down: Option<Duration>,
    south_up: Option<Instant>,
}

impl Device {
    fn new(id: JoystickId, pad: Gamepad) -> Self {
        let mut exit = HoldTracker::new();
        exit.set(BACK | START, Duration::from_secs(1));
        Self { id, pad, stick: Stick::default(), exit, view_down: None, south_up: None }
    }

    fn connected(&self) -> Input {
        Input::Connected {
            name: self.pad.name().unwrap_or_default(),
            playstation: matches!(self.pad.r#type(), GamepadType::PS3 | GamepadType::PS4 | GamepadType::PS5),
        }
    }

    fn activate(&self, active: &mut Option<JoystickId>, send: &impl Fn(Input)) {
        if *active != Some(self.id) {
            *active = Some(self.id);
            send(self.connected());
        }
    }

    // View/Select is a shortcut only on a short, standalone release. A second
    // button cancels the tap, as does handing input over to a game.
    fn button_down(&mut self, button: Button, now: Duration) -> Option<Key> {
        self.view_down = (button == Button::Back && !self.pad.button(Button::Start)).then_some(now);
        button_key(button)
    }

    fn view_up(&mut self, now: Duration) -> Option<Key> {
        let start = self.view_down.take()?;
        (now.saturating_sub(start) < Duration::from_millis(650) && !self.pad.button(Button::Start))
            .then_some(Key::Remove)
    }

    fn poll(&mut self, running: bool, now: Duration) -> Option<Key> {
        self.exit.set_enabled(running);
        if running {
            self.view_down = None;
            self.south_up = None;
            let chord = self.pad.button(Button::Back) && self.pad.button(Button::Start);
            self.exit.poll(chord, now).then_some(Key::ExitSession)
        } else {
            if !self.pad.button(Button::South) {
                self.south_up = Some(Instant::now());
            }
            self.stick.poll(self.pad.axis(Axis::LeftX), self.pad.axis(Axis::LeftY), now)
        }
    }
}

/// Avoid sending gameplay to GPUI at all. The UI also filters input already
/// queued at the moment focus changes.
#[derive(Clone, Default)]
pub struct Playing(Arc<AtomicBool>);

impl Playing {
    pub fn set(&self, running: bool) {
        self.0.store(running, Ordering::Relaxed);
    }
    fn get(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

pub fn spawn() -> (Playing, mpsc::UnboundedReceiver<Input>) {
    let mode = Playing::default();
    let playing = mode.clone();
    let (tx, rx) = mpsc::unbounded();
    let result = std::thread::Builder::new().name("linux-controllers".into()).spawn(move || {
        // Only the explicit two-button exit gesture is honoured in the background.
        sdl3::hint::set("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1");
        sdl3::hint::set("SDL_NO_SIGNAL_HANDLERS", "1");
        let Ok(sdl) = sdl3::init() else {
            eprintln!("Controle: falha ao iniciar SDL");
            return;
        };
        let Ok(pads) = sdl.gamepad() else {
            eprintln!("Controle: SDL Gamepad indisponível");
            return;
        };
        let Ok(mut pump) = sdl.event_pump() else {
            eprintln!("Controle: SDL sem eventos");
            return;
        };
        let mut devices = Vec::<Device>::new();
        let started = Instant::now();
        let send = |event| {
            let _ = tx.unbounded_send(event);
        };
        for id in pads.gamepads().unwrap_or_default() {
            if let Ok(pad) = pads.open(id) {
                devices.push(Device::new(id, pad));
            }
        }
        let mut active = None;
        if let Some(d) = devices.last() {
            d.activate(&mut active, &send);
        }
        while !tx.is_closed() {
            let delay = if devices.is_empty() { 250 } else { 32 };
            let first = pump.wait_event_timeout(Duration::from_millis(delay));
            for event in first.into_iter().chain(pump.poll_iter()) {
                match event {
                    Event::GamepadAdded { which, .. } => {
                        if devices.iter().any(|d| d.id == which) {
                            continue;
                        }
                        if let Ok(pad) = pads.open(which) {
                            let device = Device::new(which, pad);
                            device.activate(&mut active, &send);
                            devices.push(device);
                        }
                    }
                    Event::GamepadRemoved { which, .. } => {
                        devices.retain(|d| d.id != which);
                        if active == Some(which) {
                            active = None;
                            if let Some(d) = devices.last() {
                                d.activate(&mut active, &send);
                            } else {
                                send(Input::Disconnected);
                            }
                        }
                    }
                    Event::GamepadButtonDown { which, button, .. } if !playing.get() => {
                        let Some(d) = devices.iter_mut().find(|d| d.id == which) else { continue };
                        if let Some(key) = d.button_down(button, started.elapsed()) {
                            d.activate(&mut active, &send);
                            if key == Key::Accept {
                                send(Input::Accept(d.south_up.take()));
                            } else {
                                send(Input::Press(key));
                            }
                        }
                    }
                    Event::GamepadButtonUp { which, button: Button::Back, .. } if !playing.get() => {
                        let Some(d) = devices.iter_mut().find(|d| d.id == which) else { continue };
                        if let Some(key) = d.view_up(started.elapsed()) {
                            d.activate(&mut active, &send);
                            send(Input::Press(key));
                        }
                    }
                    _ => {}
                }
            }
            let now = started.elapsed();
            for d in &mut devices {
                if let Some(key) = d.poll(playing.get(), now) {
                    d.activate(&mut active, &send);
                    send(Input::Press(key));
                }
            }
        }
    });
    if let Err(e) = result {
        eprintln!("Controle: {e}");
    }
    (mode, rx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_uses_a_dead_zone_and_repeats_only_after_a_hold() {
        let mut stick = Stick::default();
        let ms = Duration::from_millis;
        assert_eq!(stick.poll(123, -3_400, ms(0)), None);
        assert_eq!(stick.poll(i16::MIN, 0, ms(1)), Some(Key::Left));
        assert_eq!(stick.poll(-18_000, 0, ms(100)), None);
        assert_eq!(stick.poll(-24_000, 0, ms(300)), None);
        assert_eq!(stick.poll(-24_000, 0, ms(400)), Some(Key::Left));
        assert_eq!(stick.poll(-12_000, 26_000, ms(420)), Some(Key::Down));
        assert_eq!(stick.poll(0, 0, ms(450)), None);
        assert_eq!(stick.poll(0, 30_000, ms(460)), Some(Key::Down));
    }

    #[test]
    fn menu_or_back_alone_cannot_end_a_session() {
        assert_eq!(button_key(Button::Start), None);
        assert_eq!(button_key(Button::Back), None);
        assert_eq!(button_key(Button::South), Some(Key::Accept));
        assert_eq!(button_key(Button::East), Some(Key::Back));
        assert_eq!(button_key(Button::RightShoulder), Some(Key::Tab));
    }

    // SDL's virtual device lives in this test process only. No uinput, root,
    // physical controller, window system or real-time sleeps are needed.
    #[test]
    fn virtual_sdl_gamepad_navigates_then_requires_a_fresh_exit_hold() {
        use sdl3::joystick::{JoystickType, VirtualJoystickDescription};
        let sdl = sdl3::init().unwrap();
        let sticks = sdl.joystick().unwrap();
        let pads = sdl.gamepad().unwrap();
        let mut events = sdl.event_pump().unwrap();
        let connection = sticks
            .attach_virtual_joystick(
                VirtualJoystickDescription::new()
                    .joystick_type(JoystickType::Gamepad)
                    .name("Console Mode CI")
                    .with_axes([Axis::LeftX, Axis::LeftY])
                    .with_buttons([
                        Button::South,
                        Button::East,
                        Button::West,
                        Button::North,
                        Button::Back,
                        Button::Guide,
                        Button::Start,
                    ]),
            )
            .unwrap();
        let id = connection.id();
        let source = sticks.open(id).unwrap();
        let mut device = Device::new(id, pads.open(id).unwrap());
        let ms = Duration::from_millis;
        assert_eq!(device.button_down(Button::Back, ms(0)), None);
        assert_eq!(device.view_up(ms(100)), Some(Key::Remove));
        assert_eq!(device.button_down(Button::Back, ms(200)), None);
        assert_eq!(device.button_down(Button::Start, ms(300)), None);
        assert_eq!(device.view_up(ms(350)), None);
        assert_eq!(device.button_down(Button::Back, ms(400)), None);
        assert_eq!(device.view_up(ms(1400)), None);
        assert_eq!(device.poll(false, ms(0)), None);
        assert!(device.south_up.take().is_some());
        source.set_virtual_axis(Axis::LeftX as u32, 28_000).unwrap();
        source.set_virtual_button(Button::South as u32, true).unwrap();
        sticks.update();
        assert!(events.poll_iter().any(|e| matches!(e, Event::GamepadButtonDown { which, button, .. }
            if which == id && button_key(button) == Some(Key::Accept))));
        assert_eq!(device.poll(false, ms(0)), Some(Key::Right));
        assert!(device.south_up.is_none(), "a held A cannot rearm confirmation");
        source.set_virtual_button(Button::South as u32, false).unwrap();
        sticks.update();
        assert_eq!(device.poll(false, ms(1)), None);
        assert!(device.south_up.is_some(), "releasing A arms a new press");
        for button in [Button::Back, Button::Start] {
            source.set_virtual_button(button as u32, true).unwrap();
        }
        sticks.update();
        assert_eq!(device.poll(true, ms(1)), None);
        assert!(device.south_up.is_none());
        assert_eq!(device.poll(true, ms(1200)), None);
        source.set_virtual_button(Button::Start as u32, false).unwrap();
        sticks.update();
        assert_eq!(device.poll(true, ms(1300)), None);
        source.set_virtual_button(Button::Start as u32, true).unwrap();
        sticks.update();
        assert_eq!(device.poll(true, ms(1400)), None);
        assert_eq!(device.poll(true, ms(2399)), None);
        assert_eq!(device.poll(true, ms(2400)), Some(Key::ExitSession));
        assert_eq!(device.poll(true, ms(4000)), None);
        drop(connection);
        assert!(!pads.gamepads().unwrap().contains(&id));
    }
}
