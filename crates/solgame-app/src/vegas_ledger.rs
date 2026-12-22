//! Durable cumulative Vegas scores. This storage layer handles only simulated
//! points for explicitly tracked cumulative attempts, never current scores,
//! Standard scores, or noncumulative Vegas scores.
//!
//! The caller captures the current epoch once when starting a cumulative
//! attempt and must preserve it with that attempt across save/resume. A reset
//! selects a new epoch without changing any prior outcomes. An older resumed
//! attempt can still settle against its original epoch without affecting the
//! new balance.

use crate::{
    files::{self as fs, File, OpenOptions},
    history::AttemptId,
};
use std::{
    collections::HashMap,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const MAX_BYTES: u64 = 256;
const MAX_ENTRIES: usize = 10_000;
const MAGIC: &str = "SOLGAME-VEGAS-1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Epoch(Option<AttemptId>);

impl Epoch {
    /// An opaque token for the checkpoint of a cumulative attempt.
    pub fn token(self) -> String {
        self.0.map_or_else(|| "initial".into(), AttemptId::key)
    }

    pub fn from_token(token: &str) -> Option<Self> {
        if token == "initial" {
            return Some(Self::default());
        }
        AttemptId::parse_key(token).map(|id| Self(Some(id)))
    }
}

/// A terminal result. A win supersedes a loss or abandonment of the same deal
/// (for example after undo and a different choice). It never adds a new debit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    Abandoned,
    Lost,
    Won,
}

impl Outcome {
    const fn key(self) -> &'static str {
        match self {
            Self::Abandoned => "abandoned",
            Self::Lost => "lost",
            Self::Won => "won",
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "abandoned" => Self::Abandoned,
            "lost" => Self::Lost,
            "won" => Self::Won,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Balance {
    pub epoch: Epoch,
    pub points: i64,
    pub attempts: usize,
}

/// The cumulative store is deliberately separate from resettable statistics.
/// A terminal action may be retried idempotently; changes are never applied
/// as arithmetic deltas against an editable total.
pub struct VegasLedger {
    dir: PathBuf,
}

impl VegasLedger {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn epoch(&self) -> io::Result<Epoch> {
        if !is_real_dir(&self.dir)? {
            return Ok(Epoch::default());
        }
        let Some(bytes) = read(&self.dir.join("current"))? else {
            return Ok(Epoch::default());
        };
        let token = std::str::from_utf8(&bytes).map_err(|_| invalid())?;
        let epoch = token
            .strip_suffix('\n')
            .and_then(Epoch::from_token)
            .ok_or_else(invalid)?;
        Ok(epoch)
    }

    /// Start a new score balance. The former balance stays readable by epoch,
    /// even if a checkpoint from that epoch is still in progress.
    pub fn reset(&self) -> io::Result<Epoch> {
        // Refuse to overwrite a malformed selector: make the problem visible.
        self.epoch()?;
        let epoch = Epoch(Some(AttemptId::new()));
        ensure_dir(&self.dir, true)?;
        let target = self.dir.join("current");
        let bytes = format!("{}\n", epoch.token());
        publish(&target, bytes.as_bytes(), true)?;
        Ok(epoch)
    }

    /// Persist the complete simulated score of a settled attempt, not a delta.
    /// Capture `epoch` at deal start; do not reread it on a later save/resume
    /// or when committing the result. The same outcome and score is a no-op;
    /// conflicting scores for the same outcome are rejected without overwrite.
    pub fn settle(
        &self,
        epoch: Epoch,
        attempt: AttemptId,
        outcome: Outcome,
        points: i64,
    ) -> io::Result<bool> {
        validate_points(outcome, points)?;
        ensure_dir(&self.dir, true)?;
        let epoch_dir = self.epoch_dir(epoch);
        ensure_dir(&epoch_dir, false)?;
        let target = epoch_dir.join(file_name(attempt, outcome));
        let record = encode(epoch, attempt, outcome, points);
        match publish(&target, record.as_bytes(), false) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                if read(&target)?.as_deref() == Some(record.as_bytes()) {
                    // A retry after a sync failure must still make the entry durable.
                    sync_directory(target.parent().expect("ledger entry has a parent"))?;
                    sync_directory(&self.dir)?;
                    Ok(false)
                } else {
                    Err(invalid())
                }
            }
            Err(error) => Err(error),
        }
    }

