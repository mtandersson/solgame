use super::*;

#[test]
fn bakers_catalog_render_save_replay_and_new_preserve_the_freecell_profile() -> io::Result<()> {
    use crate::{
        free_command, free_held, launch_deal, replace_catalog_deal, Action, FreeSpot,
        PreparedCheckpoint, Table, Zone,
    };
    use solgame_app::freecell_game::FreecellGame as Game;
    use solgame_app::{
        history::{Attempt, Deal},
        resume::{Profile, Store},
    };
    use solgame_core::freecell::Profile as RulesProfile;

    let mut picker = Catalog::new(Variant::FreeCell);
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = "Bakers Game".into();
    picker.rebuild();
    assert!(picker
        .matches
        .iter()
        .any(|&i| VARIANTS[i].spec().id.as_str()
            == solgame_core::engine::cell_games::KING_ONLY_BAKERS));
    let original = picker
        .matches
        .iter()
        .copied()
        .find(|&i| VARIANTS[i] == Variant::Bakers)
        .unwrap();
    picker.select(original);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(Variant::Bakers));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = Table::new(0);
    let mut free = None;
    let mut spider = None;
    let mut pyramid = None;
    replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
    let active = free.as_mut().unwrap();
    assert_eq!(active.game, Game::with_profile(1, RulesProfile::Bakers));
    let spot = |column, index| FreeSpot(Zone::Column(column), index);
    assert!(free_held(active, spot(1, 5), Vec2::ZERO).is_some());
    // Ordinary FreeCell can move the 8♥ onto 9♣; Baker's refuses it.
    active.activate(spot(0, 6));
    active.activate(spot(2, 6));
    assert_eq!(active.checkpoint()?.actions.len(), 0);
    active.cancel();
    active.activate(spot(1, 5));
    active.activate(spot(4, 5));
    assert_eq!(active.game.columns()[4].len(), 8);

    let board = active.game.clone();
    let checkpoint = active.checkpoint()?;
    assert_eq!(checkpoint.profile, Profile::Bakers);
    let mut wrong_profile = checkpoint.clone();
    wrong_profile.profile = Profile::FreeCell;
    assert!(wrong_profile.replay().is_err());
    let dir = std::env::temp_dir().join(format!("solgame-bakers-route-{:?}", checkpoint.attempt));
    let store = Store::new(dir.join("checkpoint"));
    let history = Ok(History::new(dir.join("history")));
    let result = (|| {
        store.save(&checkpoint)?;
        launch_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            Profile::FreeCell,
            1,
        );
        assert_eq!(free.as_ref().unwrap().game, Game::new(1));
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free, &mut spider, &mut pyramid);
        let restored = free.as_mut().unwrap();
        assert_eq!(restored.game, board);
        assert_eq!(restored.checkpoint()?.attempt, checkpoint.attempt);
        restored.undo();
        assert_eq!(restored.game, Game::with_profile(1, RulesProfile::Bakers));

        let history_ref = history.as_ref().unwrap();
        let seeded_record = Attempt::resume_unwon(
            checkpoint.attempt,
            Deal {
                variant: NativeVariant::Bakers,
                shuffle_version: checkpoint.shuffle_version,
                seed: checkpoint.seed,
            },
            5000,
        )
        .won(82);
        assert!(history_ref.record(seeded_record)?);
        assert_eq!(
            history_ref
                .summary()?
                .for_variant(NativeVariant::Bakers)
                .wins,
            1
        );
        assert_eq!(
            history_ref
                .summary()?
                .for_variant(NativeVariant::FreeCell)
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
        let active = free.as_mut().unwrap();
        assert_eq!(active.game, Game::with_profile(1, RulesProfile::Bakers));
        assert_ne!(active.checkpoint()?.attempt, checkpoint.attempt);
        let mut confirm = None;
        assert!(!free_command(active, Action::New, &mut confirm));
        assert!(free_command(active, Action::New, &mut confirm));
        assert_eq!(active.game, Game::with_profile(2, RulesProfile::Bakers));
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(dir))
}

