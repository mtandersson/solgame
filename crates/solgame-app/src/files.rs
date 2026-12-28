//! The files Solgame keeps. Desktop builds use the real file system. A browser
//! has none, so there the same calls work on files held in memory, which the page keeps in
//! browser storage.
use std::{
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    time::SystemTime,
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

fn absolute_env(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

pub type Names = Box<dyn Iterator<Item = io::Result<OsString>>>;

/// Whole player files, addressed by trusted application paths. The caller
/// validates game IDs and backup names before constructing a path.
pub trait Storage: Send + Sync {
    /// Publish complete bytes atomically. An occupied name returns AlreadyExists.
    fn create_once(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.create_once_dated(path, bytes, None)
    }
    /// Like `create_once`, restoring the original timestamp where supported.
    fn create_once_dated(
        &self,
        path: &Path,
        bytes: &[u8],
        modified: Option<SystemTime>,
    ) -> io::Result<()>;
    /// Missing entries are errors. An existing entry may lack a timestamp.
    fn modified(&self, path: &Path) -> io::Result<Option<SystemTime>>;
    fn create_dir(&self, path: &Path) -> io::Result<()>;
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// Missing files return None. Reject links, directories and oversized files.
    fn read(&self, path: &Path, limit: u64) -> io::Result<Option<Vec<u8>>>;
    /// Create parents and replace in one step. Restore dates where supported.
    /// On the web success means the change was queued for IndexedDB.
    fn replace(&self, path: &Path, bytes: &[u8], modified: Option<SystemTime>) -> io::Result<()>;
    /// Removing a missing file succeeds.
    fn remove(&self, path: &Path) -> io::Result<()>;
    /// Immediate entry names, including directories, in unspecified order.
    fn list(&self, dir: &Path) -> io::Result<Vec<OsString>> {
        self.list_up_to(dir, usize::MAX)
    }
    fn list_up_to(&self, dir: &Path, count: usize) -> io::Result<Vec<OsString>> {
        self.entries(dir, count)?.collect()
    }
    /// Keep per-entry errors distinct from failure to open the directory.
    fn entries(&self, dir: &Path, count: usize) -> io::Result<Names>;
}

#[cfg(test)]
pub(crate) fn isolated_storage() -> impl Storage {
    memory::MemoryStorage::isolated()
}

static DEFAULT: std::sync::LazyLock<std::sync::Arc<dyn Storage>> = std::sync::LazyLock::new(|| {
    #[cfg(target_arch = "wasm32")]
    {
        memory::BROWSER.clone()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::sync::Arc::new(FileStorage)
    }
});

pub(crate) fn shared_storage() -> std::sync::Arc<dyn Storage> {
    DEFAULT.clone()
}

pub fn storage() -> &'static dyn Storage {
    DEFAULT.as_ref()
}

#[cfg(not(target_arch = "wasm32"))]
pub struct FileStorage;

#[cfg(not(target_arch = "wasm32"))]
impl Storage for FileStorage {
    fn read(&self, path: &Path, limit: u64) -> io::Result<Option<Vec<u8>>> {
        use std::io::Read;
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
        File::open(path)?
            .take(limit.saturating_add(1))
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > limit {
            return Err(unfit());
        }
        Ok(Some(bytes))
    }

    fn replace(&self, path: &Path, bytes: &[u8], modified: Option<SystemTime>) -> io::Result<()> {
        publish_file(path, bytes, modified, |scratch, dest| rename(scratch, dest))?;
        // Once renamed, callers must treat the replacement as committed.
        // In particular a staged import will be applied on the next launch.
        if let Err(error) = sync_parent(path) {
            eprintln!("Replacement committed but directory sync failed: {error}");
        }
        Ok(())
    }

    fn create_once_dated(
        &self,
        path: &Path,
        bytes: &[u8],
        modified: Option<SystemTime>,
    ) -> io::Result<()> {
        publish_file(path, bytes, modified, |scratch, dest| {
            hard_link(scratch, dest)?;
            let _ = remove_file(scratch);
            Ok(())
        })?;
        sync_parent(path)
    }

    fn modified(&self, path: &Path) -> io::Result<Option<SystemTime>> {
        Ok(symlink_metadata(path)?.modified().ok())
    }

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        create_dir(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        rename(from, to)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        match remove_file(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }

    fn entries(&self, dir: &Path, count: usize) -> io::Result<Names> {
        Ok(Box::new(
            read_dir(dir)?
                .take(count)
                .map(|entry| entry.map(|e| e.file_name())),
        ))
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn publish_file(
    path: &Path,
    bytes: &[u8],
    modified: Option<SystemTime>,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    use std::{
        io::Write,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if let Some(parent) = path.parent() {
        create_dir_all(parent)?;
    }
    let nonce = crate::platform::wall_clock()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let scratch = path.with_file_name(format!(
        ".solgame-{}-{nonce}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&scratch)?;
    let result = (|| {
        file.write_all(bytes)?;
        if let Some(date) = modified {
            let _ = file.set_modified(date);
        }
        file.sync_all()
    })();
    drop(file);
    let result = result.and_then(|()| publish(&scratch, path));
    if result.is_err() {
        let _ = remove_file(&scratch);
    }
    result
}

#[cfg(not(target_arch = "wasm32"))]
fn sync_parent(path: &Path) -> io::Result<()> {
    #[cfg(not(unix))]
    let _ = path;
    #[cfg(unix)]
    if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        File::open(dir)?.sync_all()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    fn concurrent_publication(store: &dyn Storage, path: &Path) -> io::Result<()> {
        let start = std::sync::Barrier::new(4);
        let results = std::thread::scope(|scope| {
            let writers = (0..4u8)
                .map(|id| {
                    let start = &start;
                    scope.spawn(move || {
                        start.wait();
                        (id, store.create_once(path, &[id; 1024]))
                    })
                })
                .collect::<Vec<_>>();
            writers
                .into_iter()
                .map(|w| w.join().unwrap())
                .collect::<Vec<_>>()
        });
        let mut winner = None;
        for (id, result) in results {
            match result {
                Ok(()) => assert!(winner.replace(id).is_none()),
                Err(err) => assert_eq!(err.kind(), io::ErrorKind::AlreadyExists),
            }
        }
        assert_eq!(
            store.read(path, 1024)?.unwrap(),
            vec![winner.unwrap(); 1024]
        );
        store.remove(path)
    }

    fn contract(store: &dyn Storage, root: &Path) -> io::Result<()> {
        let dir = root.join("saves");
        let path = dir.join("game.bin");
        assert_eq!(store.read(&path, 4)?, None);
        #[cfg(not(target_arch = "wasm32"))]
        concurrent_publication(store, &path)?;
        let original_date = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        store.create_once_dated(&path, b"deal", Some(original_date))?;
        let kept_date = store.modified(&path)?;
        if let Some(date) = kept_date {
            assert_eq!(date, original_date);
        }
        assert_eq!(
            store.create_once(&path, b"other").unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(store.modified(&path)?, kept_date);
        assert!(store.list_up_to(&dir, 0)?.is_empty());
        assert_eq!(store.read(&path, 4)?.unwrap(), b"deal");
        assert_eq!(
            store.read(&path, 3).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert!(store.read(&dir, 100).is_err());
        assert!(store.replace(&dir, b"bad", None).is_err());
        assert!(store.replace(&path.join("child"), b"bad", None).is_err());
        assert_eq!(store.read(&path, u64::MAX)?.unwrap(), b"deal");
        assert_eq!(store.list(root)?, [OsString::from("saves")]);
        assert_eq!(store.list(&dir)?, [OsString::from("game.bin")]);
        store.replace(&path, b"", None)?;
        assert_eq!(store.read(&path, 0)?, Some(vec![]));
        store.remove(&path)?;
        store.remove(&path)?;
        assert!(store.list(&dir)?.is_empty());
        Ok(())
    }

    #[test]
    fn memory_storage_is_isolated() -> io::Result<()> {
        let store = memory::MemoryStorage::isolated();
        let root = Path::new("/data/solgame");
        contract(&store, root)?;
        let path = root.join("setting");
        store.replace(&path, b"one", None)?;
        assert_eq!(memory::MemoryStorage::isolated().read(&path, 3)?, None);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn published_replacement_succeeds_in_a_write_only_directory() -> io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("solgame-publish-{}", std::process::id()));
        create_dir(&dir)?;
        let path = dir.join("staged");
        write(&path, b"old")?;
        set_permissions(&dir, Permissions::from_mode(0o300))?;
        let result = storage().replace(&path, b"new", None);
        set_permissions(&dir, Permissions::from_mode(0o700))?;
        let bytes = read(path)?;
        remove_dir_all(dir)?;
        assert_eq!(bytes, b"new");
        result
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn native_storage_contract() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("solgame-store-{}", std::process::id()));
        create_dir(&root)?;
        let result = contract(storage(), &root);
        remove_dir_all(root)?;
        result
    }
}
