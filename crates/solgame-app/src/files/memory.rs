//! The part of `std::fs` that Solgame uses, on files held in memory. There are
//! no links or permissions, and every write is visible at once.
use crate::platform;
use std::{
    collections::BTreeMap,
    ffi::OsString,
    io::{self, ErrorKind, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError},
    time::SystemTime,
};

#[derive(Clone, Debug)]
enum Node {
    Dir,
    File {
        bytes: Vec<u8>,
        modified: SystemTime,
    },
}

type Tree = BTreeMap<PathBuf, Node>;
use super::Storage;

pub(super) static BROWSER: LazyLock<Arc<MemoryStorage>> = LazyLock::new(|| {
    Arc::new(MemoryStorage {
        files: Mutex::new(BTreeMap::new()),
        notify: changed,
    })
});

pub(super) struct MemoryStorage {
    files: Mutex<Tree>,
    notify: fn(&Tree, &Path, bool),
}

impl MemoryStorage {
    #[cfg(test)]
    pub(super) fn isolated() -> Self {
        Self {
            files: Mutex::new(Tree::new()),
            notify: |_, _, _| {},
        }
    }

    fn lock(&self) -> MutexGuard<'_, Tree> {
        self.files.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn tree() -> MutexGuard<'static, Tree> {
    BROWSER.lock()
}

impl Storage for MemoryStorage {
    fn create_once_dated(
        &self,
        path: &Path,
        bytes: &[u8],
        modified: Option<SystemTime>,
    ) -> io::Result<()> {
        let mut tree = self.lock();
        ensure_dirs(&mut tree, path.parent().ok_or(ErrorKind::InvalidInput)?)?;
        check_new(&tree, path)?;
        tree.insert(
            path.into(),
            Node::File {
                bytes: bytes.to_vec(),
                modified: modified.unwrap_or_else(platform::wall_clock),
            },
        );
        (self.notify)(&tree, path, true);
        Ok(())
    }

    fn modified(&self, path: &Path) -> io::Result<Option<SystemTime>> {
        match self.lock().get(path) {
            Some(Node::File { modified, .. }) => Ok(Some(*modified)),
            Some(Node::Dir) => Ok(None),
            None => error(ErrorKind::NotFound),
        }
    }

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        let mut tree = self.lock();
        check_new(&tree, path)?;
        tree.insert(path.into(), Node::Dir);
        Ok(())
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let mut tree = self.lock();
        let node = file_node(&tree, from)?;
        if is_dir(&tree, to) {
            return error(ErrorKind::IsADirectory);
        }
        check_parent(&tree, to)?;
        tree.remove(from);
        tree.insert(to.into(), node);
        (self.notify)(&tree, from, false);
        (self.notify)(&tree, to, false);
        Ok(())
    }

    fn read(&self, path: &Path, limit: u64) -> io::Result<Option<Vec<u8>>> {
        let tree = self.lock();
        match tree.get(path) {
            Some(Node::File { bytes, .. }) if bytes.len() as u64 <= limit => {
                Ok(Some(bytes.clone()))
            }
            None if !is_dir(&tree, path) => Ok(None),
            _ => error(ErrorKind::InvalidData),
        }
    }

    fn replace(&self, path: &Path, bytes: &[u8], modified: Option<SystemTime>) -> io::Result<()> {
        let mut tree = self.lock();
        if is_dir(&tree, path) {
            return error(ErrorKind::IsADirectory);
        }
        ensure_dirs(&mut tree, path.parent().ok_or(ErrorKind::InvalidInput)?)?;
        tree.insert(
            path.into(),
            Node::File {
                bytes: bytes.to_vec(),
                modified: modified.unwrap_or_else(platform::wall_clock),
            },
        );
        (self.notify)(&tree, path, false);
        Ok(())
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        let mut tree = self.lock();
        match tree.get(path) {
            Some(Node::File { .. }) => {
                tree.remove(path);
                (self.notify)(&tree, path, false);
                Ok(())
            }
            Some(Node::Dir) => error(ErrorKind::IsADirectory),
            None => Ok(()),
        }
    }

    fn entries(&self, dir: &Path, count: usize) -> io::Result<super::Names> {
        Ok(Box::new(
            entries(&self.lock(), dir, count)?
                .into_iter()
                .map(|e| Ok(e.file_name())),
        ))
    }
}

/// Take over the files of earlier visits. Call once, before any file is used.
#[cfg(target_arch = "wasm32")]
pub fn load() {
    let mut tree = tree();
    for (path, bytes, modified) in platform::saved_files() {
        restore(&mut tree, path.into(), bytes, modified);
    }
}

