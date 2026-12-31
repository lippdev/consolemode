//! Localized highlights for the installed release. GitHub notes can include
//! two language sections or a hidden translated summary. The caller may also
//! supply the exact versioned section of the changelog for offline installs.

use semver::Version;
use serde::{Deserialize, Serialize};

pub const PORTUGUESE_HEADING: &str = "## Português (Brasil)";
pub const ENGLISH_HEADING: &str = "## English (US)";
/// `<!-- summary pt-BR: first item -->`: an HTML comment, so GitHub doesn't show it.
pub const SUMMARY_PREFIX: &str = "<!-- summary ";
/// The longest item shown.
const MAX_CHARS: usize = 140;

/// Compact sentences for a couch-sized UI. Stay inside the release's notes:
/// installation instructions, assets and comments are not change entries.
pub fn highlights(notes: &str, language: &str) -> Vec<String> {
    let lines: Vec<_> = notes.lines().collect();
    let has_pt = lines.iter().any(|l| is_heading(l, PORTUGUESE_HEADING));
    let has_en = lines.iter().any(|l| is_heading(l, ENGLISH_HEADING));
    let full_translation = (language == "pt-BR" && has_pt) || (language == "en-US" && has_en);
    let local = summary(&lines, language);
    if !full_translation && let Some(local) = local { return vec![local]; }

    // A full section in this language beats the single-line summary. If only
    // one section exists, use it rather than showing an empty dialog.
    let (wanted, other) = if has_pt && (language == "pt-BR" || !has_en) {
        (PORTUGUESE_HEADING, ENGLISH_HEADING)
    } else { (ENGLISH_HEADING, PORTUGUESE_HEADING) };
    let bilingual = has_pt || has_en;
    let mut active = !bilingual;
    let mut entries = Vec::new();
    let mut prose = None;
    let mut in_comment = false;
    for raw in lines {
        let trimmed = raw.trim().trim_start_matches('\u{feff}');
        if in_comment || trimmed.starts_with("<!--") {
            in_comment = !trimmed.contains("-->");
            continue;
        }
        if is_heading(raw, wanted) { active = true; continue; }
        if is_heading(raw, other) { active = false; continue; }
        if !active { continue; }
        if trimmed.is_empty() { continue; }
        let heading = trimmed.trim_start_matches('#').trim().to_lowercase();
        if trimmed == "---" || (trimmed.starts_with('#') && [
            "downloads", "arquivos para baixar", "installation", "instalação", "how to install", "checksums",
        ].iter().any(|h| heading.starts_with(h))) {
            break;
        }
        if trimmed.starts_with(['#', '>', '|', '<']) || trimmed.starts_with("http") { continue; }
        let item = trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ");
        let text = clean(trimmed.trim_start_matches("+ "));
        if text.is_empty() { continue; }
        if item {
            if !entries.contains(&text) { entries.push(text); }
            if entries.len() == 12 { break; }
        } else if prose.is_none() {
            prose = Some(text);
        }
    }
    if entries.is_empty() { entries.extend(local.or(prose)); }
    entries
}

/// For older consumers of the single-line release summary.
pub fn first_line(notes: Option<&str>, language: &str) -> Option<String> {
    highlights(notes?, language).into_iter().next()
}

/// A manual upgrade may have no downloaded notes. Only the exact numbered
/// section is usable: never show Unreleased or a different tag as this release.
pub fn version_section<'a>(changelog: &'a str, version: &str) -> Option<&'a str> {
    let key = format!("## [{version}]");
    let mut start = None;
    let mut pos = 0;
    for line in changelog.split_inclusive('\n') {
        let heading = line.trim().trim_start_matches('\u{feff}');
        if heading.starts_with("## ") {
            if let Some(from) = start { return Some(changelog[from..pos].trim()); }
            if heading.starts_with(&key) { start = Some(pos + line.len()); }
        }
        pos += line.len();
    }
    start.map(|from| changelog[from..].trim())
}

