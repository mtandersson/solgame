use super::*;

#[test]
fn thoughtful_catalog_restore_rules_and_history_keep_the_same_profile() -> io::Result<()> {
    use crate::{command, launch_deal, replace_catalog_deal, Action, PreparedCheckpoint, Table};
    use solgame_app::{
        history::{Attempt, Deal},
        resume::{Profile, Store},
    };
    use solgame_core::DrawProfile;

    let mut picker = Catalog::new(Variant::DrawOne);
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = "thoughtful".into();
    picker.rebuild();
    assert_eq!(picker.matches.len(), 1);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(Variant::Thoughtful));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = Table::with_draw_profile(4, DrawProfile::One);
    let mut free = None;
    let mut spider = None;
    let mut pyramid = None;
    replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
    assert!(table.game.is_thoughtful());
    assert_eq!(table.game.draw_profile(), DrawProfile::Three);
    assert_eq!(table.game.seed(), 5);
    assert!((0..7).all(|column| table.game.column(column).iter().all(|card| card.face_up)));

    let mut confirm = None;
    assert!(!command(&mut table, Action::Rules, &mut confirm));
    assert!(confirm.is_none());
    assert!(!command(&mut table, Action::Restart, &mut confirm));
    assert!(command(&mut table, Action::Restart, &mut confirm));
    assert!(table.game.is_thoughtful());
    assert_eq!(table.game.seed(), 5);

    table.draw();
    assert_eq!(table.game.waste().len(), 3);
    let checkpoint = table.save()?;
    assert_eq!(checkpoint.deal.game.as_str(), "thoughtful");
    let dir =
        std::env::temp_dir().join(format!("solgame-thoughtful-route-{:?}", checkpoint.attempt));
    let store = Store::new(dir.join("checkpoint"));
    let history = Ok(History::new(dir.join("history")));
    let result = (|| {
        store.save_generic(&checkpoint)?;
        launch_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            Profile::FreeCell,
            901,
        );
        assert!(free.is_some());
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free, &mut spider, &mut pyramid);
        assert!(free.is_none());
        assert!(table.game.is_thoughtful());
        assert_eq!(table.save()?.attempt, checkpoint.attempt);
        assert_eq!(table.game.waste().len(), 3);
        let (_, progress) = table.attempt_state();
        assert_eq!(progress.unwrap().deal.variant, NativeVariant::Thoughtful);
        table.undo();
        assert!(table.game.waste().is_empty());

        let history_ref = history.as_ref().unwrap();
        let win = Attempt::resume_unwon(
            solgame_app::history::AttemptId::from_bytes(&checkpoint.attempt).unwrap(),
            Deal {
                variant: NativeVariant::Thoughtful,
                shuffle_version: checkpoint.deal.shuffle_revision,
                seed: 5,
            },
            5000,
        )
        .won(82);
        assert!(history_ref.record(win)?);
        assert_eq!(
            history_ref
                .summary()?
                .for_variant(NativeVariant::Thoughtful)
                .wins,
            1
        );
        assert_eq!(
            history_ref
                .summary()?
                .for_variant(NativeVariant::KlondikeDrawThree)
                .wins,
            0
        );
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
        assert!(table.game.is_thoughtful());
        assert_eq!(table.game.seed(), 5);
        assert_ne!(table.save()?.attempt, checkpoint.attempt);
        assert!(!command(&mut table, Action::New, &mut confirm));
        assert!(command(&mut table, Action::New, &mut confirm));
        assert!(table.game.is_thoughtful());
        assert_eq!(table.game.seed(), 6);
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(dir))
}

