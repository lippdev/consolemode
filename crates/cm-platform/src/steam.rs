//! The user's Steam library, read from files Steam already keeps on this PC: install folders
//! (libraryfolders.vdf), each game's manifest (name, last played) and the art in Steam's own cache.
//! Nothing is downloaded or copied.

use std::{fs, path::{Path, PathBuf}};

#[derive(Clone, Debug)]
pub struct Game {
    pub app_id: u32,
    pub name: String,
    /// Unix seconds; 0 when never played.
    pub last_played: u64,
    pub hero: Option<PathBuf>,
    pub hero_blur: Option<PathBuf>,
    pub logo: Option<PathBuf>,
    pub cover: Option<PathBuf>,
}

/// Windows uses the registry and default path. Linux selects the client and
/// its library together so a Flatpak never dispatches via a stale native install.
pub fn steam_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use winreg::{RegKey, enums::HKEY_CURRENT_USER};
        if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam") {
            if let Ok(p) = key.get_value::<String, _>("SteamPath") {
                let p = PathBuf::from(p.replace('/', "\\"));
                if p.exists() { return Some(p); }
            }
        }
        let d = PathBuf::from(r"C:\Program Files (x86)\Steam");
        d.exists().then_some(d)
    }
    #[cfg(target_os = "linux")]
    { cm_linux::launcher::steam_dir() }
    #[cfg(not(any(windows, target_os = "linux")))]
    { None }
}

/// Installed games, most recently played first. Linux can use text cards while
/// Steam is still downloading artwork on a fresh installation.
pub fn recent_games(steam: &Path, limit: usize) -> Vec<Game> {
    if limit == 0 { return Vec::new(); }
    let cache = steam.join("appcache").join("librarycache");
    // only games: Steam also installs tools and apps (Wallpaper Engine, Lossless Scaling, redistributables)
    let types = fs::read(steam.join("appcache").join("appinfo.vdf")).map(|b| crate::appinfo::app_types(&b)).unwrap_or_default();
    #[cfg(not(target_os = "linux"))]
    let is_game = |id: u32, _: &str| types.is_empty() || types.get(&id).is_some_and(|t| t == "game");
    #[cfg(target_os = "linux")]
    let is_game = |id: u32, name: &str| types.get(&id).map_or_else(|| !runtime(name), |t| t == "game");
    let mut games: Vec<Game> = library_folders(steam)
        .into_iter()
        .flat_map(|lib| fs::read_dir(lib.join("steamapps")).into_iter().flatten().flatten())
        .filter(|e| e.file_name().to_string_lossy().starts_with("appmanifest_"))
        .filter_map(read_manifest)
        .filter(|(app_id, name, _)| is_game(*app_id, name))
        .filter_map(|(app_id, name, last_played)| {
            let art = Art::find(&cache.join(app_id.to_string()));
            #[cfg(not(target_os = "linux"))]
            art.hero.as_ref()?;
            Some(Game { app_id, name: clean_name(&name), last_played, hero: art.hero, hero_blur: art.hero_blur, logo: art.logo, cover: art.cover })
        })
        .collect();
    games.sort_by(|a, b| b.last_played.cmp(&a.last_played));
    #[cfg(not(target_os = "linux"))]
    games.dedup_by_key(|g| g.app_id);
    #[cfg(target_os = "linux")]
    {
        // A migrated game can have manifests in two libraries with different timestamps.
        let mut seen = std::collections::HashSet::new();
        games.retain(|g| seen.insert(g.app_id));
    }
    games.truncate(limit);
    games
}

fn read_manifest(entry: fs::DirEntry) -> Option<(u32, String, u64)> {
    // Steam leaves backups and partial writes next to game manifests. Never
    // present these as installed games, or block the library scan on a pipe.
    #[cfg(target_os = "linux")]
    let expected = {
        let name = entry.file_name();
        let id = name.to_str()?.strip_prefix("appmanifest_")?.strip_suffix(".acf")?;
        if !entry.file_type().ok()?.is_file() || !id.bytes().all(|b| b.is_ascii_digit()) { return None; }
        id.parse::<u32>().ok()?
    };
    let manifest = parse_manifest(&fs::read_to_string(entry.path()).ok()?)?;
    #[cfg(target_os = "linux")]
    if expected == 0 || manifest.0 != expected { return None; }
    Some(manifest)
}

fn library_folders(steam: &Path) -> Vec<PathBuf> {
    #[cfg(target_os = "linux")]
    let mut out = vec![steam.canonicalize().unwrap_or_else(|_| steam.to_owned())];
    #[cfg(not(target_os = "linux"))]
    let mut out = vec![steam.to_path_buf()];
    if let Ok(vdf) = fs::read_to_string(steam.join("steamapps").join("libraryfolders.vdf")) {
        for line in vdf.lines() {
            if let Some(v) = vdf_value(line, "path") {
                let p = PathBuf::from(v.replace("\\\\", "\\"));
                #[cfg(target_os = "linux")]
                let p = {
                    if !p.is_absolute() { continue; }
                    let Ok(dir) = p.canonicalize() else { continue };
                    dir
                };
                if !out.contains(&p) { out.push(p); }
            }
        }
    }
    out
}

/// Fallback only for games missing from Steam's local appinfo metadata.
#[cfg(target_os = "linux")]
fn runtime(name: &str) -> bool {
    name.starts_with("Steam Linux Runtime") || name.starts_with("Steamworks Common Redistributables")
        || name.starts_with("Proton - ") || name.starts_with("Proton Experimental")
        || name.starts_with("Proton Hotfix") || name.starts_with("Proton EasyAntiCheat Runtime")
        || name.starts_with("Proton BattlEye Runtime")
        || name.strip_prefix("Proton ").is_some_and(|version| version.starts_with(|c: char| c.is_ascii_digit()))
}

