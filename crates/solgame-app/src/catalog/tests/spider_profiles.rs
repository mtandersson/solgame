use super::*;

#[test]
fn four_suit_catalog_save_continue_and_history_replay_share_one_profile() -> io::Result<()> {
    use crate::{
        accept_checkpoint, launch_deal, replace_catalog_deal, CheckpointCommand,
        PreparedCheckpoint, SpiderSpot, Table, Zone,
    };
    use solgame_app::{
        history::{Attempt, Deal},
        resume::{Profile, Store},
        spider_game::SpiderProfile,
    };
    use solgame_core::DrawProfile;

    let mut picker = Catalog::new(Variant::DrawThree);
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = "spider four".into();
    picker.rebuild();
    assert_eq!(picker.matches.len(), 1);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(Variant::SpiderFourSuit));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = Table::with_draw_profile(41, DrawProfile::Three);
    let mut free = None;
    let mut spider = None;
    let mut pyramid = None;
    replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
    let current = spider.as_mut().unwrap();
    assert_eq!(current.game.profile(), SpiderProfile::FourSuit);
    assert_eq!(current.game.seed(), 42);
    assert!(current.activate_for_dealing(SpiderSpot(Zone::Stock, 0)));
    let landed = current.game.columns().to_vec();
    let checkpoint = current.checkpoint()?;
    assert_eq!(checkpoint.profile, Profile::SpiderFour);
    let root = std::env::temp_dir().join(format!("solgame-four-route-{:?}", checkpoint.attempt));
    let store = Store::new(root.join("checkpoint"));
    let history = Ok(History::new(root.join("history")));
    let result = (|| {
        store.save(&checkpoint)?;
        launch_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            Profile::FreeCell,
            901,
        );
        let mut pending = solgame_app::host::Dialogs::new(solgame_app::host::WindowId(1));
        assert!(!accept_checkpoint(&mut pending, CheckpointCommand::Resume));
        assert!(free.is_some());
        assert!(accept_checkpoint(&mut pending, CheckpointCommand::Resume));
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free, &mut spider, &mut pyramid);
        let restored = spider.as_mut().unwrap();
        assert!(free.is_none());
        assert_eq!(restored.game.profile(), SpiderProfile::FourSuit);
        assert_eq!(restored.game.columns(), &landed);
        assert_eq!(restored.checkpoint()?.attempt, checkpoint.attempt);
        let (attempt, progress) = restored.attempt_state();
        let progress = progress.unwrap();
        assert_eq!(progress.deal.variant, NativeVariant::SpiderFour);
        assert_eq!(progress.moves, 1);
        restored.undo();
        assert!(restored.checkpoint()?.actions.is_empty());
        assert_eq!(restored.game.stock_len(), 50);

        // A recorded-win fixture exercises the same F5 selection and launch path.
        let mut completed = Attempt::resume_unwon(
            attempt,
            Deal {
                variant: NativeVariant::SpiderFour,
                shuffle_version: checkpoint.shuffle_version,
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
        assert_eq!(stats.for_variant(NativeVariant::SpiderFour).wins, 1);
        assert_eq!(stats.for_variant(NativeVariant::SpiderTwo).wins, 0);
        let wins = history_ref.recent()?;
        let mut replay = crate::history_replay::Selection::default();
        assert!(replay.request(&wins).is_none());
        let (profile, seed) = replay.request(&wins).unwrap();
        launch_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            profile,
            seed,
        );
        let replayed = spider.as_ref().unwrap();
        assert_eq!(replayed.game.profile(), SpiderProfile::FourSuit);
        assert_eq!(replayed.game.seed(), 42);
        assert_eq!(replayed.game.stock_len(), 50);
        assert_ne!(replayed.checkpoint()?.attempt, checkpoint.attempt);
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(root))
}

