//! What Auto does when a new deal starts (#506).
//!
//! The default keeps today's behaviour: the Auto choice made on the board
//! carries over to every new deal (#193/#454). Two opt-in modes: remember the
//! choice separately for each patience, or always start new deals with Auto off
//! for players who only want endgame help. Only the choice is stored, never an
//! active plan or a pending tick, and a loaded checkpoint still starts paused.
use crate::appearance::{atomic_save, user_config};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    io::{self, Read},
    path::Path,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Policy {
    /// The choice made on the board carries over to new deals.
    #[default]
    Keep,
    /// Each patience remembers its own choice.
    PerGame,
    /// New deals always start with Auto off.
    StartOff,
}

impl Policy {
    const ALL: [Policy; 3] = [Policy::Keep, Policy::PerGame, Policy::StartOff];

    pub fn next(self) -> Policy {
        let at = Self::ALL.iter().position(|&p| p == self).unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }

    pub fn label(self) -> &'static str {
        match self {
            Policy::Keep => "New-deal Auto: Keep last",
            Policy::PerGame => "New-deal Auto: Per game",
            Policy::StartOff => "New-deal Auto: Start off",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Policy::Keep => "keep",
            Policy::PerGame => "per-game",
            Policy::StartOff => "start-off",
        }
    }

    fn from_key(key: &str) -> Option<Policy> {
        Self::ALL.into_iter().find(|p| p.key() == key)
    }
}

thread_local! {
    static POLICY: Cell<Policy> = const { Cell::new(Policy::Keep) };
    static MEMORY: RefCell<BTreeMap<String, bool>> = const { RefCell::new(BTreeMap::new()) };
}

pub fn current() -> Policy {
    POLICY.get()
}

/// Whether a new deal of `patience` starts with Auto on, given the choice that
/// would carry over (`inherited`).
pub fn new_deal_choice(patience: &str, inherited: bool) -> bool {
    match current() {
        Policy::Keep => inherited,
        Policy::StartOff => false,
        Policy::PerGame => MEMORY.with(|m| remembered(&m.borrow(), patience).unwrap_or(inherited)),
    }
}

/// What was remembered for `patience`, also under a key an earlier build used.
fn remembered(memory: &BTreeMap<String, bool>, patience: &str) -> Option<bool> {
    memory.get(patience).copied().or_else(|| {
        let game = solgame_app::spec_game::SpecGame::from_key(patience)?;
        game.aliases().find_map(|alias| memory.get(alias).copied())
    })
}

/// `Some(wanted)` when a new deal of `patience` must start with a different
/// Auto choice than `current`. The default policy never asks for a change.
pub fn change_for_new_deal(patience: &str, on_now: bool) -> Option<bool> {
    if current() == Policy::Keep {
        return None;
    }
    let wanted = new_deal_choice(patience, on_now);
    (wanted != on_now).then_some(wanted)
}

/// Note the Auto choice now on the board for `patience`. Only the per-patience
/// mode keeps anything; a failed save only warns.
pub fn remember(patience: &str, enabled: bool) {
    if current() != Policy::PerGame {
        return;
    }
    let changed =
        MEMORY.with(|m| m.borrow_mut().insert(patience.to_string(), enabled) != Some(enabled));
    if changed {
        save();
    }
}

const HEADER: &str = "solgame-auto-start-v1";
const MAX_BYTES: u64 = 64 * 1024;

pub fn load() {
    if let Some((policy, memory)) = user_config("auto-start.conf").and_then(|p| read(&p)) {
        POLICY.set(policy);
        MEMORY.with(|m| *m.borrow_mut() = memory);
    }
}

pub fn cycle() -> Policy {
    let policy = current().next();
    POLICY.set(policy);
    save();
    policy
}

fn save() {
    if let Some(path) = user_config("auto-start.conf") {
        let memory = MEMORY.with(|m| m.borrow().clone());
        if let Err(error) = write(&path, current(), &memory) {
            eprintln!("Could not save the Auto preference: {error}");
        }
    }
}

