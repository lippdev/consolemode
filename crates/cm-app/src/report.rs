//! Local diagnostic export only. Public issue drafts are built separately in feedback.rs.
//! The detailed report is copied and saved only when the user explicitly asks for it.

use std::path::Path;

use cm_core::{
    config::Config,
    controller_battery::{self as battery, BatteryReading},
    diagnostics::{self as diag, AppInfo, AudioInfo, ControllerInfo, DisplayInfo, Report, SystemInfo},
    update::CHANNEL,
};
use gpui::{ClipboardItem, Context};

use crate::{home::Console, i18n::{t, tf}, input::PadInfo};

/// The report's file in the data folder.
pub const FILE: &str = "diagnostico.txt";

impl Console {
    pub(crate) fn export_report(&mut self, cx: &mut Context<Self>) {
        if self.report_busy { return self.show_toast(t("Aguarde, ainda estou trabalhando nisso."), cx); }
        self.report_busy = true;
        self.show_toast(t("Reunindo as informações do relatório…"), cx);
        let (config, data_dir, batteries, pads) = (self.config.clone(), self.paths.data_dir.clone(), self.batteries.clone(), crate::input::connected());
        let language = crate::i18n::code();
        cx.spawn(async move |this, cx| {
            let dir = data_dir.clone();
            let text = cx.background_executor().spawn(async move { gather(&config, &dir, &batteries, &pads, language) }).await;
            let _ = this.update(cx, |c, cx| { c.report_busy = false; c.finish_report(text, &data_dir, cx); });
        }).detach();
    }

    /// This action has no browser or network side effects.
    fn finish_report(&mut self, text: String, data_dir: &Path, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        let path = data_dir.join(FILE);
        // Windows' editors want CRLF
        let saved = std::fs::write(&path, text.replace('\n', "\r\n"));
        if let Err(e) = saved {
            crate::startup_log(&format!("relatório: não foi possível salvar: {e}"));
            self.show_toast(t("Relatório copiado para a área de transferência. Não foi possível salvar o arquivo."), cx);
        } else {
            crate::startup_log(&format!("relatório: copiado e salvo em {}", path.display()));
            self.show_toast(&tf("Diagnóstico copiado e salvo em {0}.", &[&path.display()]), cx);
        }
    }
}

/// Reads everything on a worker thread; each section that fails reads "unavailable" in the report.
/// The export stays on the user's machine.
fn gather(config: &Config, data_dir: &Path, batteries: &[BatteryReading], pads: &[PadInfo], language: &str) -> String {
    let version = env!("CARGO_PKG_VERSION");
    let windows = cm_platform::describe_windows();
    let report = Report {
        system: Some(SystemInfo { app_version: version.into(), channel: CHANNEL.into(), windows, runtime: format!("Rust {}", std::env::consts::ARCH), language: language.into() }),
        displays: cm_platform::displays::list_displays().ok().map(|list| list.iter()
            // screens Windows only remembers (no source) are noise, unless they are the ones Console Mode uses
            .filter(|d| d.active || !d.gdi_name.is_empty() || d.stable_id.eq_ignore_ascii_case(&config.focus_monitor) || config.hide_monitors.iter().any(|h| h.eq_ignore_ascii_case(&d.stable_id)))
            .map(|d| DisplayInfo {
            name: format!("{} ({})", d.friendly_name, d.gdi_name.trim_start_matches(r"\\.\")),
            mode: d.current_mode.map(|m| format!("{} × {} @ {} Hz", m.width, m.height, m.refresh_hz)).unwrap_or_default(),
            hdr: match (d.active, d.hdr_supported, d.hdr_enabled) { (false, ..) => "", (_, Some(false), _) => "unsupported", (_, _, Some(true)) => "on", (_, _, Some(false)) => "off", _ => "" }.into(),
            active: d.active,
            primary: d.primary,
            focus: d.stable_id.eq_ignore_ascii_case(&config.focus_monitor),
            hidden: config.hide_monitors.iter().any(|h| h.eq_ignore_ascii_case(&d.stable_id)),
        }).collect()),
        audio: cm_platform::audio::list_outputs().ok().map(|list| {
            let outputs = cm_platform::audio::settings_outputs(list, &config.audio_device_id);
            let chosen = cm_platform::audio::selected(&outputs, &config.audio_device_id);
            outputs.iter().map(|a| AudioInfo {
                active: a.is_active,
                name: a.friendly_name.clone(),
                is_default: a.is_default,
                configured: chosen.is_some_and(|d| d.endpoint_id == a.endpoint_id),
            }).collect()
        }),
        controllers: Some(pads.iter().map(|p| ControllerInfo {
            name: format!("{}{}", p.name, match (p.vendor, p.product) { (Some(v), Some(pr)) => format!(" ({v:04X}:{pr:04X})"), _ => String::new() }),
            kind: p.kind.to_string(),
            detail: batteries.iter().find(|b| b.id == p.id || (b.bluetooth && Some(b.vendor) == p.vendor && Some(b.product) == p.product))
                .map(|b| format!("{}{}", battery::describe(b), if b.bluetooth { " (Windows Bluetooth)" } else { "" })),
        }).chain(
            // other brands' centre button: each HID collection looked at and whether it is read (1.7.1 #226/#227)
            cm_platform::hid_win::describe().into_iter().map(|line| ControllerInfo { name: line, kind: "HID".into(), detail: None })
        ).collect()),
        apps: Some(vec![
            found("Steam", cm_platform::steam::steam_dir().map(|d| d.join("steam.exe")).filter(|p| p.exists()).map(|p| p.display().to_string())),
            found("Playnite", cm_platform::launch::playnite_exe(&config.playnite_path)),
            found("RTSS", cm_platform::rtss::install_path().map(|p| p.display().to_string())),
            found("ControlFS", cm_platform::helper_apps::find_exe(cm_core::helper_apps::App::ControlFs)),
            found("JoyChromium", cm_platform::helper_apps::find_exe(cm_core::helper_apps::App::JoyChromium)),
        ]),
        launches: Some(config.fullscreen_mode.clone()),
        log: read_log(data_dir),
    };
    diag::format(&report)
}

fn found(name: &str, path: Option<String>) -> AppInfo { AppInfo { name: name.into(), path, version: None } }

/// The app's log, last lines last. The app may be writing it at the same time.
fn read_log(data_dir: &Path) -> Option<Vec<String>> {
    let path = data_dir.join("consolemode2.log");
    if !path.exists() { return Some(Vec::new()); }
    let text = std::fs::read_to_string(&path).ok()?;
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    Some(lines[lines.len().saturating_sub(diag::LOG_LINES)..].to_vec())
}