#[test]
fn eight_off_routes_all_eight_cells_and_preserves_checkpoint_and_replay() -> io::Result<()> {
    use crate::{
        free_held, free_hit, freecell_cell_rank, launch_deal, replace_catalog_deal, DealMotion,
        FreeSpot, PreparedCheckpoint, Table, Zone,
    };
    use solgame_app::freecell_game::FreecellGame as Game;
    use solgame_app::{
        history::{Attempt, Deal},
        resume::{Profile, Store},
    };
    use solgame_core::freecell::Profile as RulesProfile;

    let mut picker = Catalog::new(Variant::FreeCell);
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = "eight off".into();
    picker.rebuild();
    assert_eq!(picker.matches.len(), 1);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(Variant::EightOff));
    assert_eq!(
        NativeVariant::from_game_id(solgame_core::engine::freecell::EIGHT_OFF),
        Some(NativeVariant::EightOff)
    );
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = Table::new(809);
    let mut free = None;
    let mut spider = None;
    let mut pyramid = None;
    replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
    let active = free.as_mut().unwrap();
    assert_eq!(active.game, Game::with_profile(810, RulesProfile::EightOff));
    assert_eq!(active.focus, FreeSpot(Zone::Column(0), 5));
    let layout = active.layout();
    let top = layout.top_zones();
    assert_eq!(top.len(), 12);
    for (x, width) in [(0., 1000.), (-250., 1500.)] {
        solgame_app::board::set_visible_span(x, width);
        for (i, &zone) in top.iter().enumerate() {
            let r = layout.slot(zone).unwrap();
            assert!(r.x >= x && r.right() <= x + width);
            assert!(r.bottom() < layout.row);
            assert_eq!(free_hit(active, r.center()), Some(FreeSpot(zone, 0)));
            assert!(top[i + 1..]
                .iter()
                .all(|&other| !r.overlaps(&layout.slot(other).unwrap())));
        }
    }
    solgame_app::board::set_visible_span(0., 1000.);
    let focus = active.focus;
    let mut seen = Vec::new();
    for _ in 0..20 {
        seen.push(active.focus.0);
        active.step(1);
    }
    assert_eq!(active.focus, focus);
    assert!(top.iter().all(|zone| seen.contains(zone)));

    let mut motion = DealMotion::default();
    motion.begin(false);
    assert_eq!(DealMotion::rank(&[6; 8], 7, 5), 47);
    for i in 0..8 {
        assert_eq!(
            freecell_cell_rank(&active.game, 48, i),
            (i < 4).then_some(48 + i)
        );
        assert_eq!(
            free_held(active, FreeSpot(Zone::Cell(i), 0), Vec2::ZERO).is_some(),
            i < 4
        );
    }
    assert!(motion.active() && !motion.landed(51, 52));
    let spot = |column, index| FreeSpot(Zone::Column(column), index);
    assert!(free_held(active, spot(4, 4), Vec2::ZERO).is_none());
    active.activate(spot(4, 4));
    assert!(active.selected.is_none());

    // An actual extra cell (slot 8) accepts a normal card and survives round-trip.
    active.activate(spot(0, 5));
    active.activate(FreeSpot(Zone::Cell(7), 0));
    assert!(free_held(active, FreeSpot(Zone::Cell(7), 0), Vec2::ZERO).is_some());
    let board = active.game.clone();
    let checkpoint = active.checkpoint()?;
    assert_eq!(checkpoint.profile, Profile::EightOff);
    assert_eq!(checkpoint.actions.len(), 1);
    let dir =
        std::env::temp_dir().join(format!("solgame-eight-off-route-{:?}", checkpoint.attempt));
    let store = Store::new(dir.join("checkpoint"));
    let history = Ok(History::new(dir.join("history")));
    let result = (|| {
        store.save(&checkpoint)?;
        launch_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            Profile::FreeCell,
            810,
        );
        assert_eq!(free.as_ref().unwrap().game, Game::new(810));
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free, &mut spider, &mut pyramid);
        let restored = free.as_mut().unwrap();
        assert_eq!(restored.game, board);
        assert_eq!(restored.checkpoint()?.attempt, checkpoint.attempt);
        restored.undo();
        assert_eq!(
            restored.game,
            Game::with_profile(810, RulesProfile::EightOff)
        );

        let history_ref = history.as_ref().unwrap();
        let seeded_record = Attempt::resume_unwon(
            checkpoint.attempt,
            Deal {
                variant: NativeVariant::EightOff,
                shuffle_version: checkpoint.shuffle_version,
                seed: checkpoint.seed,
            },
            5000,
        )
        .won(82);
        assert!(history_ref.record(seeded_record)?);
        assert_eq!(
            history_ref
                .summary()?
                .for_variant(NativeVariant::EightOff)
                .wins,
            1
        );
        assert_eq!(
            history_ref
                .summary()?
                .for_variant(NativeVariant::FreeCell)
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
        let active = free.as_ref().unwrap();
        assert_eq!(active.game, Game::with_profile(810, RulesProfile::EightOff));
        assert_ne!(active.checkpoint()?.attempt, checkpoint.attempt);
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(dir))
}

