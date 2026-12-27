//! CLI flags deliberately mirror the GUI session. No shell interpolation,
//! no saved command strings, and no guessing an exclusive display.
use serde_json::json;
use std::{env, process::ExitCode};

use super::{Command, Paths, Phase, Problem, Settings, Target, inventory, message, mpsc, session, t, ui};

const USAGE: &str = "consolemode [--fullscreen] [--quit-after SECONDS]
consolemode --list | --confirm | --stop | --recover [--discard] | --version
consolemode (--add | --remove) /PATH
consolemode [--display ID [--exclusive [--mode WIDTHxHEIGHT@HZ]]] [--audio ID] (--start | --game APPID | --run /PATH [ARGS…])";

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Ui { fullscreen: bool, quit_after: Option<u64> },
    Version,
    Help,
    List,
    Add(std::path::PathBuf),
    Remove(std::path::PathBuf),
    Control(Command),
    Recover,
    // Give up on a restoration which can no longer succeed.
    Discard,
    Guard,
    Launch(Target, Option<Settings>),
}

fn parse(argv: Vec<String>) -> Option<Action> {
    if let [flag, file] = argv.as_slice()
        && std::path::Path::new(file).is_absolute()
    {
        match flag.as_str() {
            "--add" => return Some(Action::Add(file.into())),
            "--remove" => return Some(Action::Remove(file.into())),
            _ => {}
        }
    }
    if let [first, second] = argv.as_slice()
        && matches!((first.as_str(), second.as_str()), ("--recover", "--discard") | ("--discard", "--recover"))
    {
        return Some(Action::Discard);
    }
    if let [only] = argv.as_slice() {
        match only.as_str() {
            "--version" => return Some(Action::Version),
            "--help" | "-h" => return Some(Action::Help),
            "--list" => return Some(Action::List),
            "--confirm" => return Some(Action::Control(Command::Confirm)),
            "--stop" => return Some(Action::Control(Command::Stop)),
            "--recover" => return Some(Action::Recover),
            "--recovery-guard" => return Some(Action::Guard),
            _ => {}
        }
    }
    let mut args = argv.into_iter();
    let mut settings = Settings::default();
    let mut fullscreen = false;
    let mut quit_after = None;
    let mut target = None;
    let id = |s: String| (!s.is_empty() && !s.starts_with('-') && !s.contains(char::is_control)).then_some(s);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--fullscreen" if !fullscreen => fullscreen = true,
            "--quit-after" if quit_after.is_none() => {
                quit_after = Some(args.next()?.parse::<u64>().ok().filter(|s| (1..=86400).contains(s))?);
            }
            "--exclusive" if !settings.exclusive => settings.exclusive = true,
            "--display" if settings.display.is_empty() => settings.display = id(args.next()?)?,
            "--mode" if settings.mode.is_empty() => settings.mode = id(args.next()?)?,
            "--audio" if settings.sink.is_empty() => settings.sink = id(args.next()?)?,
            "--start" if target.is_none() => target = Some(Target::Steam),
            "--game" if target.is_none() => {
                target = Some(Target::Game(args.next()?.parse::<u32>().ok().filter(|n| *n != 0)?));
            }
            "--run" if target.is_none() => {
                let path = std::path::PathBuf::from(args.next()?);
                if !path.is_absolute() {
                    return None;
                }
                target = Some(Target::Program { path, args: args.collect() });
                break;
            }
            _ => return None,
        }
    }
    if settings.exclusive && settings.display.is_empty() {
        return None;
    }
    if !settings.mode.is_empty() && !settings.exclusive {
        return None;
    }
    let explicit = (settings != Settings::default()).then_some(settings);
    match target {
        Some(target) if !fullscreen && quit_after.is_none() => Some(Action::Launch(target, explicit)),
        None if explicit.is_none() => Some(Action::Ui { fullscreen, quit_after }),
        _ => None,
    }
}

fn list() {
    let model = inventory(false);
    let devices =
        |items: &[super::Choice]| items.iter().map(|o| json!({"id": o.id, "label": o.label})).collect::<Vec<_>>();
    println!(
        "{}",
        json!({
            "version": env!("CARGO_PKG_VERSION"),
            "language": crate::i18n::code(),
            "backend": model.backend,
            "settings": model.settings,
            "screens": model.screens.iter().map(|screen| json!({
                "id": screen.id, "label": screen.label,
                "modes": devices(model.modes.get(&screen.id).map_or(&[], Vec::as_slice)),
            })).collect::<Vec<_>>(),
            "sinks": devices(&model.sinks),
            "warning": model.warning,
            "cards": model.cards.into_iter().map(|c| {
                let app_id = match c.target { Target::Game(id) => Some(id), _ => None };
                json!({"name": c.name, "app_id": app_id, "custom": c.custom})
            }).collect::<Vec<_>>(),
        })
    );
}

