use super::*;
use crate::history::{Attempt, Deal, History, RecordedScore};
use crate::spec_game::SpecGame;
use solgame_core::{
    engine::{registry, Game as _},
    scoring::Natural,
};

/// An installation of its own, removed at the end.
struct Home(Folders);

impl Home {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("solgame-backup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        Self(Folders {
            data: root.join("data"),
            config: root.join("config"),
        })
    }
    fn history(&self) -> History {
        History::new(self.0.path(HISTORY))
    }
    fn put(&self, name: &str, text: impl AsRef<[u8]>) {
        let path = self.0.path(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    fn text(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.path(name)).unwrap()
    }
    fn save(&self, name: &str) -> SaveGame {
        SaveGame::decode(&std::fs::read(self.0.path(name)).unwrap()).unwrap()
    }
    /// Through the file and a restart, as the player does it.
    fn import(&self, backup: &Backup) -> Summary {
        let backup = Backup::decode(&backup.encode()).unwrap();
        self.0.stage(&backup).unwrap();
        let summary = self.0.apply_staged().unwrap().unwrap();
        assert!(self.0.apply_staged().is_none(), "applied once");
        summary
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.0.data.parent().unwrap());
    }
}

fn attempt(id: &str, seed: u64) -> Attempt {
    Attempt::start(Deal {
        variant: SpecGame::from_game_id(id).unwrap(),
        shuffle_version: 1,
        seed,
    })
}

fn left(id: &str, seed: u64, points: i64) -> Win {
    let mut record = attempt(id, seed).progress(9);
    record.score = Some(RecordedScore::Natural(Natural::Home, points));
    record
}

fn played(id: &str, attempt: AttemptId, elapsed_ms: u64) -> SaveGame {
    let mut game = registry::lookup_str(id).unwrap().start(5).unwrap();
    let action = game.legal_actions()[0];
    game.apply(action).unwrap();
    SaveGame {
        deal: game.deal_id(),
        attempt: attempt.to_bytes(),
        elapsed_ms,
        standard_score: false,
        actions: vec![action],
    }
}

fn filled(name: &str) -> Home {
    let home = Home::new(name);
    let history = home.history();
    let win = attempt("freecell", 1).won(80);
    history.record(win).unwrap();
    let old = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let file = std::fs::File::options()
        .write(true)
        .open(home.0.path(HISTORY).join(win.attempt.key()))
        .unwrap();
    file.set_modified(old).unwrap();
    history.record_lost(left("yukon", 2, 45)).unwrap();
    history.record_abandoned(left("freecell", 3, 100)).unwrap();
    home.put(
        "data/saves/freecell.bin",
        played("freecell", AttemptId::new(), 10).encode().unwrap(),
    );
    home.put("config/view.conf", "zoom=150\n");
    home.put("config/appearance.conf", "table=felt\n");
    home.put("config/notes/freecell@5.txt", "Börja med esset");
    home.put(
        "config/favorites.conf",
        "solgame-favorites-v1\nfreecell\nyukon\n",
    );
    home.put(
        "config/own-rules.conf",
        "solgame-own-rules-v1\nfreecell--ek\tKings\n",
    );
    // Not the player's: never exported.
    home.put("config/copied.txt", "x");
    home.put("config/last-game", "x");
    home.put("data/history-v1/native/.scratch.tmp", "x");
    home
}

#[test]
fn an_import_keeps_a_local_note_published_after_the_missing_file_check() -> io::Result<()> {
    let home = Home::new("late-note");
    let name = "config/notes/freecell@5.txt";
    let incoming = Kept {
        bytes: b"from backup".to_vec(),
        modified: UNIX_EPOCH + Duration::from_secs(1_700_000_000),
    };
    assert!(!home.0.exists(name));
    // The local writer wins in the exact gap between checking and publishing.
    home.put(name, "local");
    let local_date = fs::storage().modified(&home.0.path(name))?;
    home.0.write_missing(name, &incoming)?;
    assert_eq!(home.text(name), "local");
    assert_eq!(fs::storage().modified(&home.0.path(name))?, local_date);
    // A non-directory ancestor is not a successful collision at the destination.
    home.put("data/history-v1", "blocked");
    assert!(home
        .0
        .write_missing("data/history-v1/native/record", &incoming)
        .is_err());
    Ok(())
}

