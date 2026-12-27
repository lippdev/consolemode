//! Small, bounded queries to the current user's desktop services. No shell interpolation.
use std::{
    io::{self, Read},
    os::{fd::AsRawFd, unix::process::CommandExt},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub(crate) fn run(program: &str, args: &[String]) -> Result<String, String> {
    run_with_timeout(program, args, Duration::from_secs(8))
}

pub(crate) fn nonblocking(pipe: &impl AsRawFd) -> io::Result<()> {
    let fd = pipe.as_raw_fd();
    // SAFETY: the pipe is borrowed for the duration of the call. We own the read end.
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFL);
        if flags == -1 || libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) == -1 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

fn drain(pipe: &mut impl Read, data: &mut Vec<u8>, limit: usize) -> Result<(), String> {
    let mut chunk = [0; 16384];
    loop {
        match pipe.read(&mut chunk) {
            Ok(0) => return Ok(()),
            Ok(n) if data.len() + n <= limit => data.extend_from_slice(&chunk[..n]),
            Ok(_) => return Err("command output exceeded its limit".into()),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(()),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
}

fn run_with_timeout(program: &str, args: &[String], limit: Duration) -> Result<String, String> {
    let mut cmd = Command::new(program);
    cmd.args(args).env("LC_ALL", "C").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let parent = std::process::id();
    // Do not leave a delayed configuration helper behind the recovery guard.
    // This applies only to these bounded device commands, never to games or Steam.
    // SAFETY: the fork child only makes direct Linux calls and constructs raw OS
    // errors. Checking getppid closes the race between fork and prctl.
    unsafe {
        cmd.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) != 0 {
                return Err(io::Error::last_os_error());
            }
            if libc::getppid() as u32 != parent {
                return Err(io::Error::from_raw_os_error(libc::ESRCH));
            }
            Ok(())
        });
    }
    let mut child = cmd.spawn().map_err(|e| format!("{program}: {e}"))?;
    let mut out = child.stdout.take().expect("piped stdout");
    let mut err = child.stderr.take().expect("piped stderr");
    let deadline = Instant::now() + limit;
    let result = (|| {
        nonblocking(&out).and_then(|_| nonblocking(&err)).map_err(|e| e.to_string())?;
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        loop {
            let status = child.try_wait().map_err(|e| e.to_string())?;
            drain(&mut out, &mut stdout, 16 << 20)?;
            drain(&mut err, &mut stderr, 64 << 10)?;
            if let Some(status) = status {
                if !status.success() {
                    return Err(format!("{status}: {}", String::from_utf8_lossy(&stderr).trim()));
                }
                return String::from_utf8(stdout).map_err(|e| e.to_string());
            }
            if Instant::now() >= deadline {
                return Err("command timed out".to_string());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result.map_err(|e| format!("{program}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_wait_and_interprets_no_metacharacters() {
        let args = ["%s".to_owned(), "value with spaces; $HOME".to_owned()];
        assert_eq!(run("/usr/bin/printf", &args).unwrap(), args[1]);
        assert!(run("/usr/bin/false", &[]).is_err());
        assert!(
            run_with_timeout("/usr/bin/sleep", &["60".into()], Duration::from_millis(50))
                .unwrap_err()
                .contains("timed out")
        );
    }

    #[test]
    fn accepts_exact_size_and_fails_closed_on_excess() {
        let mut data = Vec::new();
        drain(&mut &b"abc"[..], &mut data, 3).unwrap();
        assert!(drain(&mut &b"d"[..], &mut data, 3).is_err());
    }
}
