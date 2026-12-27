//! The Linux front end and the command line share the same session engine.
//! Inventory is read off the UI thread. Only a launch or explicit recovery
//! may change devices. Opening the Home also recovers an interrupted session.
mod cli;
mod input;
mod ui;

use std::{collections::HashMap, path::PathBuf, sync::mpsc, thread};

use crate::i18n::t;
use cm_linux::{
    audio, display,
    launcher::{self, Target},
    session::{self, Command, Phase, Problem},
    storage::{Paths, Settings},
};

pub use cli::main;

struct Choice {
    id: String,
    label: String,
}

struct Card {
    name: String,
    custom: bool,
    cover: Option<PathBuf>,
    hero: Option<PathBuf>,
    target: Target,
}

struct Model {
    cards: Vec<Card>,
    screens: Vec<Choice>,
    modes: HashMap<String, Vec<Choice>>,
    sinks: Vec<Choice>,
    settings: Settings,
    warning: Option<String>,
    backend: String,
}

fn message(problem: Problem) -> String {
    match problem {
        Problem::Busy => t("Já existe uma sessão em andamento."),
        Problem::Profile => {
            t("Falha ao ler a configuração. Verifique o arquivo e reabra o app. Sessões e salvamento estão pausados.")
        }
        Problem::Display => {
            t("Não foi possível usar a tela selecionada. Verifique a conexão e atualize os dispositivos.")
        }
        Problem::Audio => t("A saída de áudio não está disponível. Atualize os dispositivos ou escolha outra saída."),
        Problem::Launch => t("Não foi possível iniciar ou manter o aplicativo aberto."),
        Problem::SteamMissing => t("Instale a Steam pelo sistema ou pelo Flatpak e atualize os dispositivos."),
        Problem::Unconfirmed => t("O tempo de confirmação acabou. A tela anterior foi restaurada."),
        Problem::Restore => t("Reconecte os dispositivos e reabra o Console Mode para concluir a restauração."),
    }
    .into()
}

fn cards(programs: Vec<PathBuf>) -> Vec<Card> {
    let mut cards = vec![Card {
        name: "Steam Big Picture".into(),
        custom: false,
        target: Target::Steam,
        cover: launcher::icon(&Target::Steam),
        hero: None,
    }];
    for (name, target) in launcher::detected_programs() {
        cards.push(Card { name: name.into(), custom: false, cover: launcher::icon(&target), hero: None, target });
    }
    for path in programs {
        if launcher::is_steam_path(&path) {
            continue;
        }
        let Some(filename) = path.file_name().and_then(|s| s.to_str()) else { continue };
        let name = filename.strip_suffix(".AppImage").filter(|s| !s.is_empty()).unwrap_or(filename).to_string();
        let target = Target::Program { path, args: Vec::new() };
        if cards.iter().any(|c| c.target == target) {
            continue;
        }
        cards.push(Card { name, custom: true, cover: None, hero: None, target });
    }
    if let Some(root) = cm_platform::steam::steam_dir() {
        for game in cm_platform::steam::recent_games(&root, 32) {
            cards.push(Card {
                custom: false,
                name: game.name,
                cover: game.cover,
                hero: game.hero,
                target: Target::Game(game.app_id),
            });
        }
    }
    cards
}