    pub fn balance(&self) -> io::Result<Balance> {
        self.balance_at(self.epoch()?)
    }

    pub fn balance_at(&self, epoch: Epoch) -> io::Result<Balance> {
        let epoch_dir = self.epoch_dir(epoch);
        if !is_real_dir(&self.dir)? || !is_real_dir(&epoch_dir)? {
            return Ok(Balance {
                epoch,
                points: 0,
                attempts: 0,
            });
        }
        let mut outcomes = HashMap::new();
        for (index, entry) in fs::read_dir(epoch_dir)?.enumerate() {
            if index >= MAX_ENTRIES {
                return Err(io::Error::other("Vegas ledger exceeds the scan limit"));
            }
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_str().ok_or_else(invalid)?;
            if name.starts_with('.') {
                continue; // An interrupted write leaves only a hidden staging file.
            }
            let (attempt, outcome) = parse_file_name(name).ok_or_else(invalid)?;
            let bytes = read(&entry.path())?.ok_or_else(invalid)?;
            let points = decode(&bytes, epoch, attempt, outcome)?;
            let canonical: &mut (Outcome, i64) =
                outcomes.entry(attempt.key()).or_insert((outcome, points));
            if outcome > canonical.0 {
                *canonical = (outcome, points);
            }
        }
        Ok(Balance {
            epoch,
            points: outcomes.values().map(|(_, points)| points).sum(),
            attempts: outcomes.len(),
        })
    }

    fn epoch_dir(&self, epoch: Epoch) -> PathBuf {
        self.dir.join(format!("epoch-{}", epoch.token()))
    }
}

fn file_name(attempt: AttemptId, outcome: Outcome) -> String {
    format!("{}.{}", attempt.key(), outcome.key())
}

fn parse_file_name(name: &str) -> Option<(AttemptId, Outcome)> {
    let (attempt, outcome) = name.split_once('.')?;
    Some((AttemptId::parse_key(attempt)?, Outcome::from_key(outcome)?))
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid local Vegas score record",
    )
}

fn validate_points(outcome: Outcome, points: i64) -> io::Result<()> {
    // These are simulated points: −52 plus five per card in the foundations.
    // Only a completed win has all 52 cards in the foundations.
    ((-52..=208).contains(&points)
        && (points + 52) % 5 == 0
        && (outcome == Outcome::Won) == (points == 208))
        .then_some(())
        .ok_or_else(invalid)
}

fn encode(epoch: Epoch, attempt: AttemptId, outcome: Outcome, points: i64) -> String {
    format!(
        "{MAGIC}\n{}\n{}\n{}\n{points}\n",
        epoch.token(),
        attempt.key(),
        outcome.key()
    )
}

fn decode(bytes: &[u8], epoch: Epoch, attempt: AttemptId, outcome: Outcome) -> io::Result<i64> {
    let points = std::str::from_utf8(bytes)
        .ok()
        .and_then(|text| text.lines().nth(4))
        .and_then(|points| points.parse().ok())
        .ok_or_else(invalid)?;
    validate_points(outcome, points)?;
    // Verify the canonical encoding, including epoch/identity from the path.
    (encode(epoch, attempt, outcome, points).as_bytes() == bytes)
        .then_some(points)
        .ok_or_else(invalid)
}

fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !metadata.is_file() || metadata.len() > MAX_BYTES {
        return Err(invalid());
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(invalid());
    }
    Ok(Some(bytes))
}

