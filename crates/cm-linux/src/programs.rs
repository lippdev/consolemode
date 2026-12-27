//! A list of explicit user choices, separate from session settings. Never launch
//! while scanning or importing. A missing drive must not break other launchers.
use serde::{Deserialize, Serialize};
use std::{
    io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

use crate::storage::{Paths, read_json, write_json};

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Programs {
    paths: Vec<PathBuf>,
}

fn valid_path(path: &Path) -> bool {
    path.is_absolute() && path.file_name().is_some() && path.to_str().is_some_and(|s| !s.chars().any(char::is_control))
}

pub(crate) fn executable(path: &Path) -> bool {
    valid_path(path) && path.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

impl Paths {
    fn programs_file(&self) -> PathBuf {
        self.config.with_file_name("applications.json")
    }

    pub fn programs(&self) -> io::Result<Vec<PathBuf>> {
        let entries = read_json::<Programs>(&self.programs_file())?.unwrap_or_default().paths;
        if entries.len() > 128 || entries.iter().any(|p| !valid_path(p)) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid launcher list"));
        }
        Ok(entries)
    }

    pub fn add_program(&self, path: PathBuf) -> io::Result<()> {
        if !executable(&path) || path.extension().is_some_and(|s| s.eq_ignore_ascii_case("desktop")) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Choose an executable file"));
        }
        let _lock = self.lock()?;
        let mut paths = self.programs()?;
        if paths.contains(&path) {
            return Ok(());
        }
        if paths.len() == 128 {
            return Err(io::Error::other("Launcher limit reached"));
        }
        paths.push(path);
        write_json(&self.programs_file(), &Programs { paths })
    }

    pub fn remove_program(&self, path: &Path) -> io::Result<()> {
        // Never follow or unlink the target. The file may already be offline.
        let _lock = self.lock()?;
        let mut paths = self.programs()?;
        let original = paths.len();
        paths.retain(|p| p != path);
        if paths.len() == original {
            return Err(io::ErrorKind::NotFound.into());
        }
        write_json(&self.programs_file(), &Programs { paths })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn program_edits_keep_files_and_unreadable_lists_intact() {
        let root = std::env::temp_dir().join(format!("cm-linux-programs-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let paths = Paths { config: root.join("settings.json"), state: root.join("state"), socket: root.join("cmd") };
        let app = root.join("My App.AppImage");
        fs::write(&app, b"test").unwrap();
        fs::set_permissions(&app, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(paths.add_program(app.clone()).is_err());
        assert!(paths.add_program(root.clone()).is_err());
        fs::set_permissions(&app, fs::Permissions::from_mode(0o700)).unwrap();
        paths.add_program(app.clone()).unwrap();
        paths.add_program(app.clone()).unwrap();
        assert_eq!(paths.programs().unwrap().as_slice(), std::slice::from_ref(&app));
        paths.remove_program(&app).unwrap();
        assert!(paths.programs().unwrap().is_empty());
        assert_eq!(fs::read(&app).unwrap(), b"test");
        paths.add_program(app.clone()).unwrap();
        fs::remove_file(&app).unwrap();
        paths.remove_program(&app).unwrap();
        let corrupt = br#"{"paths":[],"newer":1}"#;
        fs::write(paths.programs_file(), corrupt).unwrap();
        assert!(paths.add_program("/usr/bin/true".into()).is_err());
        assert_eq!(fs::read(paths.programs_file()).unwrap(), corrupt);
        assert!(!paths.config.exists());
        fs::remove_dir_all(root).unwrap();
    }
}