#[test]
fn seahaven_routes_ten_columns_and_persists_a_real_win() -> io::Result<()> {
    use crate::{
        free_held, free_hit, freecell_cell_rank, launch_deal, replace_catalog_deal, DealMotion,
        FreeSpot, PreparedCheckpoint, Table, Zone,
    };
    use macroquad::prelude::Vec2;
    use solgame_app::freecell_game::FreecellGame as Game;
    use solgame_app::{
        history::{History, Variant as NativeVariant},
        resume::{Profile, Store},
    };
    use solgame_core::{freecell::Profile as RulesProfile, Suit};

    let mut picker = Catalog::new(Variant::FreeCell);
    picker.recent_only = false;
    picker.query = "seahaven".into();
    picker.rebuild();
    assert_eq!(picker.matches.len(), 1);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(Variant::Seahaven));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = Table::new(2);
    let (mut free, mut spider, mut pyramid) = (None, None, None);
    replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, chosen);
    let active = free.as_mut().unwrap();
    let initial = Game::with_profile(3, RulesProfile::Seahaven);
    assert_eq!(active.game, initial);
    assert_eq!(active.focus, FreeSpot(Zone::Column(0), 4));
    active.step(-1);
    // From the first column through the top strip to the last column.
    for _ in 0..8 {
        active.step(-1);
    }
    assert_eq!(active.focus, FreeSpot(Zone::Column(9), 4));
    active.step(1);
    assert_eq!(active.focus, FreeSpot(Zone::Cell(0), 0));

    let layout = active.layout();
    let top = layout.top_zones();
    assert_eq!(top.len(), 8);
    for (x, width) in [(0., 1000.), (-250., 1500.)] {
        solgame_app::board::set_visible_span(x, width);
        let mut last_right = x;
        for c in 0..10 {
            let r = layout.slot(Zone::Column(c)).unwrap();
            assert!(r.x >= last_right && r.right() <= x + width);
            assert!(layout.slot(top[0]).unwrap().bottom() < r.y);
            last_right = r.right();
            let card = layout.column(&active.game, c)[4];
            assert_eq!(
                free_hit(active, card.center()),
                Some(FreeSpot(Zone::Column(c), 4))
            );
            assert!(free_held(active, FreeSpot(Zone::Column(c), 4), Vec2::ZERO).is_some());
            assert!(free_held(active, FreeSpot(Zone::Column(c), 3), Vec2::ZERO).is_none());
        }
    }
    solgame_app::board::set_visible_span(0., 1000.);
    assert_eq!(DealMotion::rank(&[5; 10], 9, 4), 49);
    for i in 0..4 {
        assert_eq!(
            freecell_cell_rank(&active.game, 50, i),
            (i < 2).then_some(50 + i)
        );
    }

    let timeline: Vec<(usize, usize)> =
        include_str!("../../../../solgame-core/tests/fixtures/seahaven-seed-3.moves")
            .split_whitespace()
            .map(|pair| {
                let (from, to) = pair.split_once(':').unwrap();
                (from.parse().unwrap(), to.parse().unwrap())
            })
            .collect();
    let spot = |g: &Game, n| match n {
        0..=9 => FreeSpot(Zone::Column(n), g.columns()[n].len().saturating_sub(1)),
        10..=13 => FreeSpot(Zone::Cell(n - 10), 0),
        14..=17 => FreeSpot(Zone::Foundation(Suit::ALL[n - 14]), 0),
        _ => panic!("bad fixture pile"),
    };
    let apply = |active: &mut crate::FreeTable, (from, to)| {
        active.transfer(spot(&active.game, from), spot(&active.game, to));
        assert_eq!(active.focus.0, spot(&active.game, to).0);
    };
    for &mv in &timeline[..13] {
        apply(active, mv);
    }
    let board = active.game.clone();
    let checkpoint = active.checkpoint()?;
    assert_eq!(checkpoint.profile, Profile::Seahaven);
    assert_eq!(checkpoint.actions.len(), 13);
    let dir = std::env::temp_dir().join(format!("solgame-seahaven-route-{:?}", checkpoint.attempt));
    let store = Store::new(dir.join("checkpoint"));
    let history = Ok(History::new(dir.join("history")));
    let result = (|| {
        store.save(&checkpoint)?;
        let bytes = std::fs::read(dir.join("checkpoint"))?;
        // These exact new codes cannot silently become Eight Off reserve cells.
        assert!(bytes.windows(4).any(|record| record == [1, 20, 1, 1]));
        assert!(bytes.windows(4).any(|record| record == [1, 20, 1, 21]));
        launch_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            Profile::EightOff,
            3,
        );
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free, &mut spider, &mut pyramid);
        let active = free.as_mut().unwrap();
        assert_eq!(active.game, board);
        assert_eq!(active.checkpoint()?.attempt, checkpoint.attempt);
        active.undo();
        assert_eq!(active.checkpoint()?.actions.len(), 12);
        for &mv in &timeline[12..] {
            apply(active, mv);
        }
        assert!(active.game.is_won());

        let history_ref = history.as_ref().unwrap();
        let win = active.observe_win().unwrap();
        assert_eq!(win.deal.variant, NativeVariant::Seahaven);
        assert_eq!(win.attempt, checkpoint.attempt);
        assert_eq!(win.moves, timeline.len() as u64);
        assert!(history_ref.record(win)?);
        active.undo();
        assert!(!active.game.is_won());
        apply(active, *timeline.last().unwrap());
        assert!(active.observe_win().is_none());
        let stats = history_ref.summary()?;
        assert_eq!(stats.for_variant(NativeVariant::Seahaven).wins, 1);
        assert_eq!(stats.for_variant(NativeVariant::EightOff).wins, 0);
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
        let active = free.as_ref().unwrap();
        assert_eq!(active.game, initial);
        assert_ne!(active.checkpoint()?.attempt, checkpoint.attempt);
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(dir))
}
