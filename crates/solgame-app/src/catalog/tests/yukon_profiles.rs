use super::*;

#[test]
fn yukon_catalog_moves_saves_and_replays_without_stock_or_waste() -> io::Result<()> {
    use crate::{
        hit, klondike_held, klondike_top_spots, launch_deal, play_keys, replace_catalog_deal, slot,
        PreparedCheckpoint, Spot, Table,
    };
    use solgame_app::{
        history::{Attempt, Deal},
        resume::{Profile, Store},
    };

    let mut picker = Catalog::new(Variant::DrawOne);
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = "yukon".into();
    picker.rebuild();
    for id in ["yukon", "double-yukon", "yukon-cells"] {
        assert!(picker
            .matches
            .iter()
            .any(|&i| VARIANTS[i].spec().id.as_str() == id));
    }
    let original = picker
        .matches
        .iter()
        .copied()
        .find(|&i| VARIANTS[i] == Variant::Yukon)
        .unwrap();
    picker.select(original);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(Variant::Yukon));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = Table::new(7);
    let mut free = None;
    let mut spider = None;
    let mut pyramid = None;
    replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
    assert_eq!(table.game.seed(), 8);
    assert_eq!(table.focus, Spot::Column(0, 0));
    assert!(!table.game.has_stock() && !table.game.has_waste());
    assert!(klondike_top_spots(&table.game).all(|spot| matches!(spot, Spot::Base(_))));
    for spot in [Spot::Stock, Spot::Waste] {
        let r = slot(spot);
        assert_eq!(hit(&table, vec2(r.x + 5., r.y + 5.)), None);
        table.activate(spot);
        assert_eq!(table.focus, Spot::Column(0, 0));
    }
    let mut seen = Vec::new();
    for _ in 0..11 {
        seen.push(table.focus);
        table.change_pile(1);
    }
    assert_eq!(table.focus, Spot::Column(0, 0));
    assert_eq!(
        seen.iter()
            .filter(|spot| matches!(spot, Spot::Base(_)))
            .count(),
        4
    );
    assert!(!play_keys(&mut table, |key| key == KeyCode::D, false).handled());

    assert!(klondike_held(&table, Spot::Column(2, 1), Vec2::ZERO).is_none());
    assert!(klondike_held(&table, Spot::Column(2, 2), Vec2::ZERO).is_some());
    table.activate(Spot::Column(2, 2));
    table.activate(Spot::Column(5, 9));
    assert_eq!(table.game.column(5).len(), 15);
    assert_eq!(table.game.column(2).len(), 2);
    assert!(table.game.column(2)[1].face_up);

    let board = table.game.clone();
    let checkpoint = table.save()?;
    assert_eq!(checkpoint.deal.game.as_str(), "yukon");
    let dir = std::env::temp_dir().join(format!("solgame-yukon-route-{:?}", checkpoint.attempt));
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
        assert_eq!(table.history_deal().variant, NativeVariant::Yukon);
        table.undo();
        assert_eq!(
            table.game,
            solgame_app::klondike_game::KlondikeGame::yukon(8)
        );

        let history_ref = history.as_ref().unwrap();
        let seeded_record = Attempt::resume_unwon(
            solgame_app::history::AttemptId::from_bytes(&checkpoint.attempt).unwrap(),
            Deal {
                variant: NativeVariant::Yukon,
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
                .for_variant(NativeVariant::Yukon)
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
        assert_eq!(
            table.game,
            solgame_app::klondike_game::KlondikeGame::yukon(8)
        );
        assert_ne!(table.save()?.attempt, checkpoint.attempt);
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(dir))
}

#[test]
fn russian_catalog_save_and_history_do_not_alias_yukon() -> io::Result<()> {
    use crate::{
        klondike_held, klondike_top_spots, launch_deal, replace_catalog_deal, PreparedCheckpoint,
        Spot, Table,
    };
    use solgame_app::{
        history::{Attempt, Deal},
        resume::{Profile, Store},
    };

    let mut picker = Catalog::new(Variant::Yukon);
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = "russian".into();
    picker.rebuild();
    for id in ["russian", "russian-point"] {
        assert!(picker
            .matches
            .iter()
            .any(|&i| VARIANTS[i].spec().id.as_str() == id));
    }
    let original = picker
        .matches
        .iter()
        .copied()
        .find(|&i| VARIANTS[i] == Variant::Russian)
        .unwrap();
    picker.select(original);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(Variant::Russian));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = Table::yukon(7);
    let mut free = None;
    let mut spider = None;
    let mut pyramid = None;
    replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
    assert_eq!(
        table.game,
        solgame_app::klondike_game::KlondikeGame::russian(8)
    );
    assert!(klondike_top_spots(&table.game).all(|spot| matches!(spot, Spot::Base(_))));
    // The opposite-colour Yukon transfer fails, while the same-suit group lands.
    table.activate(Spot::Column(2, 2));
    table.activate(Spot::Column(5, 9));
    assert_eq!(table.game.move_count(), 0);
    table.cancel();
    assert!(klondike_held(&table, Spot::Column(2, 5), Vec2::ZERO).is_some());
    table.activate(Spot::Column(2, 5));
    table.activate(Spot::Column(6, 10));
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(table.game.column(6).len(), 13);

    let board = table.game.clone();
    let checkpoint = table.save()?;
    assert_eq!(checkpoint.deal.game.as_str(), "russian");
    let mut wrong_profile = checkpoint.clone();
    wrong_profile.deal.game = solgame_core::engine::GameId::new("yukon");
    assert!(wrong_profile.replay().is_err());
    let dir = std::env::temp_dir().join(format!("solgame-russian-route-{:?}", checkpoint.attempt));
    let store = Store::new(dir.join("checkpoint"));
    let history = Ok(History::new(dir.join("history")));
    let result = (|| {
        store.save_generic(&checkpoint)?;
        launch_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            Profile::Yukon,
            8,
        );
        assert_eq!(
            table.game,
            solgame_app::klondike_game::KlondikeGame::yukon(8)
        );
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free, &mut spider, &mut pyramid);
        assert_eq!(table.game, board);
        assert_eq!(table.save()?.attempt, checkpoint.attempt);
        assert_eq!(table.history_deal().variant, NativeVariant::Russian);
        table.undo();
        assert_eq!(
            table.game,
            solgame_app::klondike_game::KlondikeGame::russian(8)
        );

        let history_ref = history.as_ref().unwrap();
        let seeded_record = Attempt::resume_unwon(
            solgame_app::history::AttemptId::from_bytes(&checkpoint.attempt).unwrap(),
            Deal {
                variant: NativeVariant::Russian,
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
                .for_variant(NativeVariant::Russian)
                .wins,
            1
        );
        assert_eq!(
            history_ref
                .summary()?
                .for_variant(NativeVariant::Yukon)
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
        assert_eq!(
            table.game,
            solgame_app::klondike_game::KlondikeGame::russian(8)
        );
        assert_ne!(table.save()?.attempt, checkpoint.attempt);
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(dir))
}