/// Refuse preexisting symlink roots or direct epoch children, even dangling
/// ones. Path-based metadata checks do not protect against a directory being
/// replaced concurrently by another process with the same user's access.
fn is_real_dir(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => Ok(true),
        Ok(_) => Err(invalid()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn ensure_dir(path: &Path, recursive: bool) -> io::Result<()> {
    if !is_real_dir(path)? {
        let mut builder = fs::DirBuilder::new();
        builder.recursive(recursive);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(path) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
            Err(error) => return Err(error),
        }
        if !is_real_dir(path)? {
            return Err(invalid());
        }
    }
    Ok(())
}

fn publish(path: &Path, bytes: &[u8], replace: bool) -> io::Result<()> {
    let parent = path.parent().expect("ledger record has a parent");
    if !is_real_dir(parent)? {
        return Err(invalid());
    }
    let staging = parent.join(format!(".{}.tmp", AttemptId::new().key()));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&staging)?;
    let ready = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = ready.and_then(|()| {
        if replace {
            fs::rename(&staging, path)
        } else {
            fs::hard_link(&staging, path)
        }
    });
    let _ = fs::remove_file(staging);
    result?;
    sync_directory(parent)?;
    // Persist a newly created epoch directory or ledger root too.
    if let Some(parent) = parent.parent().filter(|path| !path.as_os_str().is_empty()) {
        sync_directory(parent)?;
    }
    Ok(())
}

#[cfg(unix)]
fn sync_directory(path: &Path) -> io::Result<()> {
    File::open(path)?.sync_all()
}

