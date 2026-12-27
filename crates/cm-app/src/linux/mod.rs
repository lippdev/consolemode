//! The Linux front end and the command line share the same session engine.
//! Inventory is read off the UI thread. Only a launch or explicit recovery
//! may change devices. Opening the Home also recovers an interrupted session.
mod cli;
mod input;
mod ui;

use std::{collections::HashMap, path::PathBuf, sync::mpsc, thread};

use cm_linux::{
    audio, display,
    launcher::{self, Target},
    session::{self, Command, Phase, Problem},
    storage::{Paths, Settings},
};
use crate::i18n::t;

pub use cli::main;

struct Choice {
    id: String,
    label: String,
}

struct Card {
    name: String,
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
        Problem::Profile => t("Falha ao ler a configuração. Verifique o arquivo e reabra o app. Sessões e salvamento estão pausados."),
        Problem::Display => t("Não foi possível usar a tela selecionada. Verifique a conexão e atualize os dispositivos."),
        Problem::Audio => t("A saída de áudio não está disponível. Atualize os dispositivos ou escolha outra saída."),
        Problem::Launch => t("Não foi possível iniciar ou manter o aplicativo aberto."),
        Problem::SteamMissing => t("Instale a Steam pelo sistema ou pelo Flatpak e atualize os dispositivos."),
        Problem::Unconfirmed => t("O tempo de confirmação acabou. A tela anterior foi restaurada."),
        Problem::Restore => t("Reconecte os dispositivos e reabra o Console Mode para concluir a restauração."),
    }.into()
}

fn cards() -> Vec<Card> {
    let mut cards = vec![Card {
        name: "Steam Big Picture".into(),
        target: Target::Steam,
        cover: None,
        hero: None,
    }];
    for (name, target) in launcher::detected_programs() {
        cards.push(Card { name: name.into(), cover: None, hero: None, target });
    }
    if let Some(root) = cm_platform::steam::steam_dir() {
        for game in cm_platform::steam::recent_games(&root, 32) {
            cards.push(Card {
                name: game.name, cover: game.cover, hero: game.hero,
                target: Target::Game(game.app_id),
            });
        }
    }
    cards
}

fn inventory(recover: bool) -> Model {
    let mut warning = None;
    let settings = match Paths::discover() {
        Ok(paths) => {
            if recover && let Err(e) = session::recover(&paths) { warning = Some(message(e)); }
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
            let screens = layout.outputs().into_iter().map(|o| {
                let supported = layout.available_modes(&o.id).into_iter()
                    .map(|(id, label)| Choice { id, label }).collect();
                modes.insert(o.id.clone(), supported);
                Choice { id: o.id, label: o.label }
            }).collect();
            (layout.backend().to_string(), screens)
        }
        Err(e) => {
            eprintln!("Console Mode (display): {e}");
            warning.get_or_insert_with(|| t("Troca de tela indisponível. Use KDE Plasma no Wayland ou uma sessão X11.").into());
            ("Linux".into(), Vec::new())
        }
    };
    let sinks: Vec<_> = audio::outputs().unwrap_or_else(|e| {
        eprintln!("Console Mode (audio): {e}");
        Vec::new()
    }).into_iter().map(|o| Choice { id: o.id, label: o.label }).collect();
    if !settings.display.is_empty() && !screens.iter().any(|x| x.id == settings.display) {
        warning.get_or_insert_with(|| message(Problem::Display));
    }
    if !settings.sink.is_empty() && !sinks.iter().any(|x| x.id == settings.sink) {
        warning.get_or_insert_with(|| message(Problem::Audio));
    }
    Model { settings, cards: cards(), screens, modes, sinks, warning, backend }
}

fn load() -> Model { inventory(true) }

fn save(settings: &Settings) -> Result<(), String> {
    Paths::discover().and_then(|paths| paths.save(settings)).map_err(|e| {
        if e.kind() == std::io::ErrorKind::WouldBlock { return message(Problem::Busy); }
        t("Não foi possível salvar as alterações. Confira o espaço livre e as permissões da pasta.").into()
    })
}

enum Event {
    Confirm,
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
    thread::Builder::new().name("cm-session".into()).spawn(move || {
        let result = session::run(&paths, &settings, &target, rx, |phase| {
            let _ = tx.unbounded_send(match phase {
                Phase::Confirm => Event::Confirm,
                Phase::Running => Event::Running,
                Phase::Restoring => Event::Restoring,
            });
        });
        let _ = tx.unbounded_send(Event::Finished(result.map_err(message)));
    }).map_err(|_| message(Problem::Launch))?;
    Ok(Session { commands, events })
}
