use super::*;
use crate::{
    abandoned_on_replacement, accept_checkpoint, generic_held, generic_hit, launch_deal,
    replace_catalog_deal, spider_spec, CheckpointCommand, DealMotion, GenericSpot,
    PreparedCheckpoint, Table,
};
use macroquad::prelude::Vec2;
use solgame_app::{
    generic_board::GenericBoard,
    generic_table::GenericTable,
    history::{Attempt, Deal, History, Variant as NativeVariant},
    resume::{Profile, Store},
};
use solgame_core::engine::{CardState, ZoneId, ZoneRole};

fn zone(table: &GenericTable, role: ZoneRole, n: usize) -> ZoneId {
    table.game.spec().zones_of(role)[n]
}

fn columns(table: &GenericTable) -> Vec<Vec<CardState>> {
    table
        .game
        .spec()
        .zones_of(ZoneRole::Tableau)
        .into_iter()
        .map(|zone| table.game.zone(zone).to_vec())
        .collect()
}

fn stock_len(table: &GenericTable) -> usize {
    table.game.zone(zone(table, ZoneRole::Stock, 0)).len()
}

fn history_variant(id: &str) -> NativeVariant {
    NativeVariant::from_game_id(id).unwrap()
}

#[test]
fn four_suit_catalog_save_continue_and_history_replay_share_one_profile() -> io::Result<()> {
    let mut picker = Catalog::new(Variant::DrawThree);
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = "spider four".into();
    picker.rebuild();
    assert_eq!(picker.matches.len(), 1);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(spider_spec("spider-4suit")));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = Table::with_draw_profile(41, solgame_core::DrawProfile::Three);
    let mut free = None;
    replace_catalog_deal(&mut table, &mut free, chosen);
    let current = table.forty.as_mut().unwrap();
    assert_eq!(current.game.spec().id.as_str(), "spider-4suit");
    assert_eq!(current.game.seed(), 42);
    current.draw();
    let landed = columns(current);
    let save = current.save()?;
    let root = std::env::temp_dir().join(format!("solgame-four-route-{:?}", save.attempt));
    let store = Store::new(root.join("checkpoint"));
    let history = Ok(History::new(root.join("history")));
    let result = (|| {
        store.save_generic(&save)?;
        launch_deal(&mut table, &mut free, Profile::FreeCell, 901);
        let mut pending = solgame_app::host::Dialogs::new(solgame_app::host::WindowId(1));
        assert!(!accept_checkpoint(&mut pending, CheckpointCommand::Resume));
        assert!(free.is_some());
        assert!(accept_checkpoint(&mut pending, CheckpointCommand::Resume));
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free);
        let restored = table.forty.as_mut().unwrap();
        assert!(free.is_none());
        assert_eq!(restored.game.spec().id.as_str(), "spider-4suit");
        assert_eq!(columns(restored), landed);
        assert_eq!(restored.save()?.attempt, save.attempt);
        let (attempt, progress) = restored.attempt_state();
        let progress = progress.unwrap();
        let variant = history_variant("spider-4suit");
        assert_eq!(progress.deal.variant, variant);
        assert_eq!(progress.moves, 1);
        restored.undo();
        assert!(restored.save()?.actions.is_empty());
        assert_eq!(stock_len(restored), 50);

        // A recorded-win fixture exercises the same F5 selection and launch path.
        let mut completed = Attempt::resume_unwon(
            attempt,
            Deal {
                variant,
                shuffle_version: restored.game.spec().shuffle_revision,
                seed: 42,
            },
            5000,
        );
        let win = completed.won(80);
        let history_ref = history.as_ref().unwrap();
        assert!(history_ref.record(win)?);
        assert!(!history_ref.record(completed.won(81))?);
        assert!(PreparedCheckpoint::load(&store, &history, false).is_err());
        let stats = history_ref.summary()?;
        assert_eq!(stats.for_variant(variant).wins, 1);
        assert_eq!(stats.for_variant(history_variant("spider-2suit")).wins, 0);
        let wins = history_ref.recent()?;
        let mut replay = crate::history_replay::Selection::default();
        assert!(replay.request(&wins).is_none());
        let (profile, seed) = replay.request(&wins).unwrap();
        launch_deal(&mut table, &mut free, profile, seed);
        let replayed = table.forty.as_ref().unwrap();
        assert_eq!(replayed.game.spec().id.as_str(), "spider-4suit");
        assert_eq!(replayed.game.seed(), 42);
        assert_eq!(stock_len(replayed), 50);
        assert_ne!(replayed.save()?.attempt, save.attempt);
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(root))
}

