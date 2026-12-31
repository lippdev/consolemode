//! Public GitHub drafts. Unlike the local diagnostics export, this path never
//! interpolates arbitrary log text, paths, device names or command arguments.
use crate::{diagnostics, update::REPOSITORY};

pub const RECENT_EVENTS: usize = 5;
pub const MAX_URL_BYTES: usize = 1900;

/// Restrict the Windows description to the numeric build. Edition/display
/// version strings can be edited in the registry and don't belong in a URL.
pub fn environment(version: &str, windows: &str, language: &str) -> String {
    let build = windows.rsplit_once("(build ").and_then(|(_, s)| s.split_once(','))
        .map(|(s, _)| s).filter(|s| {
            !s.is_empty() && s.len() <= 16 && s.split('.').all(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
        });
    let os = build.map_or_else(|| "Windows".to_owned(), |b| format!("Windows {b}"));
    format!("Console Mode {version} · {os} · {} · {language}", std::env::consts::ARCH)
}

/// Known event names only. Anything following a matched prefix (even a
/// seemingly harmless Windows error) stays local. Skip unrecognised lines.
fn event(line: &str) -> Option<String> {
    let (time, message) = line.split_once("  ")?;
    let (hour, minute) = time.split_once(':')?;
    if hour.len() != 2 || minute.len() != 2 || !hour.bytes().chain(minute.bytes()).all(|c| c.is_ascii_digit())
        || hour.parse::<u8>().ok()? > 23 || minute.parse::<u8>().ok()? > 59 { return None; }
    let code = [
        ("Console Mode ", "app.start"),
        ("config: falha ao salvar", "config.save_failed"),
        ("config: Broken", "config.invalid"),
        ("config: Unavailable", "config.unavailable"),
        ("first render", "ui.ready"),
        ("sessão: início,", "session.start"),
        ("sessão: aguardando o modo de vídeo", "display.waiting"),
        ("sessão: modo não aplicado", "display.mode_failed"),
        ("sessão: áudio não trocou", "audio.switch_failed"),
        ("sessão: HDR não ligou", "hdr.enable_failed"),
        ("sessão: iniciador aberto", "launcher.started"),
        ("sessão: Big Picture apareceu", "steam.big_picture"),
        ("sessão: Playnite apareceu", "playnite.ready"),
        ("sessão: fim (", "session.end"),
        ("automação: falha", "automation.failed"),
        ("restauração: Big Picture não fechou", "steam.close_failed"),
        ("restauração: as telas não voltaram", "display.restore_failed"),
        ("restauração: o áudio não voltou", "audio.restore_failed"),
        ("restauração: o diário fica", "restore.pending"),
        ("restauração: concluída", "restore.complete"),
        ("recuperação: diário ilegível", "recovery.invalid"),
        ("recuperação: sessão", "recovery.start"),
        ("atualização: não foi possível procurar", "update.check_failed"),
        ("atualização: download recusado", "update.download_failed"),
    ].into_iter().find_map(|(prefix, code)| message.starts_with(prefix).then_some(code))?;
    Some(format!("{time}  {code}"))
}

pub fn recent_events(log: &str) -> Vec<String> {
    let mut events: Vec<_> = log.lines().rev().filter_map(event).take(RECENT_EVENTS).collect();
    events.reverse();
    events
}

/// The preview and the GitHub form share these exact details. Keep ample room
/// for URL encoding when the system browser opens the link via ShellExecute.
pub fn draft_url(title: &str, questions: &str, details: &str) -> Option<String> {
    // Encoding can only increase the length. Skip needless work for large pastes.
    if title.len() + questions.len() + details.len() > MAX_URL_BYTES { return None; }
    let body = format!("{questions}\n\n\n```text\n{details}\n```\n");
    let url = diagnostics::issue_url(REPOSITORY, title, &body);
    (url.len() <= MAX_URL_BYTES).then_some(url)
}

/// Only a plain creator handle can become a donation URL.
pub fn ko_fi_url(handle: &str) -> Option<String> {
    let name = handle.trim();
    (!name.is_empty() && name.len() <= 64 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
        .then(|| format!("https://ko-fi.com/{name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_events_never_copy_raw_fields_or_unknown_lines() {
        let log = "12:10  sessão: início, foco=C:\\Users\\Alice\\Games, token=abc\n\
                   12:11  automação: falha na ação https://example.org/private\n\
                   12:12  máquina-pessoal, 10.0.0.1\n\
                   12:13  sessão: áudio não trocou: Bluetooth de Maria\n\
                   99:99  first render\n\
                   +1:23  first render\n\
                   12:14  restauração: concluída";
        assert_eq!(recent_events(log), ["12:10  session.start", "12:11  automation.failed",
            "12:13  audio.switch_failed", "12:14  restore.complete"]);
        assert!(recent_events("an unrecognised message\n").is_empty());
    }

    #[test]
    fn events_keep_the_last_five_recognized_records_in_order() {
        let log = (0..16).map(|i| format!("01:{i:02}  first render\n")).collect::<String>();
        let events = recent_events(&log);
        assert_eq!(events.len(), RECENT_EVENTS);
        assert_eq!((&*events[0], &*events[4]), ("01:11  ui.ready", "01:15  ui.ready"));
    }

    #[test]
    fn environment_only_carries_a_numeric_build() {
        assert!(environment("2.0", "Windows 11 Pro (build 26100.123, x86_64)", "ja-JP").contains("26100.123"));
        assert!(!environment("2.0", "Windows (build PERSONAL, PC)", "ko-KR").contains("PERSONAL"));
    }

    #[test]
    fn drafts_are_bounded_and_encoded_and_support_links_have_one_host() {
        let url = draft_url("[2.0] 改善案", "期待した動作\n", "12:34  ui.ready").unwrap();
        assert!(url.starts_with("https://github.com/lippdev/consolemode/issues/new?title="));
        assert!(url.contains("%E6%94%B9") && url.contains("12%3A34"));
        assert!(draft_url("Title", "?", &"案".repeat(300)).is_none());
        assert_eq!(ko_fi_url("creator_1").as_deref(), Some("https://ko-fi.com/creator_1"));
        for invalid in ["", " ", "http://other", "test?url=1", "../other", "@test", "a b"] {
            assert!(ko_fi_url(invalid).is_none());
        }
    }
}