#[test]
fn a_fresh_installation_gets_the_same_statistics_and_settings() {
    let (from, to) = (filled("from"), Home::new("to"));
    let table = played("yukon", AttemptId::new(), 20);
    let backup = from.0.backup(Some(&table)).unwrap();
    let summary = to.import(&backup);
    assert_eq!(
        summary,
        Summary {
            deals: 3,
            new_deals: 3,
            unfinished: 2,
            outdated: 0,
            notes: 1,
            settings: true,
            favourites: 2,
            own_rules: 1,
        }
    );
    let (a, b) = (
        from.history().summary().unwrap(),
        to.history().summary().unwrap(),
    );
    assert_eq!(a.total, b.total, "including the date of the last win");
    let game = SpecGame::from_game_id("freecell").unwrap();
    assert_eq!(a.for_variant(game), b.for_variant(game));
    assert_eq!(a.overall(), b.overall());
    // The deal on the table waits in its game's slot.
    assert_eq!(to.save("data/saves/yukon.bin"), table);
    let mut expected = from.0.backup(None).unwrap().files;
    let mut found = to.0.backup(None).unwrap().files;
    found.remove("data/saves/yukon.bin").unwrap();
    for file in expected.values_mut().chain(found.values_mut()) {
        file.modified = UNIX_EPOCH;
    }
    assert_eq!(expected, found);
    assert!(!to.0.path("config/copied.txt").exists());
}

#[test]
fn importing_twice_or_back_counts_no_deal_twice() {
    let (one, two) = (filled("one"), filled("two"));
    let first = one.0.backup(None).unwrap();
    assert_eq!(two.import(&first).new_deals, 3);
    assert_eq!(two.import(&first).new_deals, 0);
    assert_eq!(two.history().summary().unwrap().total.played(), 6);
    one.import(&two.0.backup(None).unwrap());
    assert_eq!(one.history().summary().unwrap().total.played(), 6);
}

#[test]
fn settings_are_replaced_lists_joined_and_notes_kept() {
    let (from, to) = (filled("lists"), Home::new("joined"));
    to.put("config/view.conf", "zoom=200\n");
    to.put(
        "config/favorites.conf",
        "solgame-favorites-v1\ngolf\nfreecell\n",
    );
    to.put(
        "config/own-rules.conf",
        "solgame-own-rules-v1\nfreecell--ek\tMine\n",
    );
    to.put("config/notes/freecell@5.txt", "My note");
    to.import(&from.0.backup(None).unwrap());
    assert_eq!(to.text("config/view.conf"), "zoom=150\n");
    assert_eq!(
        to.text("config/favorites.conf"),
        "solgame-favorites-v1\ngolf\nfreecell\nyukon\n"
    );
    assert_eq!(
        to.text("config/own-rules.conf"),
        "solgame-own-rules-v1\nfreecell--ek\tMine\n"
    );
    assert_eq!(to.text("config/notes/freecell@5.txt"), "My note");
    // What was here can be brought back.
    let before = Backup::decode(&std::fs::read(to.0.before_import()).unwrap()).unwrap();
    to.import(&before);
    assert_eq!(to.text("config/view.conf"), "zoom=200\n");
}

#[test]
fn a_deal_continues_where_it_was_played_longest_and_never_after_its_win() {
    let (from, to) = (Home::new("longer"), Home::new("shorter"));
    let slot = "data/saves/freecell.bin";
    let id = AttemptId::new();
    let long = played("freecell", id, 90);
    to.put(slot, played("freecell", id, 30).encode().unwrap());
    from.put(slot, long.encode().unwrap());
    to.import(&from.0.backup(None).unwrap());
    assert_eq!(to.save(slot), long);
    from.import(&to.0.backup(None).unwrap());
    assert_eq!(from.save(slot), long);

    // Another deal of the game keeps its place; the one on the table goes to
    // the manual save, and with that taken too nothing here is lost.
    let (second, third) = (
        played("freecell", AttemptId::new(), 5),
        played("freecell", AttemptId::new(), 6),
    );
    to.import(&Home::new("empty").0.backup(Some(&second)).unwrap());
    to.import(&Home::new("empty").0.backup(Some(&third)).unwrap());
    assert_eq!(to.save(slot), long);
    assert_eq!(to.save(CHECKPOINT), second);

    // Won on the other computer: the unfinished copy here goes.
    let mut won = attempt("freecell", 5).won(60);
    won.attempt = id;
    from.history().record(won).unwrap();
    let backup = from.0.backup(None).unwrap();
    assert!(backup.files.contains_key(slot), "left there by the test");
    to.import(&backup);
    assert!(!to.0.path(slot).exists());
}

#[test]
fn every_save_of_a_deal_moves_on() {
    let (from, to) = (Home::new("on-from"), Home::new("on-to"));
    let id = AttemptId::new();
    for name in [CHECKPOINT, TABLE] {
        to.put(name, played("freecell", id, 30).encode().unwrap());
    }
    let long = played("freecell", id, 90);
    to.import(&from.0.backup(Some(&long)).unwrap());
    assert_eq!(to.save(CHECKPOINT), long);
    assert_eq!(to.save(TABLE), long);
}