#[test]
fn whitehead_catalog_restore_rules_and_history_keep_the_same_profile() -> io::Result<()> {
    use crate::{command, launch_deal, replace_catalog_deal, Action, PreparedCheckpoint, Table};
    use solgame_app::{
        history::{Attempt, Deal},
        resume::{Profile, Store},
    };
    use solgame_core::DrawProfile;

    let mut picker = Catalog::new(Variant::DrawOne);
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = "whitehead".into();
    picker.rebuild();
    assert_eq!(picker.matches.len(), 1);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(Variant::Whitehead));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = Table::with_draw_profile(4, DrawProfile::One);
    let mut free = None;
    let mut spider = None;
    let mut pyramid = None;
    replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
    assert!(table.game.is_whitehead());
    assert_eq!(table.game.draw_profile(), DrawProfile::One);
    assert_eq!(table.game.seed(), 5);
    assert!((0..7).all(|column| table.game.column(column).iter().all(|card| card.face_up)));

    let mut confirm = None;
    assert!(!command(&mut table, Action::Rules, &mut confirm));
    assert!(confirm.is_none());
    assert!(!command(&mut table, Action::Restart, &mut confirm));
    assert!(command(&mut table, Action::Restart, &mut confirm));
    assert!(table.game.is_whitehead());
    assert_eq!(table.game.seed(), 5);

    // Seed five has J♣ facing Q♦ and A♥ facing 2♥ in adjacent piles.
    let spot = crate::Spot::Column;
    table.activate(spot(0, 0));
    table.activate(spot(4, 4));
    assert_eq!(table.game.move_count(), 0);
    table.cancel();
    table.activate(spot(2, 2));
    table.activate(spot(3, 3));
    assert_eq!(table.game.move_count(), 1);
    assert!(crate::klondike_held(&table, spot(3, 3), Vec2::ZERO).is_some());
    table.draw();
    assert_eq!(table.game.waste().len(), 1);
    let checkpoint = table.save()?;
    assert_eq!(checkpoint.deal.game.as_str(), "whitehead");
    let dir =
        std::env::temp_dir().join(format!("solgame-whitehead-route-{:?}", checkpoint.attempt));
    let store = Store::new(dir.join("checkpoint"));
    let history = Ok(History::new(dir.join("history")));
    let result = (|| {
        store.save_generic(&checkpoint)?;
        launch_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            Profile::FreeCell,
            901,
        );
        assert!(free.is_some());
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free, &mut spider, &mut pyramid);
        assert!(free.is_none());
        assert!(table.game.is_whitehead());
        assert_eq!(table.save()?.attempt, checkpoint.attempt);
        assert_eq!(table.game.waste().len(), 1);
        let (_, progress) = table.attempt_state();
        assert_eq!(progress.unwrap().deal.variant, NativeVariant::Whitehead);
        table.undo();
        assert!(table.game.waste().is_empty());
        assert_eq!(table.game.column(3).len(), 5);
        table.undo();
        assert_eq!(table.game.column(3).len(), 4);
        for _ in 0..24 {
            table.draw();
        }
        assert_eq!(table.game.stock_len(), 0);
        let before = table.game.clone();
        table.draw();
        assert_eq!(table.game, before);

        let history_ref = history.as_ref().unwrap();
        let win = Attempt::resume_unwon(
            solgame_app::history::AttemptId::from_bytes(&checkpoint.attempt).unwrap(),
            Deal {
                variant: NativeVariant::Whitehead,
                shuffle_version: checkpoint.deal.shuffle_revision,
                seed: 5,
            },
            5000,
        )
        .won(82);
        assert!(history_ref.record(win)?);
        assert_eq!(
            history_ref
                .summary()?
                .for_variant(NativeVariant::Whitehead)
                .wins,
            1
        );
        assert_eq!(
            history_ref
                .summary()?
                .for_variant(NativeVariant::KlondikeDrawOne)
                .wins,
            0
        );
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
        assert!(table.game.is_whitehead());
        assert_eq!(table.game.seed(), 5);
        assert_ne!(table.save()?.attempt, checkpoint.attempt);
        assert!(!command(&mut table, Action::New, &mut confirm));
        assert!(command(&mut table, Action::New, &mut confirm));
        assert!(table.game.is_whitehead());
        assert_eq!(table.game.seed(), 6);
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(dir))
}