fn execute(action: Action) -> Result<(), String> {
    let paths = || Paths::discover().map_err(|_| message(Problem::Profile));
    match action {
        Action::Guard => session::guard(&paths()?).map_err(|e| e.to_string())?,
        Action::Ui { fullscreen, quit_after } => {
            if env::var_os("WAYLAND_DISPLAY").is_none() && env::var_os("DISPLAY").is_none() {
                return Err(t("Abra o Console Mode em uma sessão gráfica do Linux.").into());
            }
            ui::run(fullscreen, quit_after);
        }
        Action::Help => println!("{USAGE}"),
        Action::Version => println!("Console Mode {}", env!("CARGO_PKG_VERSION")),
        Action::List => list(),
        Action::Add(path) => {
            super::add_program(path)?;
        }
        Action::Remove(path) => super::remove_program(path)?,
        Action::Control(cmd) => {
            session::send(&paths()?, cmd).map_err(|_| t("Nenhuma sessão ativa foi encontrada.").to_string())?
        }
        Action::Recover => session::recover(&paths()?).map_err(message)?,
        Action::Discard => session::discard_recovery(&paths()?).map_err(message)?,
        Action::Launch(target, explicit) => {
            let paths = paths()?;
            let settings = match explicit {
                Some(s) => s,
                None => paths.load().map_err(|_| message(Problem::Profile))?,
            };
            session::handle_terminal_signals();
            // Dropping all senders signals a GUI disappearing. The CLI keeps its
            // sender until the terminal, child or control socket ends the session.
            let (_keep_alive, rx) = mpsc::channel();
            session::run(&paths, &settings, &target, rx, |phase| {
                eprintln!(
                    "CM_EVENT {}",
                    match phase {
                        Phase::Confirm(_) => "confirm",
                        Phase::Running => "running",
                        Phase::Restoring => "restoring",
                    }
                );
            })
            .map_err(message)?;
        }
    }
    Ok(())
}

pub fn main() -> ExitCode {
    let args = env::args_os().skip(1).map(|s| s.into_string().ok()).collect::<Option<Vec<_>>>();
    let Some(action) = args.and_then(parse) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    crate::i18n::set_language("");
    match execute(action) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Console Mode: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action(args: &[&str]) -> Option<Action> {
        parse(args.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn control_queries_cannot_turn_into_launches_or_select_a_device() {
        for args in [
            &["--list", "--start"][..],
            &["--stop", "--start"],
            &["--game", "0"],
            &["--display", "--start"],
            &["--exclusive", "--start"],
            &["--audio", "TV"],
            &["--run", "echo"],
            &["--display", "eDP-1", "--confirm"],
            &["--start", "--game", "42"],
            &["--fullscreen", "--start"],
            &["--quit-after", "0"],
            &["--add", "relative.AppImage"],
            &["--remove", "/my/file", "--start"],
            &["--display", "DP-1", "--mode", "1280x720@60", "--start"],
        ] {
            assert_eq!(action(args), None, "{args:?}");
        }
        assert_eq!(action(&["--game", "42"]), Some(Action::Launch(Target::Game(42), None)));
        assert_eq!(action(&["--confirm"]), Some(Action::Control(Command::Confirm)));
    }

    #[test]
    fn discarding_a_recovery_must_be_asked_for_together_with_recover() {
        assert_eq!(action(&["--recover"]), Some(Action::Recover));
        assert_eq!(action(&["--recover", "--discard"]), Some(Action::Discard));
        assert_eq!(action(&["--discard", "--recover"]), Some(Action::Discard));
        for args in [
            &["--discard"][..],
            &["--discard", "--discard"],
            &["--discard", "--start"],
            &["--recover", "--start"],
            &["--recover", "--discard", "--stop"],
        ] {
            assert_eq!(action(args), None, "{args:?}");
        }
    }

    #[test]
    fn one_shot_settings_and_literal_program_arguments_remain_separate() {
        let launch = action(&[
            "--display",
            "HDMI-A-1",
            "--exclusive",
            "--mode",
            "1920x1080@59.94",
            "--audio",
            "alsa.stereo",
            "--run",
            "/opt/My Game",
            "--stop",
            "$(example)",
            "",
        ]);
        assert_eq!(
            launch,
            Some(Action::Launch(
                Target::Program {
                    path: "/opt/My Game".into(),
                    args: vec!["--stop".into(), "$(example)".into(), "".into()]
                },
                Some(Settings {
                    display: "HDMI-A-1".into(),
                    sink: "alsa.stereo".into(),
                    exclusive: true,
                    mode: "1920x1080@59.94".into()
                }),
            ))
        );
    }
}
