//! A built-in game with the player's own rules, from play to storage.
use solgame_app::spec_game::SpecGame;
use solgame_app::{
    generic_board::GenericBoard,
    generic_table::GenericTable,
    history::{Attempt, Deal, History},
    resume::Store,
};
use solgame_core::engine::{
    house_rules::{self, EmptyColumns, HouseRules, Together},
    registry, Action, Game as _, ZoneId, ZoneRole,
};

const OWN: &str = "klondike-draw1--d2-r1";

fn scratch(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("solgame-own-rules-{name}-{}", std::process::id()))
}

#[test]
fn an_unfinished_deal_reloads_from_its_own_slot_with_its_own_rules() -> std::io::Result<()> {
    let dir = scratch("save");
    let mut table = GenericTable::new(OWN, 5)?;
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    // Twelve draws of two, one redeal, and twelve more.
    for _ in 0..25 {
        table.draw();
    }
    assert_eq!(table.game.zone(waste).len(), 24);
    assert!(!table.game.can_apply(Action::Draw));

    let slot = Store::in_dir(&dir, OWN)?;
    slot.save_generic(&table.save()?)?;
    assert!(!Store::in_dir(&dir, "klondike-draw1")?.exists());
    let Some(save) = slot.load()? else {
        panic!("the slot holds the deal");
    };
    let restored = GenericTable::from_save(save, &History::new(dir.join("history")))?;
    assert_eq!(restored.variant(), table.variant());
    assert_eq!(restored.game.deal_id(), table.game.deal_id());
    assert!(!restored.game.can_apply(Action::Draw));
    std::fs::remove_dir_all(dir)
}

#[test]
fn history_keeps_the_rules_a_deal_was_played_with() -> std::io::Result<()> {
    let dir = scratch("history");
    let variant = SpecGame::from_game_id(OWN).unwrap();
    let deal = Deal {
        variant,
        shuffle_version: 1,
        seed: 5,
    };
    let history = History::new(dir.clone());
    history.record(Attempt::start(deal).won(80))?;
    // Read by a fresh handle, as after a restart.
    let read = History::new(dir.clone()).recent()?;
    assert_eq!(read[0].deal, deal);
    assert_eq!(read[0].deal.variant.title(), "Klondike: draw 2, 1 redeal");
    std::fs::remove_dir_all(dir)
}

/// Every game that takes own rules, including those with a table of their own.
#[test]
fn the_shared_board_has_a_place_for_every_pile() {
    let mut problems = Vec::new();
    for entry in registry::entries() {
        let own = HouseRules::of(entry.spec());
        let changes = HouseRules {
            draw: own.draw.map(|draw| if draw == 2 { 4 } else { 2 }),
            redeals: None,
            empty: own.empty.map(|empty| match empty {
                EmptyColumns::Nothing => EmptyColumns::Any,
                _ => EmptyColumns::Nothing,
            }),
            build: own.build.and_then(|build| {
                let mut choices = house_rules::build_choices(entry.spec()).into_iter();
                choices.find(|&choice| choice != build)
            }),
            together: own.together.map(|together| match together {
                Together::Runs => Together::One,
                _ => Together::Runs,
            }),
            ..HouseRules::default()
        };
        if changes.is_empty() {
            continue;
        }
        let id = changes.apply(entry.id().as_str()).unwrap().id().as_str();
        let table = GenericTable::new(id, 5).unwrap();
        let board = GenericBoard::for_game(&table.game);
        let zones = &table.game.spec().zones;
        let slots: Vec<_> = (0..zones.len())
            .map(|i| board.slot(ZoneId(i as u16)))
            .collect();
        let built_in = GenericTable::new(entry.id().as_str(), 5).unwrap();
        let original = GenericBoard::for_game(&built_in.game);
        for (i, slot) in slots.iter().enumerate() {
            // Piles that the built-in shared table hides may stay hidden.
            if slot.is_none() && original.slot(ZoneId(i as u16)).is_some() {
                problems.push(format!("{id}: no place for {}", zones[i].name));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn a_game_sorted_into_columns_keeps_one_for_every_run() {
    let playable = |columns| registry::lookup_str(&format!("brown-recluse--c{columns}")).is_some();
    assert!(!playable(7), "eight runs need eight columns");
    assert!(playable(8));
    assert!(playable(12));
}
