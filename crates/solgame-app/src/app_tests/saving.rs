use super::*;

#[test]
fn catalog_and_series_share_the_post_switch_reset() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-switch-ui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let history = Ok(History::new(dir.join("history")));
    let slot = |id: &str| Store::in_dir(&dir.join("saves"), id);
    let mut table = GenericTable::new("klondike-draw1", 5)?;
    table.draw();
    let mut ui = DealSwitchUi {
        open_attempt: Some(table.attempt_state()),
        confirm: Some(Action::New),
        history_save_failed: true,
        ..Default::default()
    };
    let mut motion = DealMotion::default();

    // Catalog: save the outgoing attempt, then animate and arm Auto on the new deal.
    let switched = switch_game_with_autosave(
        &mut table,
        spider_spec("freecell"),
        &history,
        false,
        &slot,
        true,
    )
    .map_err(std::io::Error::other)?;
    ui.finish_switch(switched, &mut table, &mut motion, &mut true, false, 0.);
    assert!(table.autoplay_enabled() && table.autoplay);
    assert_eq!(motion.active(), motion_speed::animated());
    assert!(ui.open_attempt.is_none() && ui.confirm.is_none() && !ui.history_save_failed);
    assert_eq!(ui.next_auto, 0.22);

    // Series: resume the very same Klondike attempt; do not animate or arm Auto.
    let previous = Some(table.attempt_state());
    ui.open_attempt = previous;
    ui.confirm = Some(Action::Restart);
    ui.history_save_failed = true;
    let play = series_dialog::Play {
        game: SpecGame::DRAW_ONE,
        seed: 5,
        given_up: false,
        scoring: None,
    };
    let switched = open_series_deal(&mut table, play, &history, false, &slot)
        .map_err(std::io::Error::other)?
        .expect("series should switch from FreeCell to the stored deal");
    assert!(switched.resumed && !switched.saved);
    ui.finish_switch(switched, &mut table, &mut motion, &mut true, false, 1.);
    assert_eq!(table.game.seed(), 5);
    assert!(table.autoplay_enabled() && !table.autoplay && !motion.active());
    assert_eq!(ui.open_attempt, previous);
    assert!(ui.confirm.is_none() && !ui.history_save_failed);
    assert_eq!(ui.next_auto, 1.22);

    // Opening the same series deal again is a no-op, not another reset.
    assert!(open_series_deal(&mut table, play, &history, false, &slot)
        .map_err(std::io::Error::other)?
        .is_none());
    std::fs::remove_dir_all(dir)
}