/// Only files are kept between visits, so their directories follow from them.
fn restore(tree: &mut Tree, path: PathBuf, bytes: Vec<u8>, modified: SystemTime) {
    for dir in path.ancestors().skip(1) {
        if dir.parent().is_some() {
            tree.insert(dir.into(), Node::Dir);
        }
    }
    tree.insert(path, Node::File { bytes, modified });
}

/// Pass a changed or removed file on to browser storage.
#[cfg(target_arch = "wasm32")]
fn changed(tree: &Tree, path: &Path, exclusive: bool) {
    let Some(name) = path.to_str() else { return };
    if let Some(Node::File { bytes, modified }) = tree.get(path) {
        platform::keep_file(name, bytes, *modified, exclusive);
    } else {
        platform::forget_file(name);
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn changed(_: &Tree, _: &Path, _: bool) {}

fn error<T>(kind: ErrorKind) -> io::Result<T> {
    Err(kind.into())
}

fn is_dir(tree: &Tree, path: &Path) -> bool {
    path.parent().is_none() || matches!(tree.get(path), Some(Node::Dir))
}

/// A new entry needs a free name in an existing directory.
fn check_new(tree: &Tree, path: &Path) -> io::Result<()> {
    if tree.contains_key(path) || path.parent().is_none() {
        return error(ErrorKind::AlreadyExists);
    }
    check_parent(tree, path)
}

fn check_parent(tree: &Tree, path: &Path) -> io::Result<()> {
    if path.parent().is_some_and(|parent| is_dir(tree, parent)) {
        Ok(())
    } else {
        error(ErrorKind::NotFound)
    }
}

#[derive(Debug)]
pub struct Metadata {
    file: Option<(u64, SystemTime)>,
}

impl Metadata {
    pub fn is_file(&self) -> bool {
        self.file.is_some()
    }
    pub fn is_dir(&self) -> bool {
        self.file.is_none()
    }
    #[allow(clippy::len_without_is_empty)] // As in `std::fs::Metadata`.
    pub fn len(&self) -> u64 {
        self.file.map_or(0, |(len, _)| len)
    }
    pub fn modified(&self) -> io::Result<SystemTime> {
        self.file
            .map(|(_, modified)| modified)
            .ok_or_else(|| ErrorKind::Unsupported.into())
    }
}

pub fn symlink_metadata(path: impl AsRef<Path>) -> io::Result<Metadata> {
    let path = path.as_ref();
    let tree = tree();
    match tree.get(path) {
        Some(Node::File { bytes, modified }) => Ok(Metadata {
            file: Some((bytes.len() as u64, *modified)),
        }),
        _ if is_dir(&tree, path) => Ok(Metadata { file: None }),
        _ => error(ErrorKind::NotFound),
    }
}

pub fn exists(path: impl AsRef<Path>) -> io::Result<bool> {
    let path = path.as_ref();
    let tree = tree();
    Ok(tree.contains_key(path) || is_dir(&tree, path))
}

#[derive(Debug)]
pub struct File {
    path: PathBuf,
    /// What is left to read: the content when the file was opened.
    unread: io::Cursor<Vec<u8>>,
    writable: bool,
}

impl File {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        Ok(Self {
            path: path.into(),
            unread: io::Cursor::new(read(path)?),
            writable: false,
        })
    }
    pub fn metadata(&self) -> io::Result<Metadata> {
        symlink_metadata(&self.path)
    }
    pub fn sync_all(&self) -> io::Result<()> {
        Ok(())
    }
}

impl Read for File {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.unread.read(buffer)
    }
}

