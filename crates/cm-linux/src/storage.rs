//! XDG preferences and durable state. A user can recover a session even if the
//! configuration file has become unreadable in the meantime.
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    env,
    fs::{self, DirBuilder, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::{
        fs::{DirBuilderExt, FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt},
        net::UnixDatagram,
    },
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Empty leaves the compositor in charge. Never infer an exclusive screen.
    pub display: String,
    pub exclusive: bool,
    /// A mode advertised by that connector, never a raw compositor command.
    pub mode: String,
    /// The persistent sink name, never the transient PipeWire node ID.
    pub sink: String,
}

#[derive(Clone, Debug)]
pub struct Paths {
    pub config: PathBuf,
    pub state: PathBuf,
    pub(crate) socket: PathBuf,
}

fn absolute(var: &str) -> Option<PathBuf> {
    env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute())
}

impl Paths {
    pub fn discover() -> io::Result<Self> {
        let home = absolute("HOME");
        let base = |name, fallback: &str| {
            absolute(name)
                .or_else(|| home.as_ref().map(|p| p.join(fallback)))
                .ok_or_else(|| io::Error::other("Missing HOME and XDG directory"))
        };
        let state = base("XDG_STATE_HOME", ".local/state")?.join("consolemode");
        let runtime = absolute("XDG_RUNTIME_DIR").map(|p| p.join("consolemode")).unwrap_or_else(|| state.clone());
        Ok(Self {
            config: base("XDG_CONFIG_HOME", ".config")?.join("consolemode/settings.json"),
            state,
            socket: runtime.join("session.sock"),
        })
    }

    pub fn load(&self) -> io::Result<Settings> {
        Ok(read_json(&self.config)?.unwrap_or_default())
    }

    pub fn save(&self, settings: &Settings) -> io::Result<()> {
        if settings.exclusive && settings.display.is_empty() || !settings.mode.is_empty() && !settings.exclusive {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Exclusive mode needs a display"));
        }
        let _lock = self.lock()?;
        let mut value: Value = read_json(&self.config)?.unwrap_or_else(|| serde_json::json!({}));
        let _: Settings = serde_json::from_value(value.clone())?;
        let fields = value.as_object_mut().ok_or_else(|| io::Error::other("Expected a settings object"))?;
        if let Value::Object(new) = serde_json::to_value(settings)? {
            fields.extend(new);
        }
        write_json(&self.config, &value)
    }

    pub(crate) fn journal(&self) -> PathBuf {
        self.state.join("session.json")
    }

    pub fn recovery_pending(&self) -> bool {
        self.journal().try_exists().unwrap_or(true)
    }

    pub(crate) fn lock(&self) -> io::Result<[File; 2]> {
        // XDG state and runtime directories can be overridden independently.
        // Serialize writers of either the same journal or the same control socket.
        let runtime = self.socket.parent().ok_or_else(|| io::Error::other("Missing socket directory"))?;
        Ok([lock_file(&self.state, "session.lock")?, lock_file(runtime, "control.lock")?])
    }

    pub(crate) fn listen(&self) -> io::Result<Control> {
        let path = &self.socket;
        // Both locks are held until after Control drops. Remove only an orphaned socket.
        match fs::symlink_metadata(path) {
            Ok(m) if m.file_type().is_socket() => fs::remove_file(path)?,
            Ok(_) => return Err(io::Error::new(io::ErrorKind::AlreadyExists, "Unexpected control file")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let socket = UnixDatagram::bind(path)?;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
        socket.set_nonblocking(true)?;
        Ok(Control { socket, path: path.clone() })
    }
}

pub(crate) struct Control {
    pub socket: UnixDatagram,
    path: PathBuf,
}

impl Drop for Control {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn lock_file(directory: &Path, name: &str) -> io::Result<File> {
    private_dir(directory)?;
    // An advisory lock dies with the process, including on SIGKILL. The inode stays put.
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(directory.join(name))?;
    if !lock.metadata()?.is_file() {
        return Err(io::Error::other("Expected a regular lock file"));
    }
    lock.try_lock().map_err(io::Error::from)?;
    Ok(lock)
}

fn private_dir(path: &Path) -> io::Result<()> {
    DirBuilder::new().recursive(true).mode(0o700).create(path)?;
    let meta = fs::symlink_metadata(path)?;
    // SAFETY: geteuid has no arguments or preconditions.
    if !meta.is_dir() || meta.uid() != unsafe { libc::geteuid() } || meta.mode() & 0o022 != 0 {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Unsafe state directory"));
    }
    Ok(())
}

pub(crate) fn read_json<T: DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    let file = match OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("Expected a regular file"));
    }
    let mut bytes = Vec::new();
    file.take((1 << 20) + 1).read_to_end(&mut bytes)?;
    if bytes.len() > 1 << 20 {
        return Err(io::Error::other("File too large"));
    }
    Ok(Some(serde_json::from_slice(&bytes)?))
}