#[cfg(test)]
#[test]
fn vegas_options_select_the_same_catalog_game_and_restore_its_own_slot() -> std::io::Result<()> {
    use solgame_core::engine::klondike::{KLONDIKE_DRAW3, VEGAS_DRAW3};
    let dir = std::env::temp_dir().join(format!("solgame-vegas-slot-{}", std::process::id()));
    let history = Ok(History::new(dir.join("history")));
    let checkpoint = Store::new(dir.join("checkpoint"));
    let slot = |id: &str| Store::in_dir(&dir.join("slots"), id);
    let mut table = GenericTable::classic(DrawProfile::Three, 5, ScoringMode::Vegas)?;
    let variant = catalog_for_table(&table);
    assert_eq!(variant, SpecGame::DRAW_THREE);
    assert_eq!(
        deal_picker::current_identity(variant, table.game.seed(), table.scoring_mode()),
        "Klondike Vegas · Draw 3 #5"
    );
    table.set_next_scoring(ScoringMode::Standard);
    assert_eq!(
        deal_picker::current_identity(variant, table.game.seed(), table.scoring_mode()),
        "Klondike Vegas · Draw 3 #5"
    );
    assert_eq!(
        deal_picker::next_title(variant, table.next_scoring()),
        "Klondike Standard · Draw 3"
    );

    assert!(active_rules(SpecGame::DRAW_THREE, table.scoring_mode())
        .stock
        .contains("three passes"));
    table.draw();
    let vegas = table.save()?;
    assert_eq!(vegas.deal.game.as_str(), VEGAS_DRAW3);
    checkpoint.save_generic(&vegas)?;
    let change = switch_game_with_autosave(
        &mut table,
        spider_spec("freecell"),
        &history,
        false,
        &slot,
        true,
    )
    .unwrap();
    assert!(change.saved && !change.resumed);
    let free_variant = catalog_for_table(&table);
    assert_eq!(
        deal_picker::current_identity(free_variant, table.game.seed(), table.scoring_mode()),
        format!("{} #{}", free_variant.title(), table.game.seed())
    );
    assert!(slot(VEGAS_DRAW3)?.exists());
    assert!(!slot(KLONDIKE_DRAW3)?.exists());
    table.set_next_scoring(ScoringMode::Standard);
    let change = switch_game_with_autosave(
        &mut table,
        SpecGame::DRAW_THREE,
        &history,
        false,
        &slot,
        true,
    )
    .unwrap();
    assert!(!change.resumed);
    assert_eq!(table.scoring_mode(), ScoringMode::Standard);
    assert_eq!(table.save()?.deal.game.as_str(), KLONDIKE_DRAW3);
    let classic = GenericTable::classic(DrawProfile::Three, 5, ScoringMode::Standard)?;
    assert_eq!(
        deal_picker::current_identity(variant, classic.game.seed(), classic.scoring_mode()),
        format!("{} #5", variant.title())
    );
    assert!(slot(VEGAS_DRAW3)?.exists());

    PreparedCheckpoint::load(&checkpoint, &history, false)
        .map_err(std::io::Error::other)?
        .install(&mut table);
    assert_eq!(table.scoring_mode(), ScoringMode::Vegas);
    assert_eq!(table.next_scoring(), ScoringMode::Standard);
    assert_eq!(table.save()?.attempt, vegas.attempt);

    table.set_next_scoring(ScoringMode::Vegas);
    assert_eq!(
        deal_picker::next_title(variant, table.next_scoring()),
        "Klondike Vegas · Draw 3"
    );
    launch_deal(&mut table, SpecGame::from_id("klondike-draw3").unwrap(), 77).unwrap();
    assert_eq!(table.save()?.deal.game.as_str(), VEGAS_DRAW3);
    assert_eq!(table.game.seed(), 77);
    let _ = switch_game_with_autosave(
        &mut table,
        spider_spec("freecell"),
        &history,
        false,
        &slot,
        true,
    )
    .unwrap();
    let change = switch_game_with_autosave(
        &mut table,
        SpecGame::DRAW_THREE,
        &history,
        false,
        &slot,
        true,
    )
    .unwrap();
    assert!(change.resumed);
    assert_eq!(table.save()?.attempt, vegas.attempt);
    assert!(!slot(VEGAS_DRAW3)?.exists());
    std::fs::remove_dir_all(dir)
}

#[cfg(test)]
#[test]
fn returning_to_a_mark_restores_that_position_keeps_the_attempt_and_swaps_back(
) -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-mark-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let history = Ok(History::new(dir.join("history")));
    let mut table = GenericTable::new("klondike-draw1", 5).unwrap();
    let save = |table: &GenericTable| current_save(table).unwrap();
    table.draw();
    let attempt = table.attempt_state().0;
    let marked = save(&table);
    assert_eq!(marked.actions.len(), 1);
    // A branch: two more stock draws after the mark.
    table.draw();
    table.draw();
    let branch = save(&table);
    assert_eq!(branch.actions.len(), 3);
    // Return to the mark: the same attempt, the marked position, Undo and Redo still work.
    let restore = |table: &mut GenericTable, saved: solgame_core::engine::save::SaveGame| {
        PreparedCheckpoint::prepare(saved, &history, false)
            .unwrap()
            .install(table);
    };
    let resuming = std::time::Instant::now();
    restore(&mut table, marked.clone());
    autosave::assert_resumed_save(save(&table), &marked, resuming);
    assert_eq!(table.attempt_state().0, attempt);
    table.undo();
    assert_eq!(save(&table).actions.len(), 0);
    table.redo();
    autosave::assert_resumed_save(save(&table), &marked, resuming);
    // Returning again swaps back to where the branch was.
    let resuming = std::time::Instant::now();
    restore(&mut table, branch.clone());
    autosave::assert_resumed_save(save(&table), &branch, resuming);
    assert_eq!(table.attempt_state().0, attempt);
    // No result was written for any of this.
    assert!(history.as_ref().unwrap().attempts(None)?.is_empty());
    let _ = std::fs::remove_dir_all(dir);
    Ok(())
}