/// The hidden summary for exactly `language`, if the release has one.
fn summary(lines: &[&str], language: &str) -> Option<String> {
    let prefix = format!("{SUMMARY_PREFIX}{language}:");
    for raw in lines {
        let trimmed = raw.trim();
        if !trimmed.starts_with(&prefix) || !trimmed.ends_with("-->") { continue; }
        let line = clean(&trimmed[prefix.len()..trimmed.len() - 3]);
        if !line.is_empty() { return Some(line); }
    }
    None
}

/// Plain text for the notice: no list marker, bold or link syntax, at most 140 characters.
fn clean(text: &str) -> String {
    let t = text.trim().trim_start_matches(['-', '*', ' ']).replace("**", "");
    let line = strip_links(&t).replace('`', "").trim().to_string();
    if line.chars().count() > MAX_CHARS { format!("{}…", line.chars().take(MAX_CHARS).collect::<String>()) } else { line }
}

/// `[text](url)` → `text`.
fn strip_links(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let link = after.find(']').and_then(|close| {
            let tail = &after[close + 1..];
            if !tail.starts_with('(') || after[..close].is_empty() { return None; }
            tail.find(')').map(|end| (close, close + 1 + end + 1))
        });
        match link {
            Some((close, used)) => { out.push_str(&rest[..open]); out.push_str(&after[..close]); rest = &after[used..]; }
            None => { out.push_str(&rest[..=open]); rest = after; }
        }
    }
    out.push_str(rest);
    out
}

fn is_heading(line: &str, heading: &str) -> bool { line.trim().trim_start_matches('\u{feff}') == heading }

// ───────────── what's new after an update ─────────────

/// What an installed update leaves for the next start (`whatsnew.json` in the data folder).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Saved {
    pub version: String,
    pub notes: String,
    pub page_url: String,
}

pub const BETA_WELCOME: &str = "2.0.0-beta.1";
pub const FILE: &str = "whatsnew.json";

/// What to show once after an update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub version: String,
    /// Bounded plain text, never a saved URL or raw Markdown.
    pub items: Vec<String>,
    pub url: String,
}

/// Build the public URL from the configured repository and installed version.
pub fn release_url(repository: &str, version: &str) -> String { format!("https://github.com/{repository}/releases/tag/v{version}") }

/// An earlier numbered beta of this release is an experienced tester, even
/// when the old profile has no tour flag. The update channel alone (also
/// available on 1.7) is not evidence of having used the new interface.
pub fn beta_upgrade(previous: &str, installed: &str) -> bool {
    fn beta(s: &str) -> Option<(u64, u64, u64, u64)> {
        let v = Version::parse(s.strip_prefix('v').unwrap_or(s)).ok()?;
        let serial = v.pre.as_str().strip_prefix("beta.")?.parse::<u64>().ok()?;
        Some((v.major, v.minor, v.patch, serial))
    }
    matches!((beta(previous), beta(installed)),
        (Some((a, b, c, old)), Some((x, y, z, new))) if (a, b, c) == (x, y, z) && old < new)
}

/// At start: `(the notice to show, the version to record as the last one that ran)`.
/// `last_run` empty is a first run (or a config from before this existed): nothing to announce, just
/// record the version. A version that is not newer than the last one (a downgrade) announces nothing.
pub fn decide(last_run: &str, current: &str, saved: Option<&Saved>, language: &str, repository: &str) -> (Option<Notice>, String) {
    if (last_run.is_empty() && current != BETA_WELCOME) || last_run == current { return (None, current.to_string()); }
    let newer = match (Version::parse(last_run.strip_prefix('v').unwrap_or(last_run)), Version::parse(current)) {
        (Ok(a), Ok(b)) => b.cmp_precedence(&a).is_gt(),
        _ => true,
    };
    if !newer { return (None, current.to_string()); }
    (Some(notice(current, saved, language, repository)), current.to_string())
}

