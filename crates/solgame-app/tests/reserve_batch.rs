use macroquad::math::vec2;
use solgame_app::{
    board::set_visible_span,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
    host::Projection,
};
use solgame_core::engine::{save::SaveGame, Action, Game as _, RuleGame, ZoneId, ZoneRole};

fn top(table: &GenericTable, zone: ZoneId, count: usize) -> Spot {
    let board = GenericBoard::for_game(&table.game);
    let rects = board.card_rects(&table.game, zone);
    let i = rects.len().saturating_sub(count);
    let rect = rects
        .get(i)
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let point = if count > 1 {
        vec2(rect.center().x, rect.y + 2.)
    } else {
        rect.center()
    };
    let hit = board.hit(&table.game, point).unwrap();
    assert_eq!((hit.zone, hit.index), (zone, i));
    Spot { zone, index: i }
}

fn play(table: &mut GenericTable, from: ZoneId, to: ZoneId, count: u8, id: usize) {
    let cards = table.game.zone(from);
    assert_eq!(cards[cards.len() - usize::from(count)].instance.0, id);
    let n = table.game.move_count();
    table.transfer(top(table, from, count.into()), top(table, to, 1));
    assert_eq!(table.game.move_count(), n + 1);
}

fn replay(table: &GenericTable, initial: &RuleGame) -> std::io::Result<()> {
    let history = History::new(std::env::temp_dir().join("solgame-single-use-reserve-saves"));
    let save = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(save, &history)?;
    assert_eq!(resumed.game, table.game);
    for _ in 0..table.game.move_count() {
        resumed.undo();
    }
    assert_eq!(resumed.game, *initial);
    Ok(())
}

#[test]
fn single_use_reserve_games_share_opening_navigation_and_projected_targets() -> std::io::Result<()>
{
    for (id, heights, reserves, predeal) in [
        ("king-albert", &[1, 2, 3, 4, 5, 6, 7, 8, 9][..], 7, false),
        ("raglan", &[1, 2, 3, 4, 5, 6, 7, 7, 7][..], 6, true),
        ("brigade", &[5; 7][..], 13, true),
        ("stonewall", &[6; 6][..], 16, false),
    ] {
        let table = GenericTable::new(id, 0)?;
        let game = &table.game;
        let stockless = game.spec().first_of(ZoneRole::Stock).is_none()
            && game.spec().first_of(ZoneRole::Waste).is_none();
        assert!(stockless);
        let cols = game.spec().zones_of(ZoneRole::Tableau);
        let reserve = game.spec().zones_of(ZoneRole::Reserve);
        let homes = game.spec().zones_of(ZoneRole::Foundation);
        assert_eq!(cols.len(), heights.len());
        assert_eq!(reserve.len(), reserves);
        assert_eq!(homes.len(), 4);
        for (&col, &height) in cols.iter().zip(heights) {
            assert_eq!(game.zone(col).len(), height);
            for (i, card) in game.zone(col).iter().enumerate() {
                assert_eq!(card.face_up, id != "stonewall" || i % 2 == 1);
            }
        }
        for r in reserve {
            assert_eq!(game.zone(r).len(), 1);
            assert!(game.zone(r)[0].face_up);
        }
        for home in homes {
            assert_eq!(game.zone(home).len(), usize::from(predeal));
            if let Some(card) = game.zone(home).last() {
                assert_eq!(card.card.rank, solgame_core::Rank::Ace);
                assert_eq!(
                    Some(card.card.suit),
                    game.spec().zones[home.index()].fixed_suit
                );
            }
        }
        let mut instances: Vec<_> = game
            .view()
            .zones
            .iter()
            .flat_map(|z| z.cards.iter().map(|c| c.instance.0))
            .collect();
        instances.sort_unstable();
        assert_eq!(instances, (0..52).collect::<Vec<_>>());

        for screen in [vec2(640., 360.), vec2(1280., 720.)] {
            let projection = Projection::fit(screen, vec2(1000., 685.), 0., 1., vec2(0., 0.));
            let bounds = projection.bounds();
            set_visible_span(bounds.x, bounds.w);
            let board = GenericBoard::for_game(game);
            for zone in &game.view().zones {
                let area = board
                    .card_rects(game, zone.id)
                    .last()
                    .copied()
                    .unwrap_or_else(|| board.slot(zone.id).unwrap());
                let device = projection.device(area.center());
                assert!(
                    device.x > 0. && device.x < screen.x && device.y > 0. && device.y < screen.y,
                    "{id} {:?} {device:?}",
                    zone.id
                );
                assert_eq!(
                    board.hit(game, projection.logical(device)).unwrap().zone,
                    zone.id
                );
            }
        }
    }
    set_visible_span(0., 1000.);
    Ok(())
}