pub(crate) fn write_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let directory = path.parent().ok_or_else(|| io::Error::other("Missing parent directory"))?;
    private_dir(directory)?;
    let bytes = serde_json::to_vec_pretty(value)?;
    if bytes.len() > 1 << 20 {
        return Err(io::Error::other("File too large"));
    }
    // An abrupt shutdown can leave a temporary file from a recycled PID.
    // Never truncate or remove a file that was not created by this writer.
    let mut attempt = 0;
    let (tmp, mut out) = loop {
        let tmp = path.with_extension(format!("tmp-{}-{attempt}", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).mode(0o600).open(&tmp) {
            Ok(out) => break (tmp, out),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && attempt < 32 => attempt += 1,
            Err(e) => return Err(e),
        }
    };
    let result = (|| {
        out.write_all(&bytes)?;
        out.sync_all()?;
        fs::rename(&tmp, path)?;
        File::open(directory)?.sync_all()
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_different_profile_cannot_take_over_a_live_control_socket() {
        let root = std::env::temp_dir().join(format!("cm-linux-control-{}", std::process::id()));
        let first = Paths { config: root.join("prefs"), state: root.join("one"), socket: root.join("run/cmd") };
        let second = Paths { state: root.join("two"), ..first.clone() };
        let other_socket = Paths { socket: root.join("elsewhere/cmd"), ..first.clone() };
        let guard = first.lock().unwrap();
        let control = first.listen().unwrap();
        assert_eq!(second.lock().unwrap_err().kind(), io::ErrorKind::WouldBlock);
        assert_eq!(other_socket.lock().unwrap_err().kind(), io::ErrorKind::WouldBlock);
        let mut message = [0];
        UnixDatagram::unbound().unwrap().send_to(b"s", &second.socket).unwrap();
        assert_eq!(control.socket.recv(&mut message).unwrap(), 1);
        assert_eq!(message, *b"s");
        drop(control);
        drop(guard);
        let _guard = second.lock().unwrap();
        drop(second.listen().unwrap());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn preserves_unknown_options_and_refuses_a_corrupt_profile_or_second_writer() {
        let root = std::env::temp_dir().join(format!("cm-linux-prefs-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let paths = Paths { config: root.join("settings.json"), state: root.join("state"), socket: root.join("cmd") };
        assert_eq!(paths.load().unwrap(), Settings::default());
        let mut cfg =
            Settings { display: "DP-1".into(), exclusive: true, sink: "usb".into(), mode: "3840x2160@120".into() };
        let orphan = paths.config.with_extension(format!("tmp-{}-0", std::process::id()));
        fs::write(&orphan, b"unfinished").unwrap();
        fs::write(&paths.config, br#"{"future":123}"#).unwrap();
        paths.save(&cfg).unwrap();
        assert_eq!(paths.load().unwrap(), cfg);
        assert_eq!(fs::read(orphan).unwrap(), b"unfinished");
        cfg.exclusive = false;
        assert!(paths.save(&cfg).is_err());
        cfg.exclusive = true;
        assert_eq!(read_json::<Value>(&paths.config).unwrap().unwrap()["future"], 123);
        let lock = paths.lock().unwrap();
        assert!(paths.lock().is_err());
        assert!(paths.save(&cfg).is_err());
        drop(lock);
        fs::write(&paths.config, b"{bad").unwrap();
        assert!(paths.save(&cfg).is_err());
        assert_eq!(fs::read(&paths.config).unwrap(), b"{bad");
        cfg.display.clear();
        assert!(paths.save(&cfg).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