#[test]
fn a_score_from_playing_on_replaces_the_older_one() {
    let (from, to) = (Home::new("score-from"), Home::new("score-to"));
    let mut record = left("freecell", 3, 45);
    to.history().record_abandoned(record).unwrap();
    let name = format!("{HISTORY}abandoned/{}", record.attempt.key());
    let old = to.0.backup(None).unwrap();
    record.score = Some(RecordedScore::Natural(Natural::Home, 100));
    from.history().record_abandoned(record).unwrap();
    let mut new = from.0.backup(None).unwrap();
    let later = old.files[&name].modified + Duration::from_secs(60);
    new.files.get_mut(&name).unwrap().modified = later;
    to.import(&new);
    assert_eq!(to.text(&name), from.text(&name));
    to.import(&old);
    assert_eq!(to.text(&name), from.text(&name), "the older one stays out");
}

#[test]
fn a_deal_with_older_rules_is_left_out_and_unreadable_files_here_stay() {
    let (from, to) = (filled("older-rules"), Home::new("unreadable"));
    let mut backup = from.0.backup(None).unwrap();
    let mut save = played("yukon", AttemptId::new(), 5);
    save.deal.rules_revision += 1;
    let (modified, bytes) = (UNIX_EPOCH, save.encode().unwrap());
    let name = "data/saves/yukon.bin";
    backup.files.insert(name.into(), Kept { modified, bytes });
    to.put("config/favorites.conf", "solgame-favorites-v9\ngolf\n");
    to.put("config/view.conf", b"\xff");
    let read = Backup::decode(&backup.encode()).unwrap();
    let summary = read.compare(&to.0.backup(None).unwrap()).unwrap();
    assert_eq!((summary.unfinished, summary.outdated), (1, 1));
    let summary = to.import(&read);
    assert_eq!(summary.new_deals, 3);
    assert!(!to.0.path(name).exists());
    assert_eq!(
        to.text("config/favorites.conf"),
        "solgame-favorites-v9\ngolf\n"
    );
    assert_eq!(
        std::fs::read(to.0.path("config/view.conf")).unwrap(),
        b"\xff"
    );
}

#[test]
fn a_damaged_newer_or_foreign_file_is_refused() {
    let home = filled("refused");
    let good = home.0.backup(None).unwrap();
    let bytes = good.encode();
    assert_eq!(
        Backup::decode(&bytes).unwrap().files.len(),
        good.files.len()
    );
    assert_eq!(Backup::decode(b"PK\x03\x04"), Err(Error::NotABackup));
    assert_eq!(Backup::decode(b""), Err(Error::NotABackup));
    assert_eq!(Backup::decode(b"SOLGAME-BACKUP-2\n"), Err(Error::Newer));
    for end in MAGIC.len()..bytes.len() {
        assert_eq!(Backup::decode(&bytes[..end]), Err(Error::Damaged));
    }
    for at in (MAGIC.len()..bytes.len()).step_by(7) {
        let mut broken = bytes.clone();
        broken[at] ^= 4;
        assert_eq!(Backup::decode(&broken), Err(Error::Damaged));
    }
    // A valid checksum does not make a name or a content acceptable.
    for (name, content) in [
        ("data/../../.bashrc", "x"),
        ("data/saves/../x.bin", "x"),
        ("config/notes/../view.conf", "x"),
        ("config/last-game", "x"),
        ("/etc/passwd", "x"),
        ("data/saves/freecell.bin", "x"),
        ("config/favorites.conf", "solgame-favorites-v2\n"),
    ] {
        let mut backup = good.clone();
        let (modified, bytes) = (UNIX_EPOCH, content.into());
        backup.files.insert(name.into(), Kept { modified, bytes });
        assert_eq!(
            Backup::decode(&backup.encode()),
            Err(Error::Newer),
            "{name}"
        );
    }
    // A staged file that went bad changes nothing and does not come back.
    std::fs::write(home.0.data.join(STAGED), &bytes[..bytes.len() - 1]).unwrap();
    assert!(home.0.apply_staged().unwrap().is_err());
    assert!(home.0.apply_staged().is_none());
    assert_eq!(home.0.backup(None).unwrap().files, good.files);
}

#[test]
fn own_pictures_come_along() {
    let (from, to) = (Home::new("pictures-from"), Home::new("pictures-to"));
    // Larger than any setting may be.
    let picture = vec![7; MAX_SETTING + 1];
    from.put("config/own-table.picture", &picture);
    from.put("config/own-back.picture", "");
    let backup = from.0.backup(None).unwrap();
    to.import(&backup);
    let stored = |name| std::fs::read(to.0.path(name));
    assert_eq!(stored("config/own-table.picture").unwrap(), picture);
    assert!(stored("config/own-back.picture").is_err());
}
