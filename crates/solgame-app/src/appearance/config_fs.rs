//! Filesystem helpers shared by locally stored preferences.

use solgame_app::{files, platform};
use std::path::PathBuf;

pub(crate) fn atomic_save(path: &std::path::Path, contents: &[u8]) -> std::io::Result<()> {
    use std::{io::Write, time::SystemTime};

    let nonce = platform::wall_clock()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let scratch = path.with_extension(format!("{}.{}.tmp", platform::process_id(), nonce));
    let mut file = files::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&scratch)?;
    let result = file.write_all(contents).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| files::rename(&scratch, path));
    if result.is_err() {
        let _ = files::remove_file(scratch);
    }
    result
}

pub(crate) fn user_config(name: &str) -> Option<PathBuf> {
    Some(files::config_dir()?.join(name))
}
