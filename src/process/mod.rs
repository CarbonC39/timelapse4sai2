//! Recorder platform utilities and the SAI2 process APIs.

pub use sai2_reader::process::*;

#[cfg(target_os = "linux")]
#[path = "input_linux.rs"]
mod input;
#[cfg(target_os = "windows")]
#[path = "input_windows.rs"]
mod input;
pub use input::InputWatcher;

#[cfg(target_os = "linux")]
#[path = "signals_linux.rs"]
mod signals;
#[cfg(target_os = "windows")]
#[path = "signals_windows.rs"]
mod signals;
pub use signals::install_stop_handler;

#[cfg(target_os = "linux")]
pub fn sync_directory(path: &std::path::Path) -> std::io::Result<()> {
    std::fs::File::open(path)?.sync_all()
}

#[cfg(target_os = "windows")]
pub fn sync_directory(_path: &std::path::Path) -> std::io::Result<()> {
    // Windows does not expose a portable way to fsync a directory.
    Ok(())
}