impl Write for File {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if !self.writable {
            return error(ErrorKind::PermissionDenied);
        }
        let mut tree = tree();
        let Some(Node::File { bytes, modified }) = tree.get_mut(&self.path) else {
            return error(ErrorKind::NotFound);
        };
        bytes.extend_from_slice(data);
        *modified = platform::wall_clock();
        changed(&tree, &self.path, false);
        Ok(data.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Solgame only opens files for writing to create them.
#[derive(Debug, Default)]
pub struct OpenOptions {
    write: bool,
    create_new: bool,
}

impl OpenOptions {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn write(&mut self, on: bool) -> &mut Self {
        self.write = on;
        self
    }
    pub fn create_new(&mut self, on: bool) -> &mut Self {
        self.create_new = on;
        self
    }
    pub fn open(&self, path: impl AsRef<Path>) -> io::Result<File> {
        if !(self.write && self.create_new) {
            return error(ErrorKind::Unsupported);
        }
        let path = path.as_ref();
        let mut tree = tree();
        check_new(&tree, path)?;
        tree.insert(path.into(), new_file(Vec::new()));
        changed(&tree, path, false);
        Ok(File {
            path: path.into(),
            unread: io::Cursor::default(),
            writable: true,
        })
    }
}

fn new_file(bytes: Vec<u8>) -> Node {
    Node::File {
        bytes,
        modified: platform::wall_clock(),
    }
}

pub fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    let path = path.as_ref();
    let tree = tree();
    match tree.get(path) {
        Some(Node::File { bytes, .. }) => Ok(bytes.clone()),
        _ if is_dir(&tree, path) => error(ErrorKind::IsADirectory),
        _ => error(ErrorKind::NotFound),
    }
}

pub fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    String::from_utf8(read(path)?).map_err(|_| ErrorKind::InvalidData.into())
}

pub fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
    let path = path.as_ref();
    let mut tree = tree();
    if is_dir(&tree, path) {
        return error(ErrorKind::IsADirectory);
    }
    check_parent(&tree, path)?;
    tree.insert(path.into(), new_file(contents.as_ref().to_vec()));
    changed(&tree, path, false);
    Ok(())
}

pub fn remove_file(path: impl AsRef<Path>) -> io::Result<()> {
    let path = path.as_ref();
    let mut tree = tree();
    match tree.get(path) {
        Some(Node::File { .. }) => {
            tree.remove(path);
            changed(&tree, path, false);
            Ok(())
        }
        Some(Node::Dir) => error(ErrorKind::IsADirectory),
        None => error(ErrorKind::NotFound),
    }
}

/// Move a file, replacing any file already at `to`. Directories are never moved.
pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<()> {
    BROWSER.rename(from.as_ref(), to.as_ref())
}

/// Give a finished file a second name. Unlike on disk the two are then separate,
/// which is the same for files that are never changed in place.
pub fn hard_link(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<()> {
    let to = to.as_ref();
    let mut tree = tree();
    let node = file_node(&tree, from.as_ref())?;
    check_new(&tree, to)?;
    tree.insert(to.into(), node);
    changed(&tree, to, false);
    Ok(())
}

fn file_node(tree: &Tree, path: &Path) -> io::Result<Node> {
    match tree.get(path) {
        Some(node @ Node::File { .. }) => Ok(node.clone()),
        Some(Node::Dir) => error(ErrorKind::IsADirectory),
        None => error(ErrorKind::NotFound),
    }
}

pub fn create_dir(path: impl AsRef<Path>) -> io::Result<()> {
    BROWSER.create_dir(path.as_ref())
}

pub fn create_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    ensure_dirs(&mut tree(), path.as_ref())
}

fn ensure_dirs(tree: &mut Tree, path: &Path) -> io::Result<()> {
    for dir in path.ancestors() {
        if matches!(tree.get(dir), Some(Node::File { .. })) {
            return error(ErrorKind::AlreadyExists);
        }
    }
    for dir in path.ancestors().filter(|dir| dir.parent().is_some()) {
        tree.insert(dir.into(), Node::Dir);
    }
    Ok(())
}

#[derive(Debug, Default)]
pub struct DirBuilder {
    recursive: bool,
}

impl DirBuilder {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn recursive(&mut self, on: bool) -> &mut Self {
        self.recursive = on;
        self
    }
    pub fn create(&self, path: impl AsRef<Path>) -> io::Result<()> {
        if self.recursive {
            create_dir_all(path)
        } else {
            create_dir(path)
        }
    }
}

#[derive(Debug)]
pub struct DirEntry(PathBuf);

impl DirEntry {
    pub fn path(&self) -> PathBuf {
        self.0.clone()
    }
    pub fn file_name(&self) -> OsString {
        self.0.file_name().unwrap_or_default().into()
    }
}

pub fn read_dir(path: impl AsRef<Path>) -> io::Result<impl Iterator<Item = io::Result<DirEntry>>> {
    Ok(entries(&tree(), path.as_ref(), usize::MAX)?
        .into_iter()
        .map(Ok))
}

