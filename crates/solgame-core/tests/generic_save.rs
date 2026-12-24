//! The generic save format: round trips for every registered game, plus
//! rejection of corrupt, truncated, stale and illegal files.
use solgame_core::engine::{
    registry,
    save::{SaveError, SaveGame, MAGIC, MAX_ACTIONS},
    Action, DealId, Game as _, GameId, Outcome, ZoneId,
};

struct Lcg(u64);
impl Lcg {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

/// Play `steps` random legal actions on a fresh deal; stop before winning.
fn playout(
    entry: &registry::Entry,
    seed: u64,
    steps: usize,
) -> (SaveGame, solgame_core::engine::RuleGame) {
    let mut game = entry.start(seed).unwrap();
    let mut save = SaveGame::new(entry.spec().deal_id(seed));
    save.attempt = vec![7; 28];
    save.elapsed_ms = 12_345;
    let mut rng = Lcg(seed ^ 0x5eed);
    for _ in 0..steps {
        let actions = game.legal_actions();
        if actions.is_empty() {
            break;
        }
        let a = actions[rng.below(actions.len())];
        let mut next = game.clone();
        next.apply(a).unwrap();
        if next.outcome() == Outcome::Won {
            break;
        }
        game = next;
        save.actions.push(a);
    }
    (save, game)
}

#[test]
fn every_registered_game_round_trips_and_replays_to_the_same_position() {
    for entry in registry::entries() {
        for seed in [1, 42] {
            let (save, game) = playout(entry, seed, 120);
            let bytes = save.encode().unwrap();
            assert!(bytes.starts_with(MAGIC));
            let back = SaveGame::decode(&bytes).unwrap();
            assert_eq!(back, save, "{}", entry.id());
            assert_eq!(back.replay().unwrap(), game, "{}", entry.id());
        }
    }
}

#[test]
fn every_truncation_and_every_flipped_byte_is_rejected_without_panicking() {
    let entry = registry::lookup_str("klondike-draw1").unwrap();
    let (save, _) = playout(entry, 3, 40);
    let bytes = save.encode().unwrap();
    for cut in 0..bytes.len() {
        assert!(SaveGame::decode(&bytes[..cut]).is_err(), "cut at {cut}");
    }
    for i in 0..bytes.len() {
        let mut bad = bytes.clone();
        bad[i] ^= 0x40;
        assert!(SaveGame::decode(&bad).is_err(), "flip at {i}");
    }
    let mut too_long = save.clone();
    too_long.attempt = vec![0; 33];
    assert!(too_long.encode().is_err());
    let mut long = bytes.clone();
    long.push(0);
    assert!(SaveGame::decode(&long).is_err());
}

#[test]
fn stale_unknown_and_illegal_saves_are_refused_not_guessed() {
    let entry = registry::lookup_str("freecell").unwrap();
    let (save, _) = playout(entry, 9, 30);

    let mut stale = save.clone();
    stale.deal.rules_revision += 1;
    assert!(matches!(
        stale.replay(),
        Err(SaveError::RevisionMismatch(_))
    ));
    let mut shuffled = save.clone();
    shuffled.deal.shuffle_revision += 1;
    assert!(matches!(
        shuffled.replay(),
        Err(SaveError::RevisionMismatch(_))
    ));

    let mut unknown = save.clone();
    unknown.deal = DealId {
        game: GameId::new("no-such-game"),
        ..unknown.deal
    };
    assert!(matches!(unknown.replay(), Err(SaveError::UnknownGame(_))));

    let mut illegal = save.clone();
    illegal.actions.push(Action::Move {
        from: ZoneId(0),
        count: 1,
        to: ZoneId(0),
    });
    assert_eq!(
        illegal.replay().unwrap_err(),
        SaveError::IllegalAction(save.actions.len())
    );
    let mut garbage = save.clone();
    garbage.actions = vec![Action::Remove(ZoneId(999))];
    assert!(garbage.replay().is_err());
}

#[test]
fn limits_and_future_schemas_are_enforced() {
    let entry = registry::lookup_str("klondike-draw1").unwrap();
    let mut save = SaveGame::new(entry.spec().deal_id(1));
    save.actions = vec![Action::Draw; MAX_ACTIONS + 1];
    assert_eq!(save.encode(), Err(SaveError::TooManyActions));
    save.actions.truncate(MAX_ACTIONS);
    assert!(save.encode().is_ok());

    let mut bytes = SaveGame::new(entry.spec().deal_id(1)).encode().unwrap();
    // Bump the schema (first body u16) and fix up the checksum the honest way: re-encode by hand.
    let body_start = MAGIC.len() + 8;
    bytes[body_start] = 3;
    let crc = {
        let mut crc = !0u32;
        for &b in &bytes[body_start..] {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = (crc >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(crc & 1));
            }
        }
        !crc
    };
    bytes[MAGIC.len() + 4..MAGIC.len() + 8].copy_from_slice(&crc.to_le_bytes());
    assert_eq!(
        SaveGame::decode(&bytes),
        Err(SaveError::UnsupportedSchema(3))
    );
    assert_eq!(
        SaveGame::decode(b"SOLGAME-RESUME-2\n"),
        Err(SaveError::NotASave)
    );
}

