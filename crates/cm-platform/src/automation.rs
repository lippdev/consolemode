//! Local, explicitly configured session actions. The control pipe never accepts a target.
use crate::{http, secret};
use std::{
    os::windows::process::CommandExt,
    path::{Component, Path, Prefix},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use url::Url;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    Start,
    Stop,
}

impl Trigger {
    fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Stop => "stop",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Protected,
    Missing,
    Launch,
    Script,
    Timeout,
    Webhook,
}

enum Target<'a> {
    Webhook(Url),
    File(&'a Path, String),
}

fn parse(value: &str) -> Result<Target<'_>, Error> {
    if value.is_empty() || value.len() > 8192 || value.chars().any(char::is_control) {
        return Err(Error::Invalid);
    }
    if let Some((scheme, _)) = value.split_once("://")
        && matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https")
    {
        let url = Url::parse(value).map_err(|_| Error::Invalid)?;
        if !url.has_host()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
            || url.port() == Some(0)
            || value.contains(['\\', ' ', '"'])
        {
            return Err(Error::Invalid);
        }
        return Ok(Target::Webhook(url));
    }
    let path = Path::new(value);
    // Drive-qualified files only. Never treat a setting as shell text or a list of arguments.
    let disk = matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)));
    if !disk || !path.is_absolute() || value[2..].contains([':', '"', '<', '>', '|', '*', '?', '&'])
    {
        return Err(Error::Invalid);
    }
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "exe" | "ps1" => {}
        "cmd" | "bat" if !value.contains(['%', '!', '^', '(', ')']) => {}
        _ => return Err(Error::Invalid),
    }
    Ok(Target::File(path, ext))
}

/// Paths and URLs may contain secrets. Bind both to the account that configured them.
pub fn store(text: &str) -> Result<String, Error> {
    let value = text.trim();
    let value = value
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(value);
    if value.is_empty() {
        return Ok(String::new());
    }
    parse(value)?;
    secret::protect(value.as_bytes()).map_err(|_| Error::Protected)
}

pub fn read(stored: &str) -> Result<String, Error> {
    if stored.is_empty() {
        return Ok(String::new());
    }
    secret::unprotect(stored)
        .and_then(|s| String::from_utf8(s).ok())
        .ok_or(Error::Protected)
}