#[test]
fn single_use_reserve_routes_cover_takeback_packing_and_reveal() -> std::io::Result<()> {
    for (id, seed) in [
        ("king-albert", 0),
        ("king-albert", 6),
        ("raglan", 0),
        ("raglan", 4),
        ("brigade", 0),
        ("stonewall", 0),
    ] {
        let mut table = GenericTable::new(id, seed)?;
        let initial = table.game.clone();
        let cols = initial.spec().zones_of(ZoneRole::Tableau);
        let reserve = initial.spec().zones_of(ZoneRole::Reserve);
        let homes = initial.spec().zones_of(ZoneRole::Foundation);
        match (id, seed) {
            ("king-albert", 0) => {
                play(&mut table, reserve[4], cols[0], 1, 8);
                assert!(!table.game.can_apply(Action::Move {
                    from: cols[0],
                    to: reserve[4],
                    count: 1
                }));
            }
            ("king-albert", 6) => {
                assert_eq!(initial.zone(cols[3])[2].instance.0, 40);
                assert!(!table.game.can_apply(Action::Move {
                    from: cols[3],
                    to: cols[2],
                    count: 2
                }));
            }
            ("raglan", 0) => {
                play(&mut table, reserve[2], cols[4], 1, 40);
                play(&mut table, reserve[1], homes[1], 1, 14);
            }
            ("raglan", 4) => play(&mut table, homes[0], cols[8], 1, 0),
            ("brigade", 0) => {
                assert_eq!(
                    initial.zone(reserve[3])[0].card.suit.is_red(),
                    initial.zone(cols[6]).last().unwrap().card.suit.is_red()
                );
                play(&mut table, reserve[3], cols[6], 1, 10);
            }
            ("stonewall", 0) => {
                play(&mut table, cols[1], cols[4], 1, 26);
                assert_eq!(table.game.zone(cols[1]).last().unwrap().instance.0, 20);
                assert!(table.game.zone(cols[1]).last().unwrap().face_up);
                play(&mut table, cols[4], cols[3], 2, 1);
                assert_eq!(table.game.zone(cols[4]).last().unwrap().instance.0, 22);
                assert!(table.game.zone(cols[4]).last().unwrap().face_up);
                play(&mut table, reserve[6], homes[0], 1, 0);
            }
            _ => unreachable!(),
        }
        replay(&table, &initial)?;
    }
    Ok(())
}

#[test]
fn stacked_reserve_profiles_have_exact_visible_openings_and_separate_capacity(
) -> std::io::Result<()> {
    for (id, capacity) in [("needle", 18), ("haystack", 8), ("pitchfork", 8)] {
        let mut table = GenericTable::new(id, 0)?;
        let initial = table.game.clone();
        let columns = initial.spec().zones_of(ZoneRole::Tableau);
        let reserve = initial.spec().first_of(ZoneRole::Reserve).unwrap();
        assert_eq!(initial.spec().zones_of(ZoneRole::Reserve), [reserve]);
        assert_eq!(
            initial.spec().zones[reserve.index()].capacity,
            Some(capacity)
        );
        assert_eq!(
            columns
                .iter()
                .map(|&z| initial.zone(z).len())
                .collect::<Vec<_>>(),
            [8, 8, 4, 2, 0, 2, 4, 8, 8]
        );
        assert_eq!(
            initial
                .zone(reserve)
                .iter()
                .map(|c| c.instance.0)
                .collect::<Vec<_>>(),
            [35, 12, 29, 18, 43, 32, 3, 51]
        );
        assert!(initial
            .view()
            .zones
            .iter()
            .all(|z| z.cards.iter().all(|c| c.face_up)));
        assert!(!initial.can_lift(reserve, 2));
        let into_reserve = |from| Action::Move {
            from,
            to: reserve,
            count: 1,
        };
        assert_eq!(
            table.game.can_apply(into_reserve(columns[0])),
            id == "needle"
        );
        play(&mut table, reserve, columns[4], 1, 51);
        assert_eq!(
            table.game.can_apply(into_reserve(columns[0])),
            id != "pitchfork"
        );
        if id != "pitchfork" {
            play(&mut table, columns[0], reserve, 1, 40);
        }
        assert_eq!(
            table.game.can_apply(into_reserve(columns[1])),
            id == "needle"
        );
        if id == "needle" {
            play(&mut table, columns[1], reserve, 1, 8);
            for from in columns.iter().copied().cycle() {
                if table.game.zone(reserve).len() == 18 {
                    break;
                }
                if let Some(card) = table.game.zone(from).last() {
                    let instance = card.instance.0;
                    play(&mut table, from, reserve, 1, instance);
                }
            }
            assert!(columns
                .iter()
                .all(|&from| !table.game.can_apply(into_reserve(from))));
        }
        for screen in [vec2(640., 360.), vec2(1280., 720.)] {
            let projection = Projection::fit(screen, vec2(1000., 685.), 0., 1., vec2(0., 0.));
            let bounds = projection.bounds();
            set_visible_span(bounds.x, bounds.w);
            let board = GenericBoard::for_game(&table.game);
            for zone in &table.game.view().zones {
                let area = board
                    .card_rects(&table.game, zone.id)
                    .last()
                    .copied()
                    .unwrap_or_else(|| board.slot(zone.id).unwrap());
                let device = projection.device(area.center());
                assert!(
                    device.x > 0. && device.x < screen.x && device.y > 0. && device.y < screen.y
                );
                assert_eq!(
                    board
                        .hit(&table.game, projection.logical(device))
                        .unwrap()
                        .zone,
                    zone.id
                );
            }
        }
        replay(&table, &initial)?;
        let mut table = GenericTable::new(id, 39)?;
        let initial = table.game.clone();
        let spades = initial.spec().zones_of(ZoneRole::Foundation)[3];
        play(&mut table, reserve, spades, 1, 39);
        assert_eq!(
            table.game.can_apply(into_reserve(spades)),
            id != "pitchfork"
        );
        if id != "pitchfork" {
            play(&mut table, spades, reserve, 1, 39);
        }
        replay(&table, &initial)?;
    }
    set_visible_span(0., 1000.);
    Ok(())
}