#[cfg(test)]
#[test]
fn switching_games_keeps_each_deal_in_its_own_slot_and_never_abandons_it() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-autosave-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let history = Ok(History::new(dir.join("history")));
    let slot = |id: &str| Store::in_dir(&dir.join("saves"), id);
    let mut table = GenericTable::new("klondike-draw1", 5).unwrap();
    let numbers = deal_number::ScriptedDealNumbers::new([4, 97]);
    macro_rules! go {
        ($variant:expr) => {
            switch_game_with_autosave_using(
                &numbers, &mut table, $variant, &history, false, &slot, true,
            )
            .unwrap()
        };
    }
    // Klondike with one real move (a stock draw), then on to FreeCell. Its
    // clock keeps running until the switch saves it.
    table.draw();
    let running = std::time::Instant::now();
    let klondike = current_save(&table).unwrap();
    assert_eq!(klondike.actions.len(), 1);
    let first = go!(spider_spec("freecell"));
    assert_eq!(
        first,
        SwitchOutcome {
            saved: true,
            resumed: false
        }
    );
    assert_eq!(table.game.spec().id.as_str(), "freecell");
    assert_eq!(table.game.seed(), 6); // The scripted sample collided with #5.
    assert!(slot(klondike.deal.game.as_str())?.exists());
    // An untouched deal is not worth keeping.
    let second = go!(SpecGame::DRAW_ONE);
    assert_eq!(
        second,
        SwitchOutcome {
            saved: false,
            resumed: true
        }
    );
    assert_eq!(numbers.remaining(), 1);
    let back = current_save(&table).unwrap();
    // The same deal, actions and attempt come back.
    autosave::assert_resumed_save(back, &klondike, running);
    assert_eq!(table.game.spec().id.as_str(), "klondike-draw1");
    assert!(
        !slot(klondike.deal.game.as_str())?.exists(),
        "resumed slot is cleared"
    );
    // Choosing the game already on the table is a fresh deal, not a resume.
    let same = go!(SpecGame::DRAW_ONE);
    assert_eq!(same, SwitchOutcome::default());
    assert_eq!(table.game.seed(), 98);
    assert_eq!(numbers.remaining(), 0);
    assert_ne!(current_save(&table).unwrap(), klondike);
    assert!(Store::in_dir(&dir, "../escape").is_err());
    std::fs::remove_dir_all(dir)
}

#[cfg(test)]
#[test]
fn continuing_the_game_on_the_table_never_loses_a_deal() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-continue-same-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let history = Ok(History::new(dir.join("history")));
    let slot = |id: &str| Store::in_dir(&dir, id);
    let drawn = |game, seed| {
        let mut table = GenericTable::new(game, seed).unwrap();
        table.draw();
        table
    };
    let klondike = |seed| drawn("klondike-draw1", seed);
    let golf = |seed| drawn("golf-non-wrapping", seed);
    let pairs = [
        (SpecGame::DRAW_ONE, klondike(5), klondike(6)),
        (spider_spec("golf-non-wrapping"), golf(5), golf(6)),
    ];
    for (variant, mut table, other) in pairs {
        let go = |table: &mut GenericTable| {
            switch_game_with_autosave(table, variant, &history, false, &slot, true).unwrap()
        };
        let mine = current_save(&table).unwrap();
        let theirs = current_save(&other).unwrap();
        let game = mine.deal.game.as_str();
        let slot = slot(game)?;
        let stored = || match slot.load().unwrap() {
            Some(save) => save.attempt,
            _ => panic!("the slot is empty"),
        };

        // As after a launch: the slot still holds the deal on the table.
        slot.save_generic(&mine)?;
        assert!(go(&mut table).resumed);
        let now = current_save(&table).unwrap();
        assert_eq!(
            (now.attempt, now.actions),
            (mine.attempt.clone(), mine.actions.clone())
        );

        // Another deal of the same game changes places with it, and back.
        slot.save_generic(&theirs)?;
        for (on_table, in_slot) in [(&theirs, &mine), (&mine, &theirs)] {
            let change = go(&mut table);
            assert!(change.saved && change.resumed);
            assert_eq!(current_save(&table).unwrap().attempt, on_table.attempt);
            assert_eq!(stored(), in_slot.attempt);
        }

        // Ending the deal on the table leaves the other one saved.
        let attempt = table.attempt_state().0;
        autosave::discard_attempt(&slot, game, attempt).unwrap();
        assert_eq!(stored(), theirs.attempt);
        autosave::discard_attempt(&slot, game, other.attempt_state().0).unwrap();
        assert!(!slot.exists());
    }
    std::fs::remove_dir_all(dir)
}

