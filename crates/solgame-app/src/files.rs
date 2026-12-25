//! The files Solgame keeps. Desktop builds use the real file system. A browser
//! has none, so there the same calls work on files held in memory, which the page keeps in
//! browser storage.
use std::{
    io::{self, Read},
    path::{Path, PathBuf},
};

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

/// The whole file, or `None` if there is none. Anything but a plain file of at
/// most `limit` bytes is an error.
pub fn read_limited(path: &Path, limit: u64) -> io::Result<Option<Vec<u8>>> {
    let unfit = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Not a file of the expected size",
        )
    };
    let meta = match symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !meta.is_file() || meta.len() > limit {
        return Err(unfit());
    }
    let mut bytes = Vec::new();
    // It may have grown since.
    File::open(path)?.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(unfit());
    }
    Ok(Some(bytes))
}

fn absolute_env(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

/// Write a whole file that was last changed at `modified`, which history shows
/// as the date of a win. An earlier file stays if this fails.
#[cfg(not(target_arch = "wasm32"))]
pub fn write_dated(path: &Path, bytes: &[u8], modified: std::time::SystemTime) -> io::Result<()> {
    use std::io::Write as _;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let scratch = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    let result = File::create(&scratch)
        .and_then(|mut file| {
            file.write_all(bytes)?;
            // A file system without times still keeps the content.
            let _ = file.set_modified(modified);
            file.sync_all()
        })
        .and_then(|()| rename(&scratch, path));
    if result.is_err() {
        let _ = remove_file(&scratch);
    }
    result
}