fn read(path: &Path) -> Option<(Policy, BTreeMap<String, bool>)> {
    let mut text = String::new();
    solgame_app::files::File::open(path)
        .ok()?
        .take(MAX_BYTES)
        .read_to_string(&mut text)
        .ok()?;
    let mut lines = text.lines();
    (lines.next()? == HEADER).then_some(())?;
    let policy = Policy::from_key(lines.next()?)?;
    let mut memory = BTreeMap::new();
    for line in lines {
        // A line this version cannot read is skipped, not fatal.
        if let Some((patience, state @ ("on" | "off"))) = line.split_once('=') {
            memory.insert(patience.to_string(), state == "on");
        }
    }
    Some((policy, memory))
}

fn write(path: &Path, policy: Policy, memory: &BTreeMap<String, bool>) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        solgame_app::files::create_dir_all(parent)?;
    }
    let mut text = format!("{HEADER}\n{}\n", policy.key());
    for (patience, on) in memory {
        text.push_str(&format!("{patience}={}\n", if *on { "on" } else { "off" }));
    }
    atomic_save(path, text.as_bytes())
}

#[cfg(test)]
pub fn set_for_test(policy: Policy) {
    POLICY.set(policy);
    MEMORY.with(|m| m.borrow_mut().clear());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_remembered_under_golfs_old_key_still_applies() {
        let memory = BTreeMap::from([("golf".to_string(), true)]);
        assert_eq!(remembered(&memory, "golf-non-wrapping"), Some(true));
        assert_eq!(remembered(&memory, "golf"), Some(true));
        assert_eq!(remembered(&memory, "yukon"), None);
    }

    #[test]
    fn keep_is_the_default_and_changes_nothing() {
        set_for_test(Policy::Keep);
        assert!(new_deal_choice("freecell", true));
        assert!(!new_deal_choice("freecell", false));
        remember("freecell", true);
        assert!(!new_deal_choice("freecell", false));
    }

    #[test]
    fn a_change_is_only_asked_for_when_the_choice_differs() {
        set_for_test(Policy::Keep);
        assert_eq!(change_for_new_deal("golf", true), None);
        set_for_test(Policy::StartOff);
        assert_eq!(change_for_new_deal("golf", true), Some(false));
        assert_eq!(change_for_new_deal("golf", false), None);
        set_for_test(Policy::PerGame);
        remember("golf", true);
        assert_eq!(change_for_new_deal("golf", false), Some(true));
        assert_eq!(change_for_new_deal("golf", true), None);
    }

    #[test]
    fn start_off_always_starts_off() {
        set_for_test(Policy::StartOff);
        assert!(!new_deal_choice("golf", true));
    }

    #[test]
    fn per_patience_remembers_its_own_choice_and_falls_back_to_the_inherited_one() {
        set_for_test(Policy::PerGame);
        assert!(new_deal_choice("golf", true), "no memory yet: inherit");
        remember("golf", false);
        remember("freecell", true);
        assert!(!new_deal_choice("golf", true));
        assert!(new_deal_choice("freecell", false));
        assert!(new_deal_choice("yukon", true));
    }

    #[test]
    fn policies_cycle_and_the_file_round_trips() -> io::Result<()> {
        let mut seen = vec![Policy::Keep];
        let mut p = Policy::Keep.next();
        while p != Policy::Keep {
            seen.push(p);
            p = p.next();
        }
        assert_eq!(seen, Policy::ALL);
        let dir = std::env::temp_dir().join(format!("solgame-auto-{}", std::process::id()));
        let path = dir.join("auto-start.conf");
        let memory = BTreeMap::from([("golf".to_string(), false), ("yukon".to_string(), true)]);
        write(&path, Policy::PerGame, &memory)?;
        assert_eq!(read(&path), Some((Policy::PerGame, memory)));
        std::fs::write(&path, "solgame-auto-start-v1\nwarp\n")?;
        assert_eq!(read(&path), None);
        // Unreadable memory lines are skipped without losing the policy.
        std::fs::write(
            &path,
            "solgame-auto-start-v1\nstart-off\n\n# hi\ngolf=on\nyukon=maybe\n",
        )?;
        assert_eq!(
            read(&path),
            Some((
                Policy::StartOff,
                BTreeMap::from([("golf".to_string(), true)])
            ))
        );
        std::fs::remove_dir_all(dir)
    }
}