#[cfg(not(unix))]
fn sync_directory(_path: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary() -> PathBuf {
        std::env::temp_dir().join(format!("solgame-vegas-ledger-{}", AttemptId::new().key()))
    }

    #[test]
    fn effective_outcomes_replace_rather_than_double_charge() -> io::Result<()> {
        let path = temporary();
        let ledger = VegasLedger::new(path.clone());
        let epoch = ledger.epoch()?;
        assert_eq!(ledger.balance()?.attempts, 0);
        assert!(!path.exists());
        let first = AttemptId::new();
        let second = AttemptId::new();
        assert!(ledger.settle(epoch, first, Outcome::Abandoned, -52)?);
        assert!(!ledger.settle(epoch, first, Outcome::Abandoned, -52)?);
        assert!(ledger
            .settle(epoch, first, Outcome::Abandoned, -47)
            .is_err());
        assert!(ledger.settle(epoch, first, Outcome::Lost, -12)?);
        assert!(ledger.settle(epoch, second, Outcome::Lost, -2)?);
        assert_eq!(
            ledger.balance()?,
            Balance {
                epoch,
                points: -14,
                attempts: 2
            }
        );
        assert!(ledger.settle(epoch, first, Outcome::Won, 208)?);
        assert!(!ledger.settle(epoch, first, Outcome::Won, 208)?);
        assert_eq!(
            VegasLedger::new(path.clone()).balance()?,
            Balance {
                epoch,
                points: 206,
                attempts: 2
            }
        );
        fs::remove_dir_all(path)
    }

    #[test]
    fn concurrent_identical_settlements_have_one_writer() -> io::Result<()> {
        let path = temporary();
        let ledger = VegasLedger::new(path.clone());
        let epoch = ledger.epoch()?;
        let attempt = AttemptId::new();
        let barrier = std::sync::Barrier::new(4);
        let results = std::thread::scope(|scope| {
            let writers = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        ledger.settle(epoch, attempt, Outcome::Lost, -2)
                    })
                })
                .collect::<Vec<_>>();
            writers
                .into_iter()
                .map(|worker| worker.join().unwrap())
                .collect::<io::Result<Vec<_>>>()
        })?;
        assert_eq!(results.into_iter().filter(|written| *written).count(), 1);
        assert_eq!(
            ledger.balance()?,
            Balance {
                epoch,
                points: -2,
                attempts: 1
            }
        );
        fs::remove_dir_all(path)
    }

    #[test]
    fn reset_keeps_old_attempts_and_late_results_out_of_the_new_balance() -> io::Result<()> {
        let path = temporary();
        let ledger = VegasLedger::new(path.clone());
        let old = ledger.epoch()?;
        let capture_before_reset = AttemptId::new();
        ledger.settle(old, AttemptId::new(), Outcome::Lost, -17)?;
        let new = ledger.reset()?;
        assert_ne!(old, new);
        assert_eq!(Epoch::from_token(&new.token()), Some(new));
        assert_eq!(Epoch::from_token(&old.token()), Some(old));
        assert_eq!(Epoch::from_token("../current"), None);
        let reopened = VegasLedger::new(path.clone());
        assert_eq!(
            reopened.balance()?,
            Balance {
                epoch: new,
                points: 0,
                attempts: 0
            }
        );
        reopened.settle(old, capture_before_reset, Outcome::Won, 208)?;
        reopened.settle(new, AttemptId::new(), Outcome::Abandoned, -52)?;
        assert_eq!(reopened.balance_at(old)?.points, 191);
        assert_eq!(reopened.balance()?.points, -52);
        fs::remove_dir_all(path)
    }

    #[cfg(unix)]
    #[test]
    fn preexisting_live_and_dangling_links_are_not_ledgers() -> io::Result<()> {
        use std::os::unix::fs::symlink;
        let temp = temporary();
        let outside = temp.join("outside");
        let missing = temp.join("does-not-exist");
        fs::create_dir_all(&outside)?;
        let root = temp.join("ledger");
        let ledger = VegasLedger::new(root.clone());
        let epoch = Epoch::default();
        let attempt = AttemptId::new();

        for target in [&outside, &missing] {
            symlink(target, &root)?;
            assert_eq!(
                ledger.balance().unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(
                ledger.balance_at(epoch).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(
                ledger.reset().unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(
                ledger
                    .settle(epoch, attempt, Outcome::Lost, -52)
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::InvalidData
            );
            fs::remove_file(&root)?;
        }
        fs::create_dir(&root)?;
        let epoch_dir = ledger.epoch_dir(epoch);
        for target in [&outside, &missing] {
            symlink(target, &epoch_dir)?;
            assert_eq!(
                ledger.balance().unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(
                ledger
                    .settle(epoch, attempt, Outcome::Lost, -52)
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::InvalidData
            );
            fs::remove_file(&epoch_dir)?;
        }
        assert_eq!(fs::read_dir(&outside)?.count(), 0);
        assert!(!missing.exists());
        fs::remove_dir_all(temp)
    }

    #[test]
    fn invalid_or_moved_records_are_not_counted_and_never_replaced() -> io::Result<()> {
        let path = temporary();
        let ledger = VegasLedger::new(path.clone());
        let epoch = ledger.epoch()?;
        let attempt = AttemptId::new();
        assert!(ledger
            .settle(epoch, attempt, Outcome::Lost, i64::MAX)
            .is_err());
        assert!(ledger.settle(epoch, attempt, Outcome::Lost, -51).is_err());
        assert!(ledger.settle(epoch, attempt, Outcome::Won, 203).is_err());
        assert!(ledger.settle(epoch, attempt, Outcome::Lost, 208).is_err());
        assert!(ledger
            .settle(epoch, attempt, Outcome::Abandoned, 208)
            .is_err());
        assert!(ledger.settle(epoch, attempt, Outcome::Lost, -52)?);
        let epoch_path = ledger.epoch_dir(epoch);
        let record = epoch_path.join(file_name(attempt, Outcome::Lost));
        let shifted = epoch_path.join(file_name(attempt, Outcome::Won));
        fs::rename(record, shifted)?;
        assert_eq!(
            ledger.balance().unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        fs::write(path.join("current"), "not an epoch")?;
        assert_eq!(
            ledger.reset().unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(fs::read_to_string(path.join("current"))?, "not an epoch");
        fs::remove_dir_all(path)
    }
}
