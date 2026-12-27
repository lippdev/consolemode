//! Windows activates this packaged entry point to open the desktop Alpha as its Home.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
use std::{
    io,
    os::windows::process::CommandExt,
    process::{Command, ExitCode},
};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
fn open_home() -> io::Result<()> {
    let desktop = std::env::current_exe()?.with_file_name("ConsoleMode2.exe");
    let desktop = if desktop.exists() { desktop } else { desktop.with_file_name("ConsoleMode.exe") };
    Command::new(desktop)
        .arg("--gaming-home")
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    Ok(())
}

#[cfg(windows)]
fn main() -> ExitCode {
    if open_home().is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

// This optional helper is never shipped on Linux, including builds with all features.
#[cfg(not(windows))]
fn main() -> std::process::ExitCode { std::process::ExitCode::FAILURE }
