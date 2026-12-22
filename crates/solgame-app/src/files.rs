//! The files Solgame keeps. Desktop builds use the real file system. A browser
//! has none, so there the same calls work on files held in memory, which the page keeps in
//! browser storage.
use std::path::PathBuf;

#[cfg(not(target_arch = "wasm32"))]
pub use std::fs::*;

#[cfg(any(target_arch = "wasm32", test))]
mod memory;
#[cfg(target_arch = "wasm32")]
pub use memory::*;

/// Where preferences are kept.
pub fn config_dir() -> Option<PathBuf> {
    if cfg!(target_arch = "wasm32") {
        return Some("/config/solgame".into());
    }
    let base = if cfg!(target_os = "windows") {
        absolute_env("APPDATA")
    } else if cfg!(target_os = "macos") {
        absolute_env("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        absolute_env("XDG_CONFIG_HOME")
            .or_else(|| absolute_env("HOME").map(|home| home.join(".config")))
    };
    base.map(|dir| dir.join("solgame"))
}

/// Where saved deals and history are kept.
pub fn data_dir() -> Option<PathBuf> {
    if cfg!(target_arch = "wasm32") {
        return Some("/data/solgame".into());
    }
    let base = if cfg!(target_os = "windows") {
        absolute_env("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        absolute_env("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        absolute_env("XDG_DATA_HOME")
            .or_else(|| absolute_env("HOME").map(|home| home.join(".local/share")))
    };
    base.map(|dir| dir.join("solgame"))
}

fn absolute_env(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}