pub fn execute(stored: &str, trigger: Trigger) -> Result<(), Error> {
    let value = read(stored)?;
    match parse(&value)? {
        Target::Webhook(url) => {
            let body = format!(r#"{{"event":"{}"}}"#, trigger.name());
            http::post_webhook(&url, body.as_bytes()).map_err(|_| Error::Webhook)
        }
        Target::File(path, ext) => {
            if !path.is_file() {
                return Err(Error::Missing);
            }
            let mut command = if ext == "ps1" {
                let root = std::env::var_os("SystemRoot").ok_or(Error::Launch)?;
                let mut cmd = Command::new(
                    Path::new(&root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
                );
                cmd.args(["-NoProfile", "-NonInteractive", "-File"])
                    .arg(path);
                cmd
            } else {
                Command::new(path)
            };
            command
                .current_dir(path.parent().ok_or(Error::Invalid)?)
                .env("CONSOLEMODE_EVENT", trigger.name())
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(windows::Win32::System::Threading::CREATE_NO_WINDOW.0);
            let mut child = command.spawn().map_err(|_| Error::Launch)?;
            // Applications may intentionally stay open. Scripts must finish in a bounded time.
            if ext == "exe" {
                return Ok(());
            }
            let deadline = Instant::now() + Duration::from_secs(10);
            loop {
                if let Some(status) = child.try_wait().map_err(|_| Error::Script)? {
                    return if status.success() {
                        Ok(())
                    } else {
                        Err(Error::Script)
                    };
                }
                if Instant::now() >= deadline {
                    if child.kill().is_ok() {
                        let _ = child.wait();
                    }
                    return Err(Error::Timeout);
                }
                std::thread::sleep(Duration::from_millis(40));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        io::{Read, Write},
        net::TcpListener,
    };

    #[test]
    fn settings_reject_shell_text_remote_paths_bad_urls_and_plaintext() {
        for value in [
            "ftp://lan/x",
            "http://user:pw@lan/foo",
            "https://lan/#secret",
            "http://lan/x\r\nx: y",
            "cmd /c exit",
            "test.exe",
            r"\\lan\share\x.cmd",
            r"C:\demo.cmd & next.exe",
            r"C:\%test%.bat",
            r"C:\bad.txt",
        ] {
            assert_eq!(store(value), Err(Error::Invalid), "{value}");
        }
        assert_eq!(read("http://lan/secret"), Err(Error::Protected));
        assert_eq!(store("  ").unwrap(), "");
        let value = r"C:\My files\TV.ps1";
        assert_eq!(
            read(&store(&format!(" \"{value}\" ")).unwrap()).unwrap(),
            value
        );
    }

    #[test]
    fn local_webhook_posts_once_with_event_and_rejects_redirects_and_http_errors() {
        for (status, event) in [
            (204, Trigger::Start),
            (200, Trigger::Stop),
            (302, Trigger::Start),
            (500, Trigger::Stop),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let stored = store(&format!("http://{addr}/api/webhook/secret?x=1")).unwrap();
            assert!(!stored.contains("secret"));
            listener.set_nonblocking(true).unwrap();
            let server = std::thread::spawn(move || {
                let deadline = Instant::now() + Duration::from_secs(6);
                let mut stream = loop {
                    if let Ok((s, _)) = listener.accept() {
                        break s;
                    }
                    assert!(Instant::now() < deadline, "no webhook");
                    std::thread::sleep(Duration::from_millis(10));
                };
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut request = Vec::new();
                while !request.ends_with(b"}") {
                    let mut buf = [0u8; 512];
                    let n = stream.read(&mut buf).unwrap();
                    assert!(n > 0 && request.len() < 8192);
                    request.extend_from_slice(&buf[..n]);
                }
                let text = String::from_utf8(request).unwrap();
                assert!(text.starts_with("POST /api/webhook/secret?x=1 HTTP/1.1\r\n"));
                assert!(
                    text.to_lowercase()
                        .contains("content-type: application/json")
                );
                assert!(text.ends_with(&format!("\r\n\r\n{{\"event\":\"{}\"}}", event.name())));
                write!(stream, "HTTP/1.1 {status} Test\r\nLocation: http://{addr}/redirect\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
                listener
            });
            let result = execute(&stored, event);
            let listener = server.join().unwrap();
            assert_eq!(
                result,
                if status < 300 {
                    Ok(())
                } else {
                    Err(Error::Webhook)
                }
            );
            assert!(
                listener.accept().is_err(),
                "a second connection would repeat the action"
            );
        }
    }

    #[test]
    fn batch_with_spaces_runs_in_its_folder_and_reports_failure() {
        let dir = std::env::temp_dir().join(format!("cm automation {}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("example action.cmd");
        fs::write(
            &file,
            "@echo off\r\necho %CONSOLEMODE_EVENT%>>events.txt\r\nexit /b 0\r\n",
        )
        .unwrap();
        let stored = store(file.to_str().unwrap()).unwrap();
        execute(&stored, Trigger::Start).unwrap();
        execute(&stored, Trigger::Stop).unwrap();
        assert_eq!(
            fs::read_to_string(dir.join("events.txt"))
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            ["start", "stop"]
        );
        fs::write(&file, "@exit /b 1\r\n").unwrap();
        assert_eq!(execute(&stored, Trigger::Start), Err(Error::Script));
        fs::remove_file(&file).unwrap();
        assert_eq!(execute(&stored, Trigger::Start), Err(Error::Missing));
        fs::remove_dir_all(dir).unwrap();
    }
}