/// `"key"   "value"` → value.
fn vdf_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let mut parts = line.trim().split('"').filter(|s| !s.trim().is_empty());
    (parts.next()? == key).then(|| parts.next()).flatten()
}

fn parse_manifest(text: &str) -> Option<(u32, String, u64)> {
    let (mut id, mut name, mut last) = (None, None, 0);
    for line in text.lines() {
        #[cfg(target_os = "linux")]
        if let Some(flags) = vdf_value(line, "StateFlags") {
            // FullyInstalled can be combined with UpdateRequired and other flags.
            if flags.parse::<u32>().ok()? & 4 == 0 { return None; }
        }
        if id.is_none() { if let Some(v) = vdf_value(line, "appid") { id = v.parse().ok(); } }
        if name.is_none() { if let Some(v) = vdf_value(line, "name") { name = Some(v.to_string()); } }
        if let Some(v) = vdf_value(line, "LastPlayed") { last = v.parse().unwrap_or(0); }
    }
    Some((id?, name?, last))
}

fn clean_name(n: &str) -> String { n.replace(['™', '®'], "").trim().to_string() }

#[derive(Default)]
struct Art { hero: Option<PathBuf>, hero_blur: Option<PathBuf>, logo: Option<PathBuf>, cover: Option<PathBuf> }

impl Art {
    /// Steam keeps art either right in the app's folder or in hashed subfolders.
    fn find(dir: &Path) -> Art {
        let mut art = Art::default();
        let mut visit = |p: PathBuf| {
            let slot = match p.file_name().and_then(|n| n.to_str()) {
                Some("library_hero.jpg") => &mut art.hero,
                Some("library_hero_blur.jpg") => &mut art.hero_blur,
                Some("logo.png") => &mut art.logo,
                Some("library_600x900.jpg") | Some("library_capsule.jpg") => &mut art.cover,
                _ => return,
            };
            if slot.is_none() { *slot = Some(p); }
        };
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { for f in fs::read_dir(&p).into_iter().flatten().flatten() { visit(f.path()); } } else { visit(p); }
        }
        art
    }
}

/// "hoje", "ontem", "há 15 dias", "há 2 meses".
pub fn ago_pt(last_played: u64, now: u64) -> String {
    if last_played == 0 { return "nunca".into(); }
    let d = now.saturating_sub(last_played) / 86_400;
    match d { 0 => "hoje".into(), 1 => "ontem".into(), 2..=30 => format!("há {d} dias"), _ => { let m = (d + 15) / 30; if m == 1 { "há 1 mês".into() } else { format!("há {m} meses") } } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest() {
        let t = "\"AppState\"\n{\n\t\"appid\"\t\t\"814380\"\n\t\"name\"\t\t\"Sekiro™: Shadows Die Twice\"\n\t\"LastPlayed\"\t\t\"1792885204\"\n}";
        let (id, name, last) = parse_manifest(t).unwrap();
        assert_eq!((id, clean_name(&name).as_str(), last), (814380, "Sekiro: Shadows Die Twice", 1792885204));
    }
    #[test]
    fn ago() {
        assert_eq!(ago_pt(1000, 1000), "hoje");
        assert_eq!(ago_pt(0, 1000), "nunca");
        assert_eq!(ago_pt(0 + 1, 15 * 86_400 + 1), "há 15 dias");
        assert_eq!(ago_pt(1, 60 * 86_400), "há 2 meses");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_finds_external_libraries_cold_art_and_one_copy_of_each_game() {
        let root = std::env::temp_dir().join(format!("cm-steam-linux-{}", std::process::id()));
        let home = root.join("Steam");
        let external = root.join("Other drive");
        let apps = home.join("steamapps");
        let extra = external.join("steamapps");
        fs::create_dir_all(&apps).unwrap();
        fs::create_dir_all(&extra).unwrap();
        fs::write(apps.join("libraryfolders.vdf"), format!("\"path\"\t\"{}\"\n\"path\"\t\"{}\"\n", home.display(), external.display())).unwrap();
        let game = |dir: &Path, id: u32, name: &str, last: u32, flags: u32| {
            fs::write(dir.join(format!("appmanifest_{id}.acf")),
                format!("\"appid\" \"{id}\"\n\"name\" \"{name}\"\n\"LastPlayed\" \"{last}\"\n\"StateFlags\" \"{flags}\"\n")).unwrap();
        };
        game(&apps, 10, "Old copy", 10, 4);
        game(&extra, 10, "Most recent", 100, 6);
        game(&apps, 20, "Installed without art", 50, 4);
        game(&apps, 30, "Steam Linux Runtime 3.0 (sniper)", 200, 4);
        game(&apps, 40, "Proton 9.0", 200, 4);
        game(&apps, 50, "Incomplete", 300, 2);
        for name in ["appmanifest_60.acf.bak", "appmanifest_60.acf.tmp", "appmanifest_70.acf"] {
            fs::write(apps.join(name), "\"appid\" \"60\"\n\"name\" \"Backup\"\n").unwrap();
        }
        game(&apps, 0, "Invalid game", 400, 4);
        let art = home.join("appcache/librarycache/10/hash");
        fs::create_dir_all(&art).unwrap();
        fs::write(art.join("library_hero.jpg"), b"image").unwrap();
        let games = recent_games(&home, 10);
        assert_eq!(games.iter().map(|g| g.app_id).collect::<Vec<_>>(), [10, 20]);
        assert_eq!(games[0].name, "Most recent");
        assert_eq!(games[0].hero, Some(art.join("library_hero.jpg")));
        assert!(games[1].hero.is_none());
        assert_eq!(recent_games(&home, 1).len(), 1);
        let _ = fs::remove_dir_all(root);
    }
}
