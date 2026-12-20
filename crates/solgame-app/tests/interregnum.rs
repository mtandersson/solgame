use solgame_app::{
    board::BoardLayout,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
};
use solgame_core::{
    engine::{foundation_routes::INTERREGNUM, save::SaveGame, Action, Game as _, ZoneId, ZoneRole},
    Rank, Suit,
};

fn single(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, to, count: 1 }
}

#[test]
fn seeded_foundation_accepts_only_its_exact_indicator_as_the_thirteenth_card() -> std::io::Result<()>
{
    let mut table = GenericTable::new(INTERREGNUM, 110)?;
    let spec = table.game.spec();
    let rows = spec.zones_of(ZoneRole::Tableau);
    let homes = spec.zones_of(ZoneRole::Foundation);
    let markers = spec.zones_of(ZoneRole::Reserve);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    assert_eq!((rows.len(), homes.len(), markers.len()), (8, 8, 8));
    assert_eq!(table.game.zone(stock).len(), 88);
    assert!(spec.first_of(ZoneRole::Waste).is_none());
    assert!(!spec.has_manual_redeal());
    assert!(homes.iter().all(|&home| table.game.zone(home).is_empty()));

    assert_eq!(table.game.indicator_start_rank(homes[0]), Some(Rank::Ace));
    assert_eq!(table.game.indicator_start_rank(homes[6]), Some(Rank::King));
    assert_eq!(table.game.zone(markers[0])[0].card.rank, Rank::King);
    assert!(!table.game.can_lift(markers[0], 1));
    assert!(!table.game.can_apply(single(markers[0], homes[6])));
    assert!(!table.game.can_apply(single(markers[6], homes[6])));
    assert!(table.game.can_apply(single(rows[2], homes[0])));
    assert!(!table.game.can_apply(single(rows[0], rows[2])));
    assert!(table.game.can_apply(single(rows[0], homes[6])));
    let matched = table.game.zone(markers[6])[0];
    assert_eq!(
        (matched.card.rank, matched.card.suit),
        (Rank::Queen, Suit::Hearts)
    );

    for (i, ordinary) in [
        Some((0, 6)),
        Some((2, 6)),
        Some((5, 5)),
        None,
        Some((3, 6)),
        Some((1, 6)),
        Some((1, 6)),
        Some((4, 6)),
        Some((5, 1)),
        Some((2, 6)),
        Some((7, 6)),
        Some((0, 6)),
        Some((4, 6)),
        Some((3, 6)),
        None,
        Some((7, 3)),
        None,
        Some((6, 6)),
    ]
    .into_iter()
    .enumerate()
    {
        let action = ordinary.map_or(Action::DealRow, |(from, to)| single(rows[from], homes[to]));
        table
            .execute(action)
            .unwrap_or_else(|error| panic!("seed 110 step {i}: {action:?}: {error:?}"));
        if i == 2 {
            assert!(table.game.zone(rows[0]).is_empty());
            assert!(table.game.zone(rows[2]).is_empty());
            assert!(table.game.zone(rows[5]).is_empty());
        }
        if i == 3 {
            assert_eq!(table.game.zone(stock).len(), 80);
            for row in [0, 2, 5] {
                assert!(table.game.zone(rows[row])[0].face_up);
            }
        }
        if i == 4 {
            let cards = table.game.zone(homes[6]);
            assert_eq!(
                cards.iter().map(|c| c.card.rank).collect::<Vec<_>>(),
                [Rank::King, Rank::Ace, Rank::Two]
            );
            assert!(cards.windows(2).any(|p| p[0].card.suit != p[1].card.suit));
        }
    }

    let before = table.game.clone();
    assert_eq!(table.game.zone(homes[6]).len(), 12);
    assert_eq!(
        table.game.zone(homes[6]).last().unwrap().card.rank,
        Rank::Jack
    );
    assert_eq!(table.game.zone(markers[1])[0].card.rank, Rank::Queen);
    assert_eq!(
        table.game.zone(rows[4]).last().unwrap().card.rank,
        Rank::Queen
    );
    assert!(!table.game.can_apply(single(markers[1], homes[6])));
    assert!(!table.game.can_apply(single(rows[4], homes[6])));
    assert!(!table.game.can_apply(single(markers[6], homes[1])));
    assert!(table.game.can_lift(markers[6], 1));
    assert!(table
        .game
        .legal_actions()
        .contains(&single(markers[6], homes[6])));

    let board = GenericBoard::new(&table.game, BoardLayout::KLONDIKE);
    for zone in [markers[6], homes[6]] {
        let rect = board.card_rects(&table.game, zone).last().copied().unwrap();
        assert_eq!(board.hit(&table.game, rect.center()).unwrap().zone, zone);
    }
    table.transfer(
        Spot {
            zone: markers[6],
            index: 0,
        },
        Spot {
            zone: homes[6],
            index: 11,
        },
    );
    assert!(table.game.zone(markers[6]).is_empty());
    assert_eq!(table.game.zone(homes[6])[12], matched);
    let save = table.save()?;
    assert_eq!(save.actions.last(), Some(&single(markers[6], homes[6])));
    assert_eq!(
        SaveGame::decode(&save.encode().unwrap())
            .unwrap()
            .replay()
            .unwrap(),
        table.game
    );
    let after = table.game.clone();
    table.undo();
    assert_eq!(table.game.view(), before.view());
    table.redo();
    assert_eq!(table.game, after);

    let mut remaining = before;
    for _ in 3..11 {
        assert!(remaining.can_apply(Action::DealRow));
        remaining.apply(Action::DealRow).unwrap();
    }
    assert!(remaining.zone(stock).is_empty());
    assert!(!remaining.can_apply(Action::DealRow));
    assert!(!remaining.can_apply(Action::Draw));
    assert!(!remaining.can_apply(Action::Redeal));
    Ok(())
}
