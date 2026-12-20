use solgame_app::{
    board::BoardLayout,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
};
use solgame_core::{
    engine::{
        assist::safe_foundation_action,
        foundation_routes::{ACES_AND_KINGS, BETSY_ROSS, CALCULATION, ODD_AND_EVEN},
        save::SaveGame,
        Action, Game as _, IllegalMove, RuleGame, ZoneId, ZoneRole,
    },
    Rank, Suit,
};

fn single(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, to, count: 1 }
}

fn transfer(table: &mut GenericTable, from: ZoneId, to: ZoneId) {
    table.transfer(
        Spot {
            zone: from,
            index: table.game.zone(from).len() - 1,
        },
        Spot {
            zone: to,
            index: table.game.zone(to).len().saturating_sub(1),
        },
    );
}

fn replay(table: &GenericTable) -> std::io::Result<RuleGame> {
    Ok(SaveGame::decode(&table.save()?.encode().unwrap())
        .unwrap()
        .replay()
        .unwrap())
}

#[test]
fn calculation_uses_one_open_stock_card_and_separate_holding_piles() -> std::io::Result<()> {
    let mut table = GenericTable::new(CALCULATION, 4)?;
    let spec = table.game.spec();
    let w = spec.first_of(ZoneRole::Waste).unwrap();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let rows = spec.zones_of(ZoneRole::Tableau);
    let homes = spec.zones_of(ZoneRole::Foundation);
    assert_eq!(table.game.zone(stock).len(), 47);
    assert!(table.game.zone(stock).iter().all(|c| !c.face_up));
    assert_eq!(table.game.zone(w)[0].card.rank, Rank::Eight);
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::DoesNotFit));
    assert_eq!(safe_foundation_action(&table.game), None);
    assert!(!table.game.can_apply(single(w, homes[0])));
    assert!(table.game.can_apply(single(w, homes[3])));
    let before = table.game.clone();
    transfer(&mut table, w, rows[0]);
    assert_eq!(table.game.zone(rows[0])[0].card.rank, Rank::Eight);
    assert!(!table.game.can_apply(single(rows[0], rows[1])));
    table.execute(Action::Draw).unwrap();
    assert_eq!(table.game.zone(w)[0].card.rank, Rank::Nine);
    transfer(&mut table, rows[0], homes[3]);
    assert_eq!(
        table.game.zone(homes[3]).last().unwrap().card.rank,
        Rank::Eight
    );
    assert_eq!(replay(&table)?, table.game);
    for _ in 0..3 {
        table.undo();
    }
    assert_eq!(table.game.view(), before.view());
    Ok(())
}

#[test]
fn betsy_ross_indicators_are_immovable_and_only_two_recycles_are_allowed() -> std::io::Result<()> {
    let mut table = GenericTable::new(BETSY_ROSS, 2)?;
    let spec = table.game.spec();
    let w = spec.first_of(ZoneRole::Waste).unwrap();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let indicators = spec.zones_of(ZoneRole::Discard);
    let homes = spec.zones_of(ZoneRole::Foundation);
    assert!(spec.zones_of(ZoneRole::Tableau).is_empty());
    assert_eq!(table.game.zone(stock).len(), 43);
    for (&id, rank) in indicators
        .iter()
        .zip([Rank::Ace, Rank::Two, Rank::Three, Rank::Four])
    {
        assert_eq!(table.game.zone(id)[0].card.rank, rank);
        assert!(homes
            .iter()
            .all(|&home| !table.game.can_apply(single(id, home))));
    }
    let initial_waste = table.game.zone(w)[0];
    assert_eq!(initial_waste.card.rank, Rank::Nine);
    transfer(&mut table, w, homes[2]);
    assert_eq!(table.game.zone(homes[2]).last().unwrap(), &initial_waste);
    table.undo();
    for _ in 0..2 {
        while !table.game.zone(stock).is_empty() {
            table.execute(Action::Draw).unwrap();
        }
        let before = table.game.clone();
        table.execute(Action::Draw).unwrap();
        assert!(table.game.zone(w).is_empty());
        assert_eq!(
            table.game.zone(stock).last().unwrap().instance,
            initial_waste.instance
        );
        table.undo();
        assert_eq!(table.game.view(), before.view());
        table.redo();
        assert!(table.game.zone(w).is_empty());
    }
    while !table.game.zone(stock).is_empty() {
        table.execute(Action::Draw).unwrap();
    }
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoRedeals));
    assert_eq!(replay(&table)?, table.game);
    Ok(())
}