#[test]
fn spiderette_catalog_round_trips_partial_stock_and_history_identity() -> io::Result<()> {
    let mut picker = Catalog::new(spider_spec("spider-1suit"));
    picker.recent_only = false;
    picker.query = "spiderette".into();
    picker.rebuild();
    let spiderette = spider_spec("spiderette");
    let at = picker
        .matches
        .iter()
        .position(|&i| VARIANTS[i] == spiderette)
        .expect("Spiderette matches its name");
    picker.selected = picker.matches[at];
    picker.preview = None;
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();
    assert_eq!(chosen, spiderette);

    let mut table = Table::new(4);
    let mut free = None;
    replace_catalog_deal(&mut table, &mut free, chosen);
    let active = table.forty.as_mut().unwrap();
    assert_eq!(active.game.spec().id.as_str(), "spiderette");
    assert_eq!(active.game.seed(), 5);
    assert_eq!(active.game.spec().zones_of(ZoneRole::Foundation).len(), 4);
    let initial = columns(active);
    let stock = GenericSpot {
        zone: zone(active, ZoneRole::Stock, 0),
        index: 0,
    };
    let column = |active: &GenericTable, n: usize, index| GenericSpot {
        zone: zone(active, ZoneRole::Tableau, n),
        index,
    };
    // The keyboard cycles the stock and the seven columns, and no home pile.
    active.focus = stock;
    active.change_pile(-1);
    assert_eq!(active.focus, column(active, 6, 6));
    active.change_pile(1);
    assert_eq!(active.focus, stock);
    active.change_pile(1);
    assert_eq!(active.focus, column(active, 0, 0));
    let board = GenericBoard::new(&active.game, crate::generic_layout(active));
    for &home in &active.game.spec().zones_of(ZoneRole::Foundation) {
        assert!(board.slot(home).is_none());
    }
    for (n, index) in [(0, 0), (6, 6)] {
        let spot = column(active, n, index);
        let r = board.card_rects(&active.game, spot.zone)[index];
        assert_eq!(generic_hit(active, r.center()), Some(spot));
        assert!(generic_held(active, spot, Vec2::ZERO).is_some());
    }
    assert!(generic_held(active, column(active, 6, 5), Vec2::ZERO).is_none());
    let mut motion = DealMotion::default();
    for rows_left in (1..=3).rev() {
        active.activate(stock);
        crate::animate_table(active, &mut motion, false);
        assert!(motion.is_spider_stock_row());
        assert_eq!(stock_len(active).div_ceil(7), rows_left);
        motion.advance(0., true);
    }
    let save = active.save()?;
    assert_eq!(save.actions.len(), 3);
    assert_eq!(stock_len(active), 3);
    let before_short_row = columns(active);
    active.activate(stock);
    crate::animate_table(active, &mut motion, false);
    assert!(!motion.active()); // A short row has no one-per-column animation.
    assert_eq!(stock_len(active), 0);
    let after_short_row = columns(active);
    for (i, (before, after)) in before_short_row.iter().zip(&after_short_row).enumerate() {
        assert_eq!(after.len(), before.len() + usize::from(i < 3));
        assert_eq!(&after[..before.len()], before);
    }
    let dir = std::env::temp_dir().join(format!("solgame-spiderette-route-{:?}", save.attempt));
    let store = Store::new(dir.join("checkpoint"));
    let history = Ok(History::new(dir.join("history")));
    let result = (|| {
        store.save_generic(&save)?;
        launch_deal(&mut table, &mut free, Profile::SpiderFour, 5);
        assert_eq!(columns(table.forty.as_ref().unwrap()).len(), 10);
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free);
        let active = table.forty.as_mut().unwrap();
        assert_eq!(columns(active), before_short_row);
        assert_eq!(active.save()?.attempt, save.attempt);
        active.activate(stock);
        assert_eq!(columns(active), after_short_row);
        active.undo();
        assert_eq!(columns(active), before_short_row);
        let played = active.attempt_state();
        let progress = abandoned_on_replacement(Some(played), None).unwrap();
        let variant = history_variant("spiderette");
        assert_eq!(progress.deal.variant, variant);
        let history_ref = history.as_ref().unwrap();
        assert!(history_ref.record_abandoned(progress)?);
        let summary = history_ref.summary()?;
        assert_eq!(summary.for_variant(variant).abandoned, 1);
        assert_eq!(
            summary
                .for_variant(history_variant("spider-4suit"))
                .abandoned,
            0
        );

        // Replay codec with a representative preexisting win record.
        let recorded = Attempt::start(progress.deal).won(70);
        assert!(history_ref.record(recorded)?);
        let wins = history_ref.recent()?;
        let mut replay = crate::history_replay::Selection::default();
        assert!(replay.request(&wins).is_none());
        let (profile, seed) = replay.request(&wins).unwrap();
        launch_deal(&mut table, &mut free, profile, seed);
        let active = table.forty.as_ref().unwrap();
        assert_eq!(active.game.spec().id.as_str(), "spiderette");
        assert_eq!(columns(active), initial);
        assert_ne!(active.save()?.attempt, save.attempt);
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(dir))
}