#[test]
fn easthaven_routes_stock_to_tableau_and_preserves_catalog_save_and_replay() -> io::Result<()> {
    use crate::{
        command, hit, klondike_top_spots, launch_deal, play_keys, replace_catalog_deal, slot,
        Action, DealMotion, PreparedCheckpoint, Spot, Table,
    };
    use solgame_app::{
        history::{Attempt, Deal},
        resume::{Profile, Store},
    };

    let mut picker = Catalog::new(Variant::DrawOne);
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = "easthaven".into();
    picker.rebuild();
    assert_eq!(picker.matches.len(), 1);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(Variant::Easthaven));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = Table::new(3);
    let mut free = None;
    let mut spider = None;
    let mut pyramid = None;
    replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
    assert!(table.game.is_easthaven());
    assert_eq!(table.game.seed(), 4);
    let opening: Vec<_> = (0..7).map(|c| table.game.column(c).len()).collect();
    assert_eq!(opening, [3; 7]);
    let mut motion = DealMotion::default();
    motion.begin(false);
    assert!(motion.active());
    // The layout draws the 21 opening cards in the same row-major order as the deal.
    assert_eq!(DealMotion::rank(&opening, 0, 0), 0);
    assert_eq!(DealMotion::rank(&opening, 6, 2), 20);
    assert!(!klondike_top_spots(&table.game).any(|spot| spot == Spot::Waste));
    let waste = slot(Spot::Waste);
    assert_eq!(hit(&table, vec2(waste.x + 5., waste.y + 5.)), None);
    table.change_pile(1);
    assert!(matches!(table.focus, Spot::Base(_)));
    table.change_pile(-1);
    assert_eq!(table.focus, Spot::Stock);

    let mut confirm = None;
    assert!(!command(&mut table, Action::Rules, &mut confirm));
    assert!(confirm.is_none());
    for width in [7, 7, 7, 7, 3] {
        let from = table.game.stock_len();
        assert!(play_keys(&mut table, |key| key == KeyCode::D, false).handled());
        assert_eq!(table.game.stock_len(), from - width);
        assert!(table.game.waste().is_empty());
    }
    let board = table.game.clone();
    let checkpoint = table.save()?;
    assert_eq!(checkpoint.deal.game.as_str(), "easthaven");
    assert_eq!(checkpoint.actions.len(), 5);
    let dir =
        std::env::temp_dir().join(format!("solgame-easthaven-route-{:?}", checkpoint.attempt));
    let store = Store::new(dir.join("checkpoint"));
    let history = Ok(History::new(dir.join("history")));
    let result = (|| {
        store.save_generic(&checkpoint)?;
        launch_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            Profile::FreeCell,
            901,
        );
        assert!(free.is_some());
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free, &mut spider, &mut pyramid);
        assert!(free.is_none());
        assert_eq!(table.game, board);
        assert_eq!(table.save()?.attempt, checkpoint.attempt);
        assert_eq!(table.history_deal().variant, NativeVariant::Easthaven);
        table.undo();
        assert_eq!(table.game.stock_len(), 3);
        table.activate(Spot::Stock);
        assert_eq!(table.game, board);

        let history_ref = history.as_ref().unwrap();
        let seeded_record = Attempt::resume_unwon(
            solgame_app::history::AttemptId::from_bytes(&checkpoint.attempt).unwrap(),
            Deal {
                variant: NativeVariant::Easthaven,
                shuffle_version: checkpoint.deal.shuffle_revision,
                seed: checkpoint.deal.seed,
            },
            5000,
        )
        .won(82);
        assert!(history_ref.record(seeded_record)?);
        assert_eq!(
            history_ref
                .summary()?
                .for_variant(NativeVariant::Easthaven)
                .wins,
            1
        );
        assert_eq!(
            history_ref
                .summary()?
                .for_variant(NativeVariant::KlondikeDrawOne)
                .wins,
            0
        );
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
        assert!(table.game.is_easthaven());
        assert_eq!(table.game.seed(), 4);
        assert_eq!(table.game.stock_len(), 31);
        assert_ne!(table.save()?.attempt, checkpoint.attempt);
        assert!(!command(&mut table, Action::New, &mut confirm));
        assert!(command(&mut table, Action::New, &mut confirm));
        assert!(table.game.is_easthaven());
        assert_eq!(table.game.seed(), 5);
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(dir))
}