#[test]
fn a_chosen_deal_replaces_a_saved_one_only_when_chosen_twice() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-chosen-deal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let history = Ok(History::new(dir.join("history")));
    let slot = |id: &str| Store::in_dir(&dir, id);
    let mut golf = GenericTable::new("golf-non-wrapping", 6).unwrap();
    golf.draw();
    let saved = current_save(&golf).unwrap();
    let golf_slot = slot("golf-non-wrapping")?;
    golf_slot.save_generic(&saved)?;
    let mut table = GenericTable::new("klondike-draw1", 5).unwrap();
    table.draw();
    let klondike = current_save(&table).unwrap();
    let mut asked = None;
    let mut choose = |table: &mut GenericTable, seed, confirmed| {
        let deal = (spider_spec("golf-non-wrapping"), seed, None);
        open_chosen_deal(table, deal, confirmed, &mut asked, &history, false, &slot)
    };

    // The question changes nothing, and each deal is asked about by itself.
    for seed in [7, 8] {
        assert!(choose(&mut table, seed, true).is_err());
        assert_eq!(current_save(&table).unwrap().attempt, klondike.attempt);
        assert_eq!(golf_slot.load()?.unwrap().attempt, saved.attempt);
    }
    // An old answer does not hold for a deal that was saved since.
    let mut later = GenericTable::new("golf-non-wrapping", 9).unwrap();
    later.draw();
    golf_slot.save_generic(&current_save(&later).unwrap())?;
    assert!(choose(&mut table, 8, true).is_err());
    // Nor for one that was played on, or when a second deal is at risk.
    later.draw();
    golf_slot.save_generic(&current_save(&later).unwrap())?;
    assert!(choose(&mut table, 8, true).is_err());
    let mut both = GenericTable::new("golf-non-wrapping", 10).unwrap();
    both.draw();
    assert!(choose(&mut both, 8, false).unwrap_err().contains("both"));
    assert!(choose(&mut table, 8, true).is_err());
    let opened = choose(&mut table, 8, true).unwrap().unwrap();
    assert!(opened.saved && !opened.resumed);
    assert_eq!(table.game.seed(), 8);
    assert!(!golf_slot.exists());
    assert_eq!(
        slot("klondike-draw1")?.load()?.unwrap().attempt,
        klondike.attempt
    );

    // The saved deal itself goes on where it was.
    golf_slot.save_generic(&saved)?;
    assert!(choose(&mut table, 6, true).unwrap().unwrap().resumed);
    assert_eq!(current_save(&table).unwrap().attempt, saved.attempt);

    // Klondike with another kind of score is another deal.
    let mut scored = GenericTable::classic(DrawProfile::One, 5, Mode::Standard).unwrap();
    scored.draw();
    use solgame_core::scoring::Mode;
    let klondike_slot = slot("klondike-draw1")?;
    klondike_slot.save_generic(&current_save(&scored).unwrap())?;
    let mut other = GenericTable::new("golf-non-wrapping", 1).unwrap();
    let mut asked = None;
    for (scoring, resumes) in [(Mode::None, false), (Mode::Standard, true)] {
        let deal = (SpecGame::DRAW_ONE, 5, Some(scoring));
        let opened = open_chosen_deal(&mut other, deal, true, &mut asked, &history, false, &slot);
        assert_eq!(opened.is_ok(), resumes);
    }

    // Without a scoring of its own, the choice goes on whatever the setting is.
    klondike_slot.save_generic(&current_save(&scored).unwrap())?;
    let mut other = GenericTable::new("golf-non-wrapping", 1).unwrap();
    other.set_next_scoring(Mode::None);
    let deal = (SpecGame::DRAW_ONE, 5, None);
    let opened = open_chosen_deal(&mut other, deal, true, &mut asked, &history, false, &slot);
    assert!(opened.unwrap().unwrap().resumed);

    // A save that was won since is no obstacle.
    golf_slot.save_generic(&saved)?;
    let won = golf.progress();
    history.as_ref().unwrap().record(won)?;
    let deal = (won.deal.variant, 6, None);
    let mut other = GenericTable::new("klondike-draw1", 1).unwrap();
    let opened = open_chosen_deal(&mut other, deal, true, &mut asked, &history, false, &slot);
    assert!(!opened.unwrap().unwrap().resumed);
    assert_eq!((other.game.seed(), other.game.move_count()), (6, 0));

    // On the table, the calendar goes on with it and a replay starts it again.
    assert_eq!(choose(&mut table, 6, false), Ok(None));
    assert_eq!(table.game.move_count(), 1);
    assert!(choose(&mut table, 6, true).unwrap().is_some());
    assert_eq!(table.game.move_count(), 0);
    std::fs::remove_dir_all(dir)
}