#[test]
fn ace_and_king_homes_use_different_directions_and_stock_refills_once() -> std::io::Result<()> {
    let mut table = GenericTable::new(ACES_AND_KINGS, 221)?;
    let spec = table.game.spec();
    let rows = spec.zones_of(ZoneRole::Tableau);
    let homes = spec.zones_of(ZoneRole::Foundation);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    assert_eq!(table.game.zone(stock).len(), 73);
    let starting = table.game.clone();
    assert_eq!(table.game.zone(rows[1])[0].card.rank, Rank::Ace);
    assert_eq!(table.game.zone(rows[0])[0].card.rank, Rank::King);
    assert!(!table.game.can_apply(single(rows[1], homes[4])));
    transfer(&mut table, rows[1], homes[0]);
    assert_eq!(table.game.zone(rows[1]).len(), 1);
    let replacement = table.game.zone(rows[1])[0];
    assert!(replacement.face_up);
    assert_eq!(
        (replacement.card.rank, replacement.card.suit),
        (Rank::Two, Suit::Diamonds)
    );
    assert_eq!(table.game.zone(stock).len(), 72);
    assert_ne!(
        replacement.card.suit,
        table.game.zone(homes[0])[0].card.suit
    );
    table.undo();
    assert_eq!(table.game.view(), starting.view());
    table.redo();
    transfer(&mut table, rows[1], homes[0]);
    transfer(&mut table, rows[0], homes[4]);
    assert_eq!(table.game.zone(homes[4])[0].card.rank, Rank::King);
    transfer(&mut table, homes[4], homes[5]);
    assert!(table.game.zone(homes[4]).is_empty());
    assert_eq!(table.game.zone(homes[5])[0].card.rank, Rank::King);
    assert_eq!(replay(&table)?, table.game);
    Ok(())
}

#[test]
fn odd_and_even_refills_from_waste_before_stock() -> std::io::Result<()> {
    let mut table = GenericTable::new(ODD_AND_EVEN, 3)?;
    let spec = table.game.spec();
    let r = spec.zones_of(ZoneRole::Reserve);
    let h = spec.zones_of(ZoneRole::Foundation);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    assert_eq!(table.game.zone(stock).len(), 95);
    assert!(table.game.zone(waste).is_empty());
    assert_eq!(
        (
            table.game.zone(r[4])[0].card.rank,
            table.game.zone(r[4])[0].card.suit
        ),
        (Rank::Two, Suit::Diamonds)
    );
    let first = table.game.zone(stock).last().unwrap().instance;
    assert!(!table.game.can_apply(single(r[4], h[4])));
    transfer(&mut table, r[4], h[5]);
    assert_eq!(table.game.zone(r[4])[0].instance, first);
    assert!(table.game.zone(r[4])[0].face_up);
    table.execute(Action::Draw).unwrap();
    let second = table.game.zone(waste)[0].instance;
    let left = table.game.zone(stock).len();
    assert_eq!(table.game.zone(r[6])[0].card.suit, Suit::Spades);
    transfer(&mut table, r[6], h[7]);
    assert_eq!(table.game.zone(r[6])[0].instance, second);
    assert!(table.game.zone(waste).is_empty());
    assert_eq!(table.game.zone(stock).len(), left);
    assert_eq!(replay(&table)?, table.game);
    Ok(())
}

#[test]
fn foundation_route_games_place_every_zone_within_the_logical_board() {
    for id in [CALCULATION, BETSY_ROSS, ACES_AND_KINGS, ODD_AND_EVEN] {
        let active = GenericTable::new(id, 3).unwrap();
        let board = GenericBoard::new(&active.game, BoardLayout::KLONDIKE);
        let mut centers = Vec::new();
        for (i, _) in active.game.spec().zones.iter().enumerate() {
            let zone = ZoneId(i as u16);
            let slot = board.slot(zone).expect("every zone drawn");
            assert!(slot.x >= 0. && slot.right() <= 1000.);
            assert!(slot.y >= 0. && slot.bottom() <= 631.);
            assert!(!centers.contains(&slot.center()), "{id} duplicate slot");
            centers.push(slot.center());
            if let Some(top) = board.card_rects(&active.game, zone).last() {
                assert_eq!(
                    board.hit(&active.game, top.center()).unwrap().zone,
                    zone,
                    "{id}"
                );
            }
        }
    }
}

#[test]
fn ace_and_king_open_slot_is_hittable_and_accepts_a_card_after_stock() -> std::io::Result<()> {
    let mut table = GenericTable::new(ACES_AND_KINGS, 221)?;
    let spec = table.game.spec();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let gap = spec.zones_of(ZoneRole::Tableau)[1];
    let home = spec.first_of(ZoneRole::Foundation).unwrap();
    while !table.game.zone(stock).is_empty() {
        table.execute(Action::Draw).unwrap();
    }
    transfer(&mut table, gap, home);
    assert!(table.game.zone(gap).is_empty());
    assert!(table.game.can_apply(single(waste, gap)));
    let before = table.game.clone();
    let board = GenericBoard::new(&table.game, BoardLayout::KLONDIKE);
    assert!(board.shows_empty(&table.game, gap));
    let hit = board
        .hit(&table.game, board.slot(gap).unwrap().center())
        .unwrap();
    assert_eq!((hit.zone, hit.index), (gap, 0));
    let next = table.game.zone(waste).last().unwrap().instance;
    table.transfer(
        Spot {
            zone: waste,
            index: table.game.zone(waste).len() - 1,
        },
        Spot {
            zone: hit.zone,
            index: hit.index,
        },
    );
    assert_eq!(table.game.zone(gap)[0].instance, next);
    assert_eq!(replay(&table)?, table.game);
    table.undo();
    assert_eq!(table.game.view(), before.view());
    Ok(())
}
