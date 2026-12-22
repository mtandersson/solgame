//! Filesystem helpers shared by locally stored preferences.

use solgame_app::platform;
use std::path::PathBuf;

pub(crate) fn atomic_save(path: &std::path::Path, contents: &[u8]) -> std::io::Result<()> {
    use std::{fs, io::Write, time::SystemTime};

    let nonce = platform::wall_clock()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let scratch = path.with_extension(format!("{}.{}.tmp", platform::process_id(), nonce));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&scratch)?;
    let result = file.write_all(contents).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&scratch, path));
    if result.is_err() {
        let _ = fs::remove_file(scratch);
    }
    result
}

fn absolute_env(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

pub(crate) fn user_config(name: &str) -> Option<PathBuf> {
    let dir = if cfg!(target_os = "windows") {
        absolute_env("APPDATA")
    } else if cfg!(target_os = "macos") {
        absolute_env("HOME").map(|p| p.join("Library/Application Support"))
    } else {
        absolute_env("XDG_CONFIG_HOME").or_else(|| absolute_env("HOME").map(|p| p.join(".config")))
    }?;
    Some(dir.join("solgame").join(name))
}
