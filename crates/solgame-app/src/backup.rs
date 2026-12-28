//! Everything the player keeps, in one file (#892): history, saved deals,
//! settings, favourites, notes and own rules.
//!
//! ```text
//! "SOLGAME-BACKUP-1\n"          magic with the format version
//! u32 crc32(body)               body is everything after this
//! body: u64 made_ms | u32 count | files
//! file: u16 name_len, name | u64 modified_ms | u32 len, bytes
//! ```
//! Integers are little-endian. Names are the paths below the data and config
//! folders, such as `data/saves/freecell.bin`. Only names on the list in `Kind`
//! are ever written, and every file is checked before anything changes.
//!
//! An import is not applied while Solgame runs, because open settings and the
//! deal on the table would be written over it. `stage` leaves the file for the
//! next start, where `apply_staged` adds it before anything is read.
use crate::{
    files as fs,
    history::{self, AttemptId, Win},
};
use solgame_core::engine::save::{crc32, SaveError, SaveGame};
use std::{
    collections::{BTreeMap, HashSet},
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const MAGIC_START: &[u8] = b"SOLGAME-BACKUP-";
const MAGIC: &[u8] = b"SOLGAME-BACKUP-1\n";
pub const EXTENSION: &str = "solgame";
/// More than any history Solgame can read.
pub const MAX_BYTES: usize = 64 * 1024 * 1024;
const MAX_SETTING: usize = 256 * 1024;
const HISTORY: &str = "data/history-v1/native/";
const SAVES: &str = "data/saves/";
const TABLE: &str = "data/table.bin";
const CHECKPOINT: &str = "data/checkpoint.bin";
const STAGED: &str = "import.pending";
/// What was here before the last import.
const BEFORE: &str = "before-import.solgame";

/// Settings where the file replaces what is here.
const SETTINGS: [&str; 7] = [
    "appearance.conf",
    "view.conf",
    "sound.conf",
    "auto-start.conf",
    "animation-speed.conf",
    "card-spacing.conf",
    "library.conf",
];
/// The player's own pictures and card faces. They are replaced like settings, and larger.
const PICTURES: [&str; 6] = [
    "own-table.picture",
    "own-back.picture",
    "own-faces-1.zip",
    "own-faces-2.zip",
    "own-faces-3.zip",
    "own-faces-4.zip",
];
const MAX_PICTURE: usize = 16 * 1024 * 1024;
/// Lists that are added together, and the first line each must have.
const LISTS: [(&str, &str); 5] = [
    ("favorites.conf", "solgame-favorites-v1"),
    ("own-rules.conf", "solgame-own-rules-v1"),
    ("daily.conf", "solgame-daily-v1"),
    ("recent-games.conf", "solgame-recent-v1"),
    ("series.conf", "solgame-series-v1"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NotABackup,
    /// From a Solgame with another format, or with games this one lacks.
    Newer,
    Damaged,
    TooLarge,
}

impl Error {
    pub const fn message(self) -> &'static str {
        match self {
            Self::NotABackup => "This is not a Solgame backup.",
            Self::Newer => "This backup needs a newer Solgame. Nothing was changed.",
            Self::Damaged => "This backup is damaged. Nothing was changed.",
            Self::TooLarge => "This backup is too large. Nothing was changed.",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Kept {
    modified: SystemTime,
    bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    made: SystemTime,
    files: BTreeMap<String, Kept>,
    /// Unfinished deals left out because their game's rules have changed.
    outdated: usize,
}

/// The two folders Solgame writes in.
#[derive(Clone, Debug)]
pub struct Folders {
    pub data: PathBuf,
    pub config: PathBuf,
}

/// What a file in a backup is, judged by its name alone.
enum Kind<'a> {
    Record {
        folder: &'a str,
        name: &'a str,
    },
    /// The save of one game, or of any game.
    Save(Option<&'a str>),
    Setting,
    Picture,
    List(&'static str),
    Note,
}

fn kind(path: &str) -> Option<Kind<'_>> {
    if let Some(rest) = path.strip_prefix(HISTORY) {
        let (folder, name) = rest.split_once('/').unwrap_or(("", rest));
        return (matches!(folder, "" | "lost" | "abandoned" | "helped" | "warned")
            && AttemptId::parse_key(name).is_some())
        .then_some(Kind::Record { folder, name });
    }
    if let Some(name) = path.strip_prefix(SAVES) {
        let game = name.strip_suffix(".bin")?;
        return plain(game).then_some(Kind::Save(Some(game)));
    }
    if matches!(path, TABLE | CHECKPOINT) {
        return Some(Kind::Save(None));
    }
    let name = path.strip_prefix("config/")?;
    if let Some(note) = name.strip_prefix("notes/") {
        let stem = note.strip_suffix(".txt")?;
        let (game, deal) = stem.split_once('@').unwrap_or((stem, "0"));
        let number = !deal.is_empty() && deal.bytes().all(|b| b.is_ascii_digit());
        return (plain(game) && number && deal.len() <= 20).then_some(Kind::Note);
    }
    if SETTINGS.contains(&name) {
        return Some(Kind::Setting);
    }
    if PICTURES.contains(&name) {
        return Some(Kind::Picture);
    }
    LISTS
        .iter()
        .find(|(list, _)| *list == name)
        .map(|(_, header)| Kind::List(header))
}

/// Whether backups hold this file from the settings folder.
pub fn keeps(name: &str) -> bool {
    kind(&format!("config/{name}")).is_some()
}

/// A game id that is safe in a file name.
fn plain(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// Whether the content can be used, or why it does not fit the name. A save from
/// before its game's rules changed fits, but can no longer be played.
fn check(path: &str, bytes: &[u8]) -> Result<bool, Error> {
    let text = || {
        std::str::from_utf8(bytes)
            .ok()
            .filter(|text| text.len() <= MAX_SETTING && !text.contains('\0'))
    };
    // The checksum has passed, so what does not read here was written by a
    // Solgame that knows more than this one.
    let fits = match kind(path).ok_or(Error::Newer)? {
        Kind::Record { folder, name } => history::parse_record(folder, name, bytes).is_some(),
        Kind::Save(game) => {
            let save = SaveGame::decode(bytes).map_err(|_| Error::Newer)?;
            if game.is_some_and(|game| save.deal.game.as_str() != game) {
                return Err(Error::Newer);
            }
            match save.replay() {
                Err(SaveError::UnknownGame(_)) => false,
                replayed => return Ok(replayed.is_ok()),
            }
        }
        // Read with care where it is shown, and left out if it is damaged.
        Kind::Picture => !bytes.is_empty() && bytes.len() <= MAX_PICTURE,
        Kind::Setting | Kind::Note => text().is_some(),
        Kind::List(header) => {
            text().is_some_and(|text| text.is_empty() || text.lines().next() == Some(header))
        }
    };
    fits.then_some(true).ok_or(Error::Newer)
}

fn millis(time: SystemTime) -> u64 {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    u64::try_from(since.as_millis()).unwrap_or(0)
}

/// Files in `dir` as names under `prefix`; a missing folder holds none.
fn read_folder(dir: &Path, prefix: &str, found: &mut BTreeMap<String, Kept>) -> io::Result<()> {
    let entries = match fs::read_dir(dir) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    for entry in entries {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(|n| format!("{prefix}{n}")) else {
            continue;
        };
        let limit = match kind(&name) {
            None => continue,
            Some(Kind::Picture) => MAX_PICTURE,
            Some(_) => MAX_SETTING,
        };
        let meta = fs::symlink_metadata(entry.path())?;
        if !meta.is_file() || meta.len() > limit as u64 {
            continue;
        }
        let bytes = fs::read(entry.path())?;
        // A file this Solgame cannot read itself would make the backup useless.
        if check(&name, &bytes) == Ok(true) {
            let modified = meta.modified().unwrap_or(UNIX_EPOCH);
            found.insert(name, Kept { modified, bytes });
        }
    }
    Ok(())
}

impl Folders {
    pub fn for_user() -> io::Result<Self> {
        fs::data_dir()
            .zip(fs::config_dir())
            .map(|(data, config)| Self { data, config })
            .ok_or_else(|| io::Error::other("No user data directory"))
    }

    fn path(&self, name: &str) -> PathBuf {
        match name.split_once('/') {
            Some(("data", rest)) => self.data.join(rest),
            _ => self.config.join(name.trim_start_matches("config/")),
        }
    }

    fn write(&self, name: &str, file: &Kept) -> io::Result<()> {
        let path = self.path(name);
        fs::storage().replace(&path, &file.bytes, Some(file.modified))
    }

    // Another instance may have written a win or note since the backup scan.
    // Publish without replacing it; unrelated failures must still abort the import.
    fn write_missing(&self, name: &str, file: &Kept) -> io::Result<()> {
        let path = self.path(name);
        let store = fs::storage();
        match store.create_once_dated(&path, &file.bytes, Some(file.modified)) {
            Err(e) if e.kind() == ErrorKind::AlreadyExists && store.modified(&path).is_ok() => {
                Ok(())
            }
            result => result,
        }
    }

    /// Everything kept now. `table` is the unfinished deal being played, which
    /// has no up-to-date file of its own on a desktop.
    pub fn backup(&self, table: Option<&SaveGame>) -> io::Result<Backup> {
        let made = crate::platform::wall_clock();
        let mut files = BTreeMap::new();
        for folder in ["", "lost/", "abandoned/", "helped/", "warned/"] {
            let prefix = format!("{HISTORY}{folder}");
            read_folder(&self.path(&prefix), &prefix, &mut files)?;
        }
        read_folder(&self.data.join("saves"), SAVES, &mut files)?;
        read_folder(&self.data, "data/", &mut files)?;
        read_folder(&self.config, "config/", &mut files)?;
        read_folder(&self.config.join("notes"), "config/notes/", &mut files)?;
        if let Some(bytes) = table.and_then(|save| save.encode().ok()) {
            let modified = made;
            files.insert(TABLE.into(), Kept { modified, bytes });
        }
        Ok(Backup {
            made,
            files,
            outdated: 0,
        })
    }

    /// The settings and deals from before the last import, if there was one.
    pub fn before_import(&self) -> PathBuf {
        self.data.join(BEFORE)
    }

    /// Leave a checked backup for `apply_staged` at the next start.
    pub fn stage(&self, backup: &Backup) -> io::Result<()> {
        fs::storage().replace(&self.data.join(STAGED), &backup.encode(), None)
    }

    /// Add a staged import. It is tried once, so that a file which cannot be
    /// added never stops Solgame from starting. `None` when nothing waited.
    pub fn apply_staged(&self) -> Option<io::Result<Summary>> {
        let path = self.data.join(STAGED);
        let bytes = match fs::read(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return None,
            bytes => bytes,
        };
        let removed = fs::remove_file(&path);
        Some(bytes.and_then(|bytes| {
            removed?;
            let backup = Backup::decode(&bytes).map_err(|e| io::Error::other(e.message()))?;
            self.apply(&backup)
        }))
    }

    fn apply(&self, backup: &Backup) -> io::Result<Summary> {
        let here = self.backup(None)?;
        let summary = backup.compare(&here).map_err(io::Error::other)?;
        fs::storage().replace(&self.before_import(), &here.encode(), Some(here.made))?;
        for (name, theirs) in &backup.files {
            let ours = here.files.get(name);
            // A file here that this Solgame cannot read is in no backup, so
            // writing over it would lose it.
            if ours.is_none() && self.exists(name) {
                continue;
            }
            match kind(name) {
                Some(Kind::Setting | Kind::Picture) => self.write(name, theirs)?,
                Some(Kind::List(header)) => {
                    let bytes = joined(header, ours.map_or(&[], |file| &file.bytes), &theirs.bytes);
                    let modified = theirs.modified;
                    self.write(name, &Kept { modified, bytes })?;
                }
                Some(Kind::Record { .. } | Kind::Note) if ours.is_none() => {
                    self.write_missing(name, theirs)?;
                }
                // An unfinished deal that is played on gets a new score. A win
                // never changes, and a note here stays.
                Some(Kind::Record { folder, .. })
                    if !folder.is_empty()
                        && ours.is_some_and(|ours| {
                            ours.bytes != theirs.bytes
                                && millis(ours.modified) < millis(theirs.modified)
                        }) =>
                {
                    self.write(name, theirs)?;
                }
                _ => (),
            }
        }
        self.add_saves(backup, &here)?;
        Ok(summary)
    }

    fn exists(&self, name: &str) -> bool {
        fs::symlink_metadata(self.path(name)).is_ok()
    }

    /// Unfinished deals: those won meanwhile go, a deal in both places continues
    /// where it has been played longest, and any other deal needs a free place.
    fn add_saves(&self, backup: &Backup, here: &Backup) -> io::Result<()> {
        let won: HashSet<_> = here.wins().chain(backup.wins()).collect();
        let is_won = |save: &SaveGame| {
            AttemptId::from_bytes(&save.attempt).is_some_and(|id| won.contains(&id.to_bytes()))
        };
        let mut ours = BTreeMap::new();
        for (name, _, save) in here.saves() {
            if is_won(&save) {
                fs::remove_file(self.path(name))?;
            } else {
                ours.insert(name.to_owned(), save);
            }
        }
        // `saves()` lists the deal on the table last: every other deal has a
        // place of its own and goes first.
        for (name, file, save) in backup.saves() {
            if is_won(&save) || save.actions.is_empty() {
                continue;
            }
            // The manual save and the automatic one can hold the same deal.
            let mut known_here = false;
            for (place, known) in &mut ours {
                if known.attempt != save.attempt {
                    continue;
                }
                known_here = true;
                if save.elapsed_ms > known.elapsed_ms {
                    self.write(place, file)?;
                    *known = save.clone();
                }
            }
            if known_here {
                continue;
            }
            let slot = format!("{SAVES}{}.bin", save.deal.game);
            let places = match name {
                CHECKPOINT => [CHECKPOINT, &slot],
                _ => [&slot, CHECKPOINT],
            };
            let free = places.into_iter().find(|place| !self.exists(place));
            if let Some(free) = free {
                self.write(free, file)?;
                ours.insert(free.to_owned(), save);
            }
        }
        Ok(())
    }
}

/// The lines of both lists, ours first. A line is known by what stands before a
/// tab, so own rules that are saved here keep the name they have here.
fn joined(header: &str, ours: &[u8], theirs: &[u8]) -> Vec<u8> {
    let mut seen = HashSet::new();
    let mut text = format!("{header}\n");
    let (ours, theirs) = (
        String::from_utf8_lossy(ours),
        String::from_utf8_lossy(theirs),
    );
    for line in ours.lines().skip(1).chain(theirs.lines().skip(1)) {
        let key = line.split('\t').next().unwrap_or_default();
        if !key.is_empty() && seen.insert(key) {
            text.push_str(line);
            text.push('\n');
        }
    }
    text.into_bytes()
}

/// What an import holds and adds, for the player to read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// Won, lost and abandoned deals in the file, and how many are not here.
    pub deals: usize,
    pub new_deals: usize,
    pub unfinished: usize,
    /// Unfinished deals that cannot be played on, since their rules changed.
    pub outdated: usize,
    pub notes: usize,
    pub settings: bool,
    pub favourites: usize,
    pub own_rules: usize,
}

impl Backup {
    pub fn made(&self) -> SystemTime {
        self.made
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut body = millis(self.made).to_le_bytes().to_vec();
        body.extend((self.files.len() as u32).to_le_bytes());
        for (name, file) in &self.files {
            body.extend((name.len() as u16).to_le_bytes());
            body.extend(name.as_bytes());
            body.extend(millis(file.modified).to_le_bytes());
            body.extend((file.bytes.len() as u32).to_le_bytes());
            body.extend(&file.bytes);
        }
        let mut out = MAGIC.to_vec();
        out.extend(crc32(&body).to_le_bytes());
        out.extend(body);
        out
    }

    /// Read and check every part of a backup.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > MAX_BYTES {
            return Err(Error::TooLarge);
        }
        let Some(rest) = bytes.strip_prefix(MAGIC) else {
            return Err(if bytes.starts_with(MAGIC_START) {
                Error::Newer
            } else {
                Error::NotABackup
            });
        };
        let mut input = Reader(rest);
        let crc = input.number::<4>()?;
        if u64::from(crc32(input.0)) != crc {
            return Err(Error::Damaged);
        }
        let time = |ms| {
            UNIX_EPOCH
                .checked_add(Duration::from_millis(ms))
                .ok_or(Error::Damaged)
        };
        let made = time(input.number::<8>()?)?;
        let mut files = BTreeMap::new();
        let mut outdated = 0;
        for _ in 0..input.number::<4>()? {
            let len = input.number::<2>()? as usize;
            let name = std::str::from_utf8(input.take(len)?).map_err(|_| Error::Damaged)?;
            let modified = time(input.number::<8>()?)?;
            let len = input.number::<4>()? as usize;
            let bytes = input.take(len)?.to_vec();
            if !check(name, &bytes)? {
                outdated += 1;
                continue;
            }
            if files
                .insert(name.to_owned(), Kept { modified, bytes })
                .is_some()
            {
                return Err(Error::Damaged);
            }
        }
        if !input.0.is_empty() {
            return Err(Error::Damaged);
        }
        Ok(Self {
            made,
            files,
            outdated,
        })
    }

    fn records(&self) -> impl Iterator<Item = (&str, Win)> {
        self.files
            .iter()
            .filter_map(|(path, file)| match kind(path)? {
                Kind::Record { folder, name } => {
                    Some((folder, history::parse_record(folder, name, &file.bytes)?))
                }
                _ => None,
            })
    }

    /// The identities of won deals.
    fn wins(&self) -> impl Iterator<Item = Vec<u8>> + '_ {
        self.records()
            .filter(|(folder, _)| folder.is_empty())
            .map(|(_, win)| win.attempt.to_bytes())
    }

    /// Each deal once, however often it was left before it ended.
    fn attempts(&self) -> HashSet<Vec<u8>> {
        self.records()
            .filter(|(folder, _)| !matches!(*folder, "helped" | "warned"))
            .map(|(_, record)| record.attempt.to_bytes())
            .collect()
    }

    /// The saves by name: the manual one, those of each game, then the table.
    fn saves(&self) -> impl Iterator<Item = (&str, &Kept, SaveGame)> {
        self.files.iter().filter_map(|(name, file)| {
            matches!(kind(name), Some(Kind::Save(_)))
                .then(|| SaveGame::decode(&file.bytes).ok())
                .flatten()
                .map(|save| (name.as_str(), file, save))
        })
    }

    fn lines(&self, name: &str) -> usize {
        self.files.get(name).map_or(0, |file| {
            let text = String::from_utf8_lossy(&file.bytes);
            text.lines().skip(1).filter(|line| !line.is_empty()).count()
        })
    }

    /// What importing this would do to `here`, or why it cannot be done.
    pub fn compare(&self, here: &Self) -> Result<Summary, &'static str> {
        // History refuses to read a folder with more files than this.
        for folder in ["", "lost", "abandoned", "helped", "warned"] {
            let names = |backup: &Self| -> HashSet<_> {
                backup
                    .records()
                    .filter(|(f, _)| *f == folder)
                    .map(|(_, record)| record.attempt.to_bytes())
                    .collect()
            };
            // Leave room for the folders beside the wins and for playing on.
            if names(self).union(&names(here)).count() > history::MAX_DIRECTORY_ENTRIES - 500 {
                return Err("Together there would be too many deals for the history.");
            }
        }
        let (theirs, ours) = (self.attempts(), here.attempts());
        let count = |wanted: fn(&Kind) -> bool| {
            let names = self.files.keys();
            names.filter_map(|name| kind(name)).filter(wanted).count()
        };
        let unfinished: HashSet<_> = self.saves().map(|(_, _, save)| save.attempt).collect();
        Ok(Summary {
            deals: theirs.len(),
            new_deals: theirs.difference(&ours).count(),
            unfinished: unfinished.len(),
            outdated: self.outdated,
            notes: count(|kind| matches!(kind, Kind::Note)),
            settings: count(|kind| matches!(kind, Kind::Setting)) > 0,
            favourites: self.lines("config/favorites.conf"),
            own_rules: self.lines("config/own-rules.conf"),
        })
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], Error> {
        let (head, rest) = self.0.split_at_checked(len).ok_or(Error::Damaged)?;
        self.0 = rest;
        Ok(head)
    }

    fn number<const N: usize>(&mut self) -> Result<u64, Error> {
        let mut wide = [0; 8];
        wide[..N].copy_from_slice(self.take(N)?);
        Ok(u64::from_le_bytes(wide))
    }
}

#[cfg(test)]
mod tests;