#[test]
fn redo_reproduces_every_registered_playout() {
    // Memory games have no undo.
    for entry in registry::entries().iter().filter(|e| !e.spec().is_memory()) {
        for seed in [1, 42] {
            let (save, mut game) = playout(entry, seed, 120);
            let end = game.clone();
            for _ in &save.actions {
                assert!(game.undo());
            }
            assert!(!game.undo());
            for _ in &save.actions {
                assert!(game.can_redo());
                assert!(game.redo());
            }
            assert_eq!(game, end, "{}", entry.id());
            assert!(!game.redo());
            if let Some(&last) = save.actions.last() {
                assert!(game.undo());
                game.apply(last).unwrap();
                assert!(!game.can_redo());
            }
        }
    }
}

#[test]
fn stuck_never_hides_a_useful_action_in_registered_deals() {
    for entry in registry::entries() {
        for seed in [1, 42] {
            let mut game = entry.start(seed).unwrap();
            let mut rng = Lcg(seed);
            for _ in 0..36 {
                let actions = game.legal_actions();
                if actions.iter().any(|&a| a != Action::Draw) || game.outcome() == Outcome::Won {
                    assert!(!game.is_stuck(), "{} seed {seed}", entry.id());
                } else if actions.is_empty() {
                    assert!(game.is_stuck());
                }
                if actions.is_empty() {
                    break;
                }
                game.apply(actions[rng.below(actions.len())]).unwrap();
            }
        }
    }
}

#[test]
fn old_unscored_checkpoint_bytes_are_preserved_exactly() {
    // Literal pre-scoring schema 1: a fresh Draw 1, seed 1 checkpoint.
    const V1: &[u8] = &[
        83, 79, 76, 71, 65, 77, 69, 45, 83, 65, 86, 69, 45, 51, 10, 41, 0, 0, 0, 132, 216, 60, 21,
        1, 0, 14, 107, 108, 111, 110, 100, 105, 107, 101, 45, 100, 114, 97, 119, 49, 1, 0, 1, 1, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    let decoded = SaveGame::decode(V1).unwrap();
    assert!(!decoded.standard_score);
    assert_eq!(decoded.encode().unwrap(), V1);
}

#[test]
fn scored_save_checks_its_marker_and_game_profile() {
    let entry = registry::lookup_str("klondike-draw1").unwrap();
    let mut save = SaveGame::new(entry.spec().deal_id(5));
    save.standard_score = true;
    save.actions.push(Action::Draw);
    let mut bytes = save.encode().unwrap();
    assert_eq!(SaveGame::decode(&bytes).unwrap(), save);
    *bytes.last_mut().unwrap() = 0xff;
    let mut crc = !0u32;
    for &byte in &bytes[MAGIC.len() + 8..] {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    bytes[MAGIC.len() + 4..MAGIC.len() + 8].copy_from_slice(&(!crc).to_le_bytes());
    assert_eq!(
        SaveGame::decode(&bytes),
        Err(SaveError::Malformed("unknown scoring mode"))
    );
    save.deal = registry::lookup_str("golf-non-wrapping")
        .unwrap()
        .spec()
        .deal_id(5);
    assert!(matches!(save.encode(), Err(SaveError::Malformed(_))));
    assert!(matches!(save.replay(), Err(SaveError::Malformed(_))));
}