fn entries(tree: &Tree, path: &Path, count: usize) -> io::Result<Vec<DirEntry>> {
    if !is_dir(tree, path) {
        return error(if tree.contains_key(path) {
            ErrorKind::NotADirectory
        } else {
            ErrorKind::NotFound
        });
    }
    let entries: Vec<_> = tree
        .range(path.to_path_buf()..)
        .map(|(entry, _)| entry)
        .take_while(|entry| entry.starts_with(path))
        .filter(|entry| entry.parent() == Some(path))
        .take(count)
        .map(|entry| DirEntry(entry.clone()))
        .collect();
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind<T: std::fmt::Debug>(result: io::Result<T>) -> ErrorKind {
        result.unwrap_err().kind()
    }
    fn names(path: &Path) -> Vec<String> {
        read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect()
    }

    #[test]
    fn records_are_published_once_and_settings_are_replaced() {
        let dir = Path::new("/publish/solgame");
        let (scratch, target) = (dir.join(".a.tmp"), dir.join("a"));
        assert_eq!(kind(write(&target, "early")), ErrorKind::NotFound);
        create_dir_all(dir).unwrap();
        create_dir_all(dir).unwrap();
        for text in ["one", "two"] {
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            let mut file = options.open(&scratch).unwrap();
            assert_eq!(kind(options.open(&scratch)), ErrorKind::AlreadyExists);
            file.write_all(text.as_bytes()).unwrap();
            file.sync_all().unwrap();
            let linked = hard_link(&scratch, &target);
            assert_eq!(linked.is_ok(), text == "one");
            remove_file(&scratch).unwrap();
        }
        assert_eq!(read_to_string(&target).unwrap(), "one");
        write(&scratch, "three").unwrap();
        rename(&scratch, &target).unwrap();
        assert_eq!(kind(symlink_metadata(&scratch)), ErrorKind::NotFound);
        let mut text = String::new();
        let mut file = File::open(&target).unwrap();
        assert_eq!(file.metadata().unwrap().len(), 5);
        assert!(file.write_all(b"x").is_err());
        file.read_to_string(&mut text).unwrap();
        assert_eq!(text, "three");
    }

    #[test]
    fn files_of_an_earlier_visit_bring_their_directories() {
        let path = PathBuf::from("/visit/solgame/history/lost/x");
        restore(
            &mut tree(),
            path.clone(),
            b"old".into(),
            SystemTime::UNIX_EPOCH,
        );
        assert_eq!(read(&path).unwrap(), b"old");
        assert_eq!(names(Path::new("/visit/solgame")), ["history"]);
        let modified = symlink_metadata(&path).unwrap().modified().unwrap();
        assert_eq!(modified, SystemTime::UNIX_EPOCH);
    }

    #[test]
    fn a_dated_file_keeps_its_date() {
        let path = Path::new("/dated/x");
        create_dir_all("/dated").unwrap();
        BROWSER
            .replace(path, b"win", Some(SystemTime::UNIX_EPOCH))
            .unwrap();
        assert_eq!(read(path).unwrap(), b"win");
        let modified = symlink_metadata(path).unwrap().modified().unwrap();
        assert_eq!(modified, SystemTime::UNIX_EPOCH);
    }

    #[test]
    fn directories_list_only_their_own_entries() {
        let dir = Path::new("/list/history");
        create_dir_all(dir.join("lost")).unwrap();
        write(dir.join("lost/x"), "").unwrap();
        write(dir.join("win"), "").unwrap();
        let mut builder = DirBuilder::new();
        assert_eq!(kind(builder.create("/other/a")), ErrorKind::NotFound);
        builder
            .recursive(true)
            .create("/list/history-other")
            .unwrap();
        write("/list/history-other/y", "").unwrap();
        assert_eq!(names(dir), ["lost", "win"]);
        let first = read_dir(dir).unwrap().next().unwrap().unwrap();
        assert_eq!(first.path(), dir.join("lost"));
        assert!(symlink_metadata(dir).unwrap().is_dir());
        let win = symlink_metadata(dir.join("win")).unwrap();
        assert!(win.is_file() && win.modified().is_ok());
        assert!(exists(dir).unwrap() && exists(dir.join("win")).unwrap());
        assert!(!exists(dir.join("loss")).unwrap());
        assert_eq!(kind(create_dir(dir)), ErrorKind::AlreadyExists);
        assert_eq!(
            kind(create_dir_all(dir.join("win/z"))),
            ErrorKind::AlreadyExists
        );
        assert_eq!(kind(remove_file(dir)), ErrorKind::IsADirectory);
        assert_eq!(
            read_dir("/list/none").err().unwrap().kind(),
            ErrorKind::NotFound
        );
        assert_eq!(
            read_dir(dir.join("win")).err().unwrap().kind(),
            ErrorKind::NotADirectory
        );
    }
}
