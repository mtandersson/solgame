use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{assist, bristol::BRISTOL, save::SaveGame, Action, Game as _, ZoneId, ZoneRole},
    Rank, Suit,
};

fn top(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
    let area = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let hit = board.hit(&table.game, area.center()).unwrap();
    assert_eq!(hit.zone, zone);
    Spot {
        zone,
        index: hit.index,
    }
}

fn one(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, to, count: 1 }
}

#[test]
fn bristol_wastes_are_independent_and_foundations_ignore_suit() -> std::io::Result<()> {
    let mut table = GenericTable::new(BRISTOL, 0)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let wastes = spec.zones_of(ZoneRole::Waste);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), BRISTOL);
    assert_eq!(
        (
            cols.len(),
            bases.len(),
            wastes.len(),
            table.game.zone(stock).len()
        ),
        (8, 4, 3, 28)
    );
    assert!(cols.iter().all(|&zone| {
        let pile = table.game.zone(zone);
        pile.len() == 3 && pile.iter().all(|card| card.face_up)
    }));
    assert_eq!(
        table
            .game
            .zone(cols[6])
            .iter()
            .map(|card| card.instance.0)
            .collect::<Vec<_>>(),
        [25, 3, 48]
    );
    assert!(bases
        .iter()
        .all(|&zone| spec.zones[zone.index()].fixed_suit.is_none()));
    assert!(table.game.check(Action::Draw).is_err());
    table.activate(top(&table, &geometry, stock));
    for (&zone, (rank, suit)) in wastes.iter().zip([
        (Rank::Ace, Suit::Diamonds),
        (Rank::Eight, Suit::Diamonds),
        (Rank::Eight, Suit::Hearts),
    ]) {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), 1);
        assert_eq!((pile[0].card.rank, pile[0].card.suit), (rank, suit));
        assert!(pile[0].face_up);
    }
    assert!(bases
        .iter()
        .all(|&base| table.game.can_apply(one(wastes[0], base))));
    assert_eq!(
        assist::foundation_action(&table.game, wastes[0]),
        Some(one(wastes[0], bases[0]))
    );
    assert_eq!(
        assist::safe_foundation_action(&table.game),
        Some(one(wastes[0], bases[0]))
    );
    assert!(table.game.can_apply(Action::DealRow)); // draw is allowed while an Ace can be played
    assert!(!table.game.can_apply(one(cols[1], wastes[0])));
    assert!(!table.game.can_apply(one(wastes[1], wastes[2])));

    let source = top(&table, &geometry, wastes[1]);
    let offset = table.ordinal(source) as i32 - table.ordinal(table.focus) as i32;
    table.change_pile(offset);
    assert_eq!(table.focus, source);
    let before_row = table.game.clone();
    table.draw();
    assert_eq!(table.focus, top(&table, &geometry, wastes[1]));
    assert_eq!(table.focus.index, 1);
    assert!(table.lift(source).is_none()); // no longer the top of waste 2
    table.undo();
    assert_eq!(table.game, before_row);
    assert_eq!(table.focus, source);
    table.transfer(
        top(&table, &geometry, wastes[0]),
        top(&table, &geometry, bases[3]),
    );
    table.transfer(
        top(&table, &geometry, cols[1]),
        top(&table, &geometry, bases[3]),
    );
    let home = table.game.zone(bases[3]);
    assert_eq!(
        home.iter()
            .map(|c| (c.card.rank, c.card.suit))
            .collect::<Vec<_>>(),
        [(Rank::Ace, Suit::Diamonds), (Rank::Two, Suit::Hearts)]
    );
    assert!(table.game.zone(wastes[0]).is_empty());
    assert!(!table.game.can_apply(one(bases[3], cols[2])));
    let history = History::new(std::env::temp_dir().join("solgame-bristol-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut restored = GenericTable::from_save(saved, &history)?;
    assert_eq!(restored.game, table.game);
    restored.undo();
    assert_eq!(restored.game.zone(bases[3]).len(), 1);
    restored.redo();
    assert_eq!(restored.game, table.game);

    let mut clear = GenericTable::new(BRISTOL, 0)?;
    for (a, b) in [(0, 6), (4, 5), (0, 4), (0, 5)] {
        clear.transfer(
            top(&clear, &geometry, cols[a]),
            top(&clear, &geometry, cols[b]),
        );
    }
    assert!(clear.game.zone(cols[0]).is_empty());
    assert!(!clear.game.can_apply(one(cols[2], cols[0])));
    clear.draw();
    assert!(clear.game.zone(cols[0]).is_empty());
    assert!(!clear.game.can_apply(one(wastes[0], cols[0])));
    Ok(())
}

#[test]
fn bristol_final_partial_row_targets_only_first_waste_and_never_recycles() -> std::io::Result<()> {
    let mut table = GenericTable::new(BRISTOL, 0)?;
    let spec = table.game.spec();
    let wastes = spec.zones_of(ZoneRole::Waste);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    for (width, height) in [(680_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for n in 0..16 {
            let zone = ZoneId(n);
            let area = geometry.slot(zone).unwrap();
            let physical = vec2((area.center().x - left) * scale, area.center().y * scale);
            assert!(
                physical.x > 0. && physical.x < width && physical.y > 0. && physical.y < height
            );
            assert_eq!(top(&table, &geometry, zone).zone, zone);
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    for _ in 0..9 {
        table.draw();
    }
    assert_eq!(table.game.zone(stock).len(), 1);
    let before = table.game.clone();
    table.activate(top(&table, &geometry, stock));
    assert_eq!(
        wastes
            .iter()
            .map(|&zone| table.game.zone(zone).len())
            .collect::<Vec<_>>(),
        [10, 9, 9]
    );
    let last = table.game.zone(wastes[0]).last().unwrap().card;
    assert_eq!((last.rank, last.suit), (Rank::Eight, Suit::Spades));
    assert!(wastes[1..]
        .iter()
        .all(|&zone| table.game.zone(zone) == before.zone(zone)));
    assert!(table.game.zone(stock).is_empty());
    assert!(!table.game.can_apply(Action::DealRow));
    table.draw();
    assert_eq!(table.game.move_count(), 10);
    table.undo();
    assert_eq!(table.game, before);
    Ok(())
}

#[test]
fn bristol_seed_2_plays_all_cards_to_four_mixed_foundations() -> std::io::Result<()> {
    const WIN: &[(usize, usize)] = &[
        (0, 11),
        (3, 12),
        (0, 1),
        (0, 1),
        (2, 5),
        (1, 2),
        (1, 4),
        (2, 4),
        (2, 1),
        (2, 11),
        (7, 11),
        (3, 1),
        (15, 15),
        (8, 1),
        (1, 4),
        (4, 6),
        (15, 15),
        (8, 13),
        (9, 11),
        (5, 11),
        (5, 11),
        (5, 11),
        (5, 11),
        (1, 11),
        (1, 11),
        (1, 11),
        (7, 11),
        (7, 11),
        (10, 12),
        (3, 12),
        (6, 4),
        (15, 15),
        (9, 12),
        (1, 12),
        (9, 12),
        (1, 6),
        (15, 15),
        (15, 15),
        (10, 12),
        (4, 12),
        (4, 12),
        (4, 12),
        (4, 12),
        (15, 15),
        (8, 12),
        (9, 4),
        (15, 15),
        (9, 14),
        (15, 15),
        (8, 12),
        (9, 13),
        (4, 13),
        (4, 13),
        (10, 6),
        (8, 6),
        (15, 15),
        (8, 13),
        (6, 13),
        (6, 13),
        (6, 13),
        (6, 13),
        (6, 14),
        (10, 14),
        (9, 14),
        (10, 13),
        (8, 13),
        (15, 15),
        (8, 4),
        (8, 4),
        (8, 14),
        (9, 14),
        (10, 14),
        (10, 4),
        (10, 14),
        (9, 14),
        (4, 14),
        (4, 14),
        (4, 13),
        (4, 13),
        (10, 14),
        (6, 14),
    ];
    let mut table = GenericTable::new(BRISTOL, 2)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Tableau);
    piles.extend(spec.zones_of(ZoneRole::Waste));
    piles.extend(spec.zones_of(ZoneRole::Foundation));
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    let history = History::new(std::env::temp_dir().join("solgame-bristol-win"));
    for (turn, &(from, to)) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before turn {turn}");
        if turn == WIN.len() - 1 {
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let restored = GenericTable::from_save(saved, &history)?;
            assert_eq!(restored.game, table.game);
            table = restored;
        }
        if from == 15 {
            table.activate(top(&table, &geometry, stock));
        } else {
            table.transfer(
                top(&table, &geometry, piles[from]),
                top(&table, &geometry, piles[to]),
            );
        }
        assert_eq!(table.game.move_count(), turn + 1);
    }
    assert!(table.game.is_won());
    assert!(piles[..11]
        .iter()
        .all(|&zone| table.game.zone(zone).is_empty()));
    assert!(piles[11..]
        .iter()
        .all(|&zone| table.game.zone(zone).len() == 13));
    Ok(())
}

#[test]
fn bristol_auto_sends_aces_at_once_and_finishes_from_all_three_wastes() -> std::io::Result<()> {
    // Reachable seed-102 preparation: d deals a normal stock row; s:f moves
    // one exposed card from source s to foundation f. Sources are numbered
    // waste 0..2, then tableau 3..10, matching the shared proof's source order.
    const PREP: &str = "
        d 2:0 d d 2:0 4:0 4:1 5:0 0:0 7:0 d 2:1 10:1 10:2 d 2:3 d
        0:0 1:2 0:2 0:0 0:1 7:1 7:0 0:0 3:0 5:0 4:0 5:3 1:3 1:1 3:1
        2:1 1:1 8:1 6:1 2:1 3:1 d d 0:2 0:2 1:3 2:2 1:2 6:2 1:2 6:2
        8:3 2:3 9:2 1:2 8:2 d d
    ";
    let mut table = GenericTable::new(BRISTOL, 102)?;
    let spec = table.game.spec();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let wastes = spec.zones_of(ZoneRole::Waste);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let mut sources = wastes.clone();
    sources.extend(spec.zones_of(ZoneRole::Tableau));
    let geometry = GenericBoard::for_game(&table.game);

    for (turn, command) in PREP.split_ascii_whitespace().enumerate() {
        if turn == 1 {
            let before = table.game.clone();
            assert!(!before.zone(stock).is_empty());
            assert!(before.can_apply(one(wastes[2], bases[0])));
            assert!(assist::finish_plan(&before).is_none());
            let mut auto = GenericTable::new(BRISTOL, 102)?;
            auto.activate(top(&auto, &geometry, stock));
            auto.toggle_autoplay();
            auto.advance_autoplay(1., false);
            assert_eq!(auto.game.zone(bases[0]).len(), 1);
            table.toggle_autoplay();
        }
        if command == "d" {
            table.activate(top(&table, &geometry, stock));
        } else {
            let (source, base) = command.split_once(':').unwrap();
            let from = sources[source.parse::<usize>().unwrap()];
            let to = bases[base.parse::<usize>().unwrap()];
            table.transfer(top(&table, &geometry, from), top(&table, &geometry, to));
        }
        assert_eq!(table.game.move_count(), turn + 1, "prep step {turn}");
    }

    assert!(table.game.zone(stock).is_empty());
    assert!(wastes.iter().all(|&zone| !table.game.zone(zone).is_empty()));
    let finish = [0, 0, 10, 1, 2, 9, 9].map(|i| one(sources[i], bases[3]));
    assert_eq!(assist::finish_plan(&table.game), Some(finish.to_vec()));
    let mut expected = table.game.clone();
    let prepared = table.game.move_count();
    // The initial idle frame only re-arms Auto after the last manual deal.
    table.advance_autoplay(10., false);
    assert_eq!(table.game.move_count(), prepared);
    assert!(table.autoplay_enabled() && table.autoplay);
    for (step, action) in finish.into_iter().enumerate() {
        expected.apply(action).unwrap();
        let now = 20. + 2. * step as f64;
        table.advance_autoplay(now, false);
        assert_eq!(table.game.move_count(), prepared + step + 1);
        assert_eq!(table.game.view(), expected.view());
        table.advance_autoplay(now, false);
        assert_eq!(table.game.move_count(), prepared + step + 1);
    }
    assert!(table.game.is_won());
    assert!(table.autoplay_enabled() && !table.autoplay);
    assert!(wastes.iter().all(|&zone| table.game.zone(zone).is_empty()));
    assert!(bases.iter().all(|&zone| table.game.zone(zone).len() == 13));
    Ok(())
}