fn inventory(recover: bool) -> Model {
    let mut warning = None;
    let mut programs = Vec::new();
    let settings = match Paths::discover() {
        Ok(paths) => {
            if recover && let Err(e) = session::recover(&paths) {
                warning = Some(message(e));
            }
            programs = paths.programs().unwrap_or_else(|_| {
                warning.get_or_insert_with(|| {
                    t("Não foi possível ler a lista de aplicativos. O arquivo foi preservado.").into()
                });
                Vec::new()
            });
            paths.load().unwrap_or_else(|_| {
                warning.get_or_insert_with(|| message(Problem::Profile));
                Settings::default()
            })
        }
        Err(_) => {
            warning = Some(message(Problem::Profile));
            Settings::default()
        }
    };
    let mut modes = HashMap::new();
    let (backend, screens) = match display::snapshot() {
        Ok(layout) => {
            let screens = layout
                .outputs()
                .into_iter()
                .map(|o| {
                    let supported =
                        layout.available_modes(&o.id).into_iter().map(|(id, label)| Choice { id, label }).collect();
                    modes.insert(o.id.clone(), supported);
                    Choice { id: o.id, label: o.label }
                })
                .collect();
            (layout.backend().to_string(), screens)
        }
        Err(e) => {
            eprintln!("Console Mode (display): {e}");
            warning.get_or_insert_with(|| {
                t("Troca de tela indisponível. Use KDE Plasma no Wayland ou uma sessão X11.").into()
            });
            ("Linux".into(), Vec::new())
        }
    };
    let sinks: Vec<_> = audio::outputs()
        .unwrap_or_else(|e| {
            eprintln!("Console Mode (audio): {e}");
            Vec::new()
        })
        .into_iter()
        .map(|o| Choice { id: o.id, label: o.label })
        .collect();
    if !settings.display.is_empty() && !screens.iter().any(|x| x.id == settings.display) {
        warning.get_or_insert_with(|| message(Problem::Display));
    }
    if !settings.sink.is_empty() && !sinks.iter().any(|x| x.id == settings.sink) {
        warning.get_or_insert_with(|| message(Problem::Audio));
    }
    Model { settings, cards: cards(programs), screens, modes, sinks, warning, backend }
}

fn load() -> Model {
    inventory(true)
}

fn program_error(e: std::io::Error) -> String {
    use std::io::ErrorKind;
    match e.kind() {
        ErrorKind::WouldBlock => message(Problem::Busy),
        ErrorKind::InvalidInput => {
            t("Escolha um arquivo executável do Linux ou um AppImage com permissão de execução.").into()
        }
        ErrorKind::InvalidData => t("Não foi possível ler a lista de aplicativos. O arquivo foi preservado.").into(),
        ErrorKind::NotFound => t("O aplicativo não foi encontrado. Adicione o executável novamente.").into(),
        _ => t("Não foi possível salvar as alterações. Confira o espaço livre e as permissões da pasta.").into(),
    }
}

fn add_program(path: PathBuf) -> Result<Target, String> {
    if launcher::is_steam_path(&path) {
        return Ok(Target::Steam);
    }
    // Return the detected entry itself, so its existing card gets selected.
    if let Some((_, target)) =
        launcher::detected_programs().into_iter().find(|(_, target)| launcher::is_alias(&path, target))
    {
        return Ok(target);
    }
    Paths::discover().and_then(|p| p.add_program(path.clone())).map_err(program_error)?;
    Ok(Target::Program { path, args: Vec::new() })
}

fn remove_program(path: PathBuf) -> Result<(), String> {
    Paths::discover().and_then(|p| p.remove_program(&path)).map_err(program_error)
}

fn save(settings: &Settings) -> Result<(), String> {
    Paths::discover().and_then(|paths| paths.save(settings)).map_err(|e| {
        if e.kind() == std::io::ErrorKind::WouldBlock {
            return message(Problem::Busy);
        }
        t("Não foi possível salvar as alterações. Confira o espaço livre e as permissões da pasta.").into()
    })
}

enum Event {
    Confirm(std::time::Instant),
    Running,
    Restoring,
    Finished(Result<(), String>),
}

struct Session {
    commands: mpsc::Sender<Command>,
    events: futures::channel::mpsc::UnboundedReceiver<Event>,
}

fn start(settings: Settings, target: Target) -> Result<Session, String> {
    let paths = Paths::discover().map_err(|_| message(Problem::Profile))?;
    let (commands, rx) = mpsc::channel();
    let (tx, events) = futures::channel::mpsc::unbounded();
    thread::Builder::new()
        .name("cm-session".into())
        .spawn(move || {
            let result = session::run(&paths, &settings, &target, rx, |phase| {
                let _ = tx.unbounded_send(match phase {
                    Phase::Confirm(since) => Event::Confirm(since),
                    Phase::Running => Event::Running,
                    Phase::Restoring => Event::Restoring,
                });
            });
            let _ = tx.unbounded_send(Event::Finished(result.map_err(message)));
        })
        .map_err(|_| message(Problem::Launch))?;
    Ok(Session { commands, events })
}