#[test]
fn spiderette_catalog_round_trips_partial_stock_and_history_identity() -> io::Result<()> {
    use crate::{
        abandoned_on_replacement, launch_deal, replace_catalog_deal, spider_activate, spider_held,
        spider_hit, DealMotion, PreparedCheckpoint, SpiderSpot, Table, Zone,
    };
    use macroquad::prelude::Vec2;
    use solgame_app::{
        history::{Attempt, History, Variant as NativeVariant},
        resume::{Profile, Store},
        spider_game::SpiderProfile,
    };
    let mut picker = Catalog::new(Variant::SpiderOneSuit);
    picker.recent_only = false;
    picker.query = "spiderette".into();
    picker.rebuild();
    assert_eq!(picker.matches.len(), 1);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(Variant::Spiderette));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = Table::new(4);
    let (mut free, mut spider, mut pyramid) = (None, None, None);
    replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
    let active = spider.as_mut().unwrap();
    assert_eq!(active.game.profile(), SpiderProfile::Spiderette);
    assert_eq!(active.game.seed(), 5);
    assert_eq!(active.game.required_runs(), 4);
    assert_eq!(active.game.stock_rows(), 4);
    let initial = active.game.columns().to_vec();
    let layout = active.layout();
    let stock = SpiderSpot(Zone::Stock, 0);
    active.step(-1);
    assert!(active.focus == SpiderSpot(Zone::Column(6), 6));
    active.step(1);
    assert!(active.focus == stock);
    active.step(1);
    assert!(active.focus == SpiderSpot(Zone::Column(0), 0));
    assert!(layout.slot(Zone::Column(7)).is_none());
    for pos in [(0, 0), (6, 6)] {
        let r = layout.column(&active.game, pos.0)[pos.1];
        let spot = SpiderSpot(Zone::Column(pos.0), pos.1);
        assert!(spider_hit(active, r.center()) == Some(spot));
        assert!(spider_held(active, spot, Vec2::ZERO).is_some());
    }
    assert!(spider_held(active, SpiderSpot(Zone::Column(6), 5), Vec2::ZERO).is_none());
    let mut motion = DealMotion::default();
    for rows_left in (1..=3).rev() {
        spider_activate(active, stock, &mut motion, false);
        assert!(motion.is_spider_stock_row());
        assert_eq!(active.game.stock_rows(), rows_left);
    }
    let checkpoint = active.checkpoint()?;
    assert_eq!(checkpoint.profile, Profile::Spiderette);
    assert_eq!(checkpoint.actions.len(), 3);
    assert_eq!(active.game.stock_len(), 3);
    let before_short_row = active.game.columns().to_vec();
    spider_activate(active, stock, &mut motion, false);
    assert!(!motion.active()); // Even if a previous row's flight was still active.
    assert_eq!(active.game.stock_len(), 0);
    let after_short_row = active.game.columns().to_vec();
    for (i, (before, after)) in before_short_row.iter().zip(&after_short_row).enumerate() {
        assert_eq!(after.len(), before.len() + usize::from(i < 3));
        assert_eq!(&after[..before.len()], before);
    }
    let dir =
        std::env::temp_dir().join(format!("solgame-spiderette-route-{:?}", checkpoint.attempt));
    let store = Store::new(dir.join("checkpoint"));
    let history = Ok(History::new(dir.join("history")));
    let result = (|| {
        store.save(&checkpoint)?;
        launch_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            Profile::SpiderFour,
            5,
        );
        assert_eq!(spider.as_ref().unwrap().game.columns().len(), 10);
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free, &mut spider, &mut pyramid);
        let active = spider.as_mut().unwrap();
        assert_eq!(active.game.columns(), &before_short_row);
        assert_eq!(active.checkpoint()?.attempt, checkpoint.attempt);
        spider_activate(active, stock, &mut motion, false);
        assert!(!motion.active());
        assert_eq!(active.game.columns(), &after_short_row);
        active.undo();
        assert_eq!(active.game.columns(), &before_short_row);
        let played = active.attempt_state();
        let progress = abandoned_on_replacement(Some(played), None).unwrap();
        assert_eq!(progress.deal.variant, NativeVariant::Spiderette);
        let history_ref = history.as_ref().unwrap();
        assert!(history_ref.record_abandoned(progress)?);
        let summary = history_ref.summary()?;
        assert_eq!(summary.for_variant(NativeVariant::Spiderette).abandoned, 1);
        assert_eq!(summary.for_variant(NativeVariant::SpiderFour).abandoned, 0);

        // Replay codec with a representative preexisting win record.
        let recorded = Attempt::start(progress.deal).won(70);
        assert!(history_ref.record(recorded)?);
        let wins = history_ref.recent()?;
        let mut replay = crate::history_replay::Selection::default();
        assert!(replay.request(&wins).is_none());
        let (profile, seed) = replay.request(&wins).unwrap();
        launch_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            profile,
            seed,
        );
        let active = spider.as_ref().unwrap();
        assert_eq!(active.game.profile(), SpiderProfile::Spiderette);
        assert_eq!(active.game.columns(), &initial);
        assert_ne!(active.checkpoint()?.attempt, checkpoint.attempt);
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(dir))
}
