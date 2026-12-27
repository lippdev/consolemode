//! Linux platform services for Console Mode. No GPUI or Windows code required.
#![cfg(target_os = "linux")]

pub mod audio;
mod command;
pub mod display;
pub mod launcher;
mod programs;
pub mod session;
pub mod storage;
