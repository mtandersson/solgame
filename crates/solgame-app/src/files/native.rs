use super::*;
pub struct FileStorage;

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

fn sync_parent(path: &Path) -> io::Result<()> {
    #[cfg(not(unix))]
    let _ = path;
    #[cfg(unix)]
    if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        File::open(dir)?.sync_all()?;
    }
    Ok(())
}