#[cfg(test)]
#[test]
fn unsupported_generic_checkpoint_does_not_replace_the_current_deal() -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("solgame-reject-generic-{}", std::process::id()));
    let store = Store::new(path.join("checkpoint"));
    let history = Ok(History::new(path.join("history")));
    let mut foreign = GenericTable::new("forty-thieves", 71)?.save()?;
    foreign.deal.game = solgame_core::engine::GameId::new("unregistered-test-profile");
    let bytes = foreign.encode().map_err(std::io::Error::other)?;
    std::fs::create_dir_all(&path)?;
    std::fs::write(path.join("checkpoint"), &bytes)?;
    let mut table = GenericTable::new("klondike-draw1", 33).unwrap();
    launch_deal(&mut table, forty_thieves(), 33).unwrap();
    let before = table.save()?;
    let result = PreparedCheckpoint::load(&store, &history, false);
    assert!(result.is_err());
    if let Ok(saved) = result {
        saved.install(&mut table);
    }
    assert_eq!(table.save()?, before);
    assert_eq!(std::fs::read(path.join("checkpoint"))?, bytes);
    Ok(())
}

#[cfg(test)]
#[test]
fn forty_thieves_catalog_numbered_deal_save_resume_and_history_share_an_identity(
) -> std::io::Result<()> {
    use solgame_app::history::{Attempt, Deal};
    let root = std::env::temp_dir().join(format!("solgame-forty-launch-{}", std::process::id()));
    let history = Ok(History::new(root.join("history")));
    let store = Store::new(root.join("checkpoint"));
    let mut legacy = GenericTable::new("klondike-draw1", 0).unwrap();
    replace_catalog_deal_with(
        &deal_number::ScriptedDealNumbers::new([0]),
        &mut legacy,
        forty_thieves(),
    )
    .unwrap();
    assert_eq!(legacy.game.seed(), 1);
    launch_deal(&mut legacy, forty_thieves(), 33).unwrap();
    let active = &mut legacy;
    active.draw();
    let save = active.save()?;
    store.save_generic(&save)?;
    let saved = PreparedCheckpoint::load(&store, &history, false).map_err(std::io::Error::other)?;
    launch_deal(&mut legacy, SpecGame::from_id("freecell").unwrap(), 8).unwrap();
    assert_eq!(legacy.game.spec().id.as_str(), "freecell");
    saved.install(&mut legacy);
    let active = &legacy;
    assert_eq!(active.game.seed(), 33);
    assert_eq!(active.game.move_count(), 1);
    assert_eq!(active.save()?.attempt, save.attempt);
    let deal = Deal {
        variant: forty_thieves(),
        seed: 33,
        shuffle_version: 1,
    };
    assert_eq!(history_replay::replay_game(deal), Some(forty_thieves()));
    let win = Attempt::start(deal).won(104);
    let history = history?;
    history.record(win)?;
    assert_eq!(history.get(win.attempt)?, Some(win));
    let klondike = GenericTable::new("klondike-draw1", 71).unwrap().save()?;
    store.save_generic(&klondike)?;
    let history = Ok(history);
    let resuming = std::time::Instant::now();
    PreparedCheckpoint::load(&store, &history, false)
        .map_err(std::io::Error::other)?
        .install(&mut legacy);
    assert_eq!(legacy.game.spec().id.as_str(), "klondike-draw1");
    autosave::assert_resumed_save(legacy.save()?, &klondike, resuming);
    let mut played = GenericTable::new("freecell", 72)?;
    let first = played.game.legal_actions()[0];
    played.execute(first).unwrap();
    let encoded = played.save()?;
    launch_deal(&mut legacy, forty_thieves(), 33).unwrap();
    store.save_generic(&encoded)?;
    PreparedCheckpoint::load(&store, &history, false)
        .map_err(std::io::Error::other)?
        .install(&mut legacy);
    assert_eq!(legacy.game.seed(), 72);

    Ok(())
}