/// Also used by the manual entry in System → Updates. Only the installed
/// version determines the link, even if the saved file has been edited.
pub fn notice(current: &str, saved: Option<&Saved>, language: &str, repository: &str) -> Notice {
    let mine = saved.filter(|s| s.version == current);
    Notice {
        version: current.to_string(),
        items: mine.map_or_else(Vec::new, |s| highlights(&s.notes, language)),
        url: release_url(repository, current),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_earlier_beta_of_the_same_release_gets_the_update_tour() {
        let current = "2.0.0-beta.5";
        for last in ["2.0.0-beta.1", "2.0.0-beta.4", "v2.0.0-beta.3", "2.0.0-beta.2+local"] {
            assert!(beta_upgrade(last, current), "{last}");
        }
        for last in ["", "1.7.1", "1.7.1-beta.1", "2.0.0-alpha.3", "2.0.0-beta", "bad-beta.4",
            "2.0.0-beta.3.test", "2.0.0-beta.5", "v2.0.0-beta.5", "2.0.0-beta.10", "2.0.0", "2.1.0-beta.1"] {
            assert!(!beta_upgrade(last, current), "{last}");
        }
        assert!(beta_upgrade("2.0.0-beta.9", "2.0.0-beta.10"));
        assert!(!beta_upgrade(current, "2.0.0"));
        for last in ["v2.0.0-beta.5", "2.0.0-beta.5+local", "v2.0.0-beta.6"] {
            assert!(decide(last, current, None, "en-US", "r/r").0.is_none());
        }
    }

    #[test]
    fn beta_welcomes_new_and_upgrading_users_once() {
        for previous in ["", "1.7.1", "2.0.0-alpha.2"] {
            assert!(decide(previous, BETA_WELCOME, None, "pt-BR", "test").0.is_some());
        }
        assert!(decide(BETA_WELCOME, BETA_WELCOME, None, "pt-BR", "test").0.is_none());
    }

    const BILINGUAL: &str = "## Português (Brasil)\n\n### Novidades\n- **Escolha** do idioma no instalador.\n\n### Arquivos para baixar\n- Instalador\n\n---\n\n## English (US)\n\n### What's new\n- **Language** choice in the installer.\n\n### Downloads\n- Installer";
    const LEGACY_PT: &str = "### Novidades\n- Interface em inglês (Estados Unidos).\n\n## Arquivos para baixar\n- Instalador";
    const ENGLISH_ONLY: &str = "### What's new\n- **Session menu** over the game. (#46)\n\n### Downloads\n- Installer\n\n---\nNotas em português: CHANGELOG.md";
    const WITH_SUMMARIES: &str = "### What's new\n- **Minimize to the system tray:** a new option in Settings. (#150)\n\n---\n\n🇧🇷 Notas em português: [CHANGELOG.md](https://example.com/CHANGELOG.md)\n\n<!-- summary pt-BR: **Minimizar para a bandeja:** traduzida por [u/Skinner99](https://www.reddit.com/user/Skinner99/). (#150) -->";

    #[test]
    fn picks_the_portuguese_and_the_english_sections() {
        assert_eq!(first_line(Some(BILINGUAL), "pt-BR").as_deref(), Some("Escolha do idioma no instalador."));
        assert_eq!(first_line(Some(BILINGUAL), "en-US").as_deref(), Some("Language choice in the installer."));
        // every other language reads the English one
        assert_eq!(first_line(Some(BILINGUAL), "ru-RU").as_deref(), Some("Language choice in the installer."));
    }

    #[test]
    fn handles_crlf() {
        assert_eq!(first_line(Some(&BILINGUAL.replace('\n', "\r\n")), "en-US").as_deref(), Some("Language choice in the installer."));
        assert_eq!(first_line(Some(&WITH_SUMMARIES.replace('\n', "\r\n")), "pt-BR").as_deref(), Some("Minimizar para a bandeja: traduzida por u/Skinner99. (#150)"));
    }

    #[test]
    fn a_body_without_language_headings_is_shown_to_everyone() {
        assert_eq!(first_line(Some(LEGACY_PT), "pt-BR").as_deref(), Some("Interface em inglês (Estados Unidos)."));
        assert_eq!(first_line(Some(LEGACY_PT), "en-US").as_deref(), Some("Interface em inglês (Estados Unidos)."));
        assert_eq!(first_line(Some(ENGLISH_ONLY), "pt-BR").as_deref(), Some("Session menu over the game. (#46)"));
        assert_eq!(first_line(Some(ENGLISH_ONLY), "es-ES").as_deref(), Some("Session menu over the game. (#46)"));
    }

    #[test]
    fn the_hidden_summary_wins_for_its_language_and_the_others_read_english() {
        assert_eq!(first_line(Some(WITH_SUMMARIES), "pt-BR").as_deref(), Some("Minimizar para a bandeja: traduzida por u/Skinner99. (#150)"));
        assert_eq!(first_line(Some(WITH_SUMMARIES), "en-US").as_deref(), Some("Minimize to the system tray: a new option in Settings. (#150)"));
        assert_eq!(first_line(Some(WITH_SUMMARIES), "de-DE").as_deref(), Some("Minimize to the system tray: a new option in Settings. (#150)"));
    }

    #[test]
    fn an_empty_or_unclosed_summary_falls_back_to_the_notes() {
        assert_eq!(first_line(Some("- Item.\n<!-- summary pt-BR:   -->"), "pt-BR").as_deref(), Some("Item."));
        assert_eq!(first_line(Some("- Item.\n<!-- summary pt-BR: sem fim"), "pt-BR").as_deref(), Some("Item."));
    }

    #[test]
    fn the_summaries_stay_after_the_notes_for_older_clients() {
        let first = WITH_SUMMARIES.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#') && *l != "---").unwrap();
        assert!(first.starts_with("- **Minimize"));
    }

    #[test]
    fn an_empty_body_has_no_line() {
        assert_eq!(first_line(Some(""), "pt-BR"), None);
        assert_eq!(first_line(None, "en-US"), None);
        assert_eq!(first_line(Some("   \n  "), "en-US"), None);
    }

    #[test]
    fn a_long_item_is_cut_and_links_become_their_text() {
        let long = format!("- {}", "a".repeat(200));
        let line = first_line(Some(&long), "en-US").unwrap();
        assert_eq!(line.chars().count(), 141);
        assert!(line.ends_with('…'));
        assert_eq!(first_line(Some("- See [the notes](https://x.y/z) now [not a link"), "en-US").as_deref(), Some("See the notes now [not a link"));
    }

    fn saved(version: &str) -> Saved { Saved { version: version.into(), notes: "### What's new\n- **Battery** in the top bar. (#9)\n".into(), page_url: format!("https://github.com/lippdev/consolemode/releases/tag/v{version}") } }

    #[test]
    fn a_first_run_announces_nothing_and_records_the_version() {
        assert_eq!(decide("", "2.0.0-alpha.1", None, "en-US", "lippdev/consolemode"), (None, "2.0.0-alpha.1".into()));
        assert_eq!(decide("2.0.0-alpha.1", "2.0.0-alpha.1", Some(&saved("2.0.0-alpha.1")), "en-US", "lippdev/consolemode").0, None);
    }

    #[test]
    fn an_update_shows_the_first_item_of_its_notes_once() {
        let (notice, record) = decide("2.0.0-alpha.1", "2.0.0-alpha.2", Some(&saved("2.0.0-alpha.2")), "en-US", "lippdev/consolemode");
        let n = notice.unwrap();
        assert_eq!(n.version, "2.0.0-alpha.2");
        assert_eq!(n.items, ["Battery in the top bar. (#9)"]);
        assert_eq!(n.url, "https://github.com/lippdev/consolemode/releases/tag/v2.0.0-alpha.2");
        assert_eq!(record, "2.0.0-alpha.2");
        // alpha.10 is newer than alpha.9 (not a text comparison)
        assert!(decide("2.0.0-alpha.9", "2.0.0-alpha.10", None, "en-US", "r/r").0.is_some());
    }

    #[test]
    fn without_notes_for_this_version_it_names_the_version_and_links_the_release() {
        // installed by hand, or the saved notes are of another version
        for s in [None, Some(saved("2.0.0-alpha.9"))] {
            let n = decide("2.0.0-alpha.1", "2.0.0-alpha.2", s.as_ref(), "pt-BR", "lippdev/consolemode").0.unwrap();
            assert!(n.items.is_empty());
            assert_eq!(n.url, "https://github.com/lippdev/consolemode/releases/tag/v2.0.0-alpha.2");
        }
        // a link that is not https is not followed
        let mut s = saved("2.0.0-alpha.2");
        s.page_url = "https://example.com/unrelated".into();
        assert_eq!(decide("2.0.0-alpha.1", "2.0.0-alpha.2", Some(&s), "pt-BR", "r/r").0.unwrap().url, release_url("r/r", "2.0.0-alpha.2"));
        s.page_url = "file:///C:/x".into();
        assert!(decide("2.0.0-alpha.1", "2.0.0-alpha.2", Some(&s), "pt-BR", "r/r").0.unwrap().url.starts_with("https://github.com/r/r/"));
    }

    #[test]
    fn a_downgrade_announces_nothing() {
        let (notice, record) = decide("2.0.0-alpha.5", "2.0.0-alpha.2", None, "pt-BR", "r/r");
        assert_eq!((notice, record.as_str()), (None, "2.0.0-alpha.2"));
    }

    #[test]
    fn multiple_changes_stop_at_the_assets_in_the_right_language() {
        let body = BILINGUAL.replace("### Downloads", "- Added a `TV` option.\n* Fixed [audio](https://example.org/audio).\n### Downloads");
        assert_eq!(highlights(&body, "ja-JP"), ["Language choice in the installer.", "Added a TV option.", "Fixed audio."]);
        assert_eq!(highlights(&body, "pt-BR"), ["Escolha do idioma no instalador."]);
        assert_eq!(highlights("### What's new\n- One\n- One\n- Two\n---\n- Installer", "en-US"), ["One", "Two"]);
        let raw = (0..30).map(|i| format!("- Fix {i}\n")).collect::<String>();
        assert_eq!(highlights(&raw, "en-US").len(), 12);
    }

    #[test]
    fn full_translation_wins_and_a_single_language_heading_is_still_readable() {
        let full = "## Português (Brasil)\n- Um\n- Dois\n<!-- summary pt-BR: Só um -->\n<!-- summary ja-JP: 日本語 -->";
        assert_eq!(highlights(full, "pt-BR"), ["Um", "Dois"]);
        assert_eq!(highlights(full, "ja-JP"), ["日本語"]);
        assert_eq!(highlights(full, "en-US"), ["Um", "Dois"]);
        assert_eq!(highlights("## English (US)\n- First\n<!-- internal\n- Hidden\n-->\n- Second", "pt-BR"), ["First", "Second"]);
    }

    #[test]
    fn manual_upgrades_never_show_the_unreleased_section_or_another_versions_notes() {
        let log = "## [Unreleased]\r\n- Later\r\n## [2.0.0-beta.50]\n- Not yet\n## [2.0.0-beta.5] - 2026-12-30\r\n### Added\r\n- Languages\r\n## [1.7.1]\n- Legacy";
        assert_eq!(version_section(log, "2.0.0-beta.5"), Some("### Added\r\n- Languages"));
        assert_eq!(version_section(log, "2.0.0"), None);
        assert_eq!(version_section(log, "1.7.1"), Some("- Legacy"));
    }

    #[test]
    fn the_saved_notes_round_trip() {
        let s = saved("2.0.0-alpha.2");
        assert_eq!(serde_json::from_str::<Saved>(&serde_json::to_string(&s).unwrap()).unwrap(), s);
        assert_eq!(serde_json::from_str::<Saved>("{}").unwrap(), Saved::default());
    }
}