#[test]
fn own_rules_on_the_board_have_a_catalog_identity() {
    let own = GenericTable::new("klondike-draw1--d2-r1", 5).unwrap();
    assert_eq!(catalog_for_table(&own).id(), "klondike-draw1--d2-r1");
}

#[cfg(test)]
#[test]
fn two_suit_history_replay_starts_fresh_attempt_and_abandons_only_the_old_one() {
    use solgame_app::history::{Attempt, Deal};

    let mut table = GenericTable::new("spider-2suit", 73).unwrap();
    let active = &mut table;
    let untouched = active.attempt_state();
    assert!(untouched.1.is_none());
    active.draw();
    let played = active.attempt_state();
    assert_eq!(played.0, untouched.0);
    let variant = SpecGame::from_game_id("spider-2suit").unwrap();
    assert_eq!(played.1.unwrap().deal.variant, variant);
    assert!(abandoned_on_replacement(Some(played), Some(played)).is_none());

    let recorded = Attempt::start(Deal {
        variant,
        shuffle_version: SpecGame::from_id("spider-2suit").unwrap().shuffle_version(),
        seed: 777,
    })
    .won(66);
    let mut replay = history_replay::Selection::default();
    assert!(replay.request(&[recorded], true).is_none());
    let (profile, seed) = replay.request(&[recorded], true).unwrap();
    launch_deal(&mut table, profile, seed).unwrap();
    let active = &table;
    assert_eq!(active.game.spec().id.as_str(), "spider-2suit");
    assert_eq!(active.game.seed(), recorded.deal.seed);
    let fresh = active.attempt_state();
    assert_ne!(fresh.0, recorded.attempt);
    assert!(fresh.1.is_none());
    let abandoned = abandoned_on_replacement(Some(played), Some(fresh)).unwrap();
    assert_eq!(abandoned.attempt, played.0);
    assert_eq!(abandoned.deal.seed, 73);
    assert_eq!(abandoned.moves, 1);
}

#[cfg(test)]
#[test]
fn history_replay_launches_exact_historical_profile_seed_and_fresh_attempt() {
    use solgame_app::history::{Attempt, Deal};
    let mut table = GenericTable::new("klondike-draw3", 42).unwrap();
    table.draw();
    let previous = table.save().unwrap();
    let golf = SpecGame::from_game_id(solgame_core::engine::golf::GOLF_NON_WRAPPING)
        .expect("Golf is a registered game");
    let original = Attempt::start(Deal {
        variant: golf,
        shuffle_version: SpecGame::from_id("golf-non-wrapping")
            .unwrap()
            .shuffle_version(),
        seed: 0,
    })
    .won(51);
    let mut replay = history_replay::Selection::default();
    assert!(replay.request(&[original], true).is_none());
    let (profile, seed) = replay.request(&[original], true).unwrap();
    launch_deal(&mut table, profile, seed).unwrap();
    let active = &table;
    assert_eq!(active.game.spec().id.as_str(), "golf-non-wrapping");
    assert_eq!(active.game.seed(), original.deal.seed);
    let save = active.save().unwrap();
    assert!(save.actions.is_empty());
    let attempt = active.attempt_state().0;
    assert_ne!(attempt, original.attempt);
    assert_ne!(
        attempt,
        solgame_app::history::AttemptId::from_bytes(&previous.attempt).unwrap()
    );
    assert_eq!(original.moves, 51);
}

#[cfg(test)]
#[test]
fn every_catalog_choice_deals_anew_and_selects_exact_variant() {
    let mut table = GenericTable::new("klondike-draw3", 0).unwrap();
    table.draw();
    let original = table.save().unwrap();
    let numbers = deal_number::ScriptedDealNumbers::new(0..8);
    replace_catalog_deal_with(&numbers, &mut table, spider_spec("spider-1suit")).unwrap();
    assert_eq!(table.game.seed(), 1);
    replace_catalog_deal_with(&numbers, &mut table, spider_spec("freecell")).unwrap();
    assert_eq!(table.game.seed(), 2);
    replace_catalog_deal_with(&numbers, &mut table, SpecGame::DRAW_ONE).unwrap();
    assert_eq!(table.game.seed(), 3);
    assert_eq!(table.klondike_draw(), Some(DrawProfile::One));
    replace_catalog_deal_with(&numbers, &mut table, SpecGame::DRAW_THREE).unwrap();
    assert_eq!(table.game.seed(), 4);
    assert_eq!(table.klondike_draw(), Some(DrawProfile::Three));
    let new_attempt = table.save().unwrap();
    assert_ne!(original.attempt, new_attempt.attempt);
    assert_eq!(original.actions.len(), 1);
    assert!(new_attempt.actions.is_empty());
    replace_catalog_deal_with(
        &numbers,
        &mut table,
        SpecGame::from_key("pyramid").expect("the old Pyramid key still resolves"),
    )
    .unwrap();
    assert_eq!(table.game.seed(), 5);
    replace_catalog_deal_with(&numbers, &mut table, spider_spec("spider-1suit")).unwrap();
    assert_eq!(table.game.seed(), 6);
    replace_catalog_deal_with(
        &numbers,
        &mut table,
        SpecGame::from_key("golf").expect("the old Golf key still resolves"),
    )
    .unwrap();
    assert_eq!(table.game.seed(), 7);
    replace_catalog_deal_with(&numbers, &mut table, SpecGame::DRAW_ONE).unwrap();
    assert_eq!(table.klondike_draw(), Some(DrawProfile::One));
    assert_eq!(table.game.seed(), 8);
}

#[test]
fn an_older_save_cannot_take_back_turns_of_a_memory_game() {
    use solgame_core::engine::{Action as EngineAction, ZoneId};
    let dir = std::env::temp_dir().join(format!("solgame-memory-{}", std::process::id()));
    let history = Ok(History::new(dir));
    let turn = |table: &mut GenericTable, zone| {
        let action = EngineAction::TurnUp(ZoneId(zone));
        table.execute(action).unwrap();
    };
    let mut table = GenericTable::new("concentration", 5).unwrap();
    turn(&mut table, 0);
    let save = table.save().unwrap();
    let load = || PreparedCheckpoint::prepare(save.clone(), &history, false).unwrap();
    assert!(!load().forgets_turns(&table));
    turn(&mut table, 1);
    assert!(load().forgets_turns(&table));
    // Another deal on the table loses nothing.
    let mut other = GenericTable::new("concentration", 6).unwrap();
    turn(&mut other, 0);
    turn(&mut other, 1);
    assert!(!load().forgets_turns(&other));
}
