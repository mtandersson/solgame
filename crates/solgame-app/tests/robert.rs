mod shared;

use shared::top;
use solgame_app::{generic_board::GenericBoard, generic_table::GenericTable, history::History};
use solgame_core::{
    engine::{
        assist, robert::ROBERT, save::SaveGame, Action, Game as _, IllegalMove, ZoneId, ZoneRole,
    },
    Rank, Suit,
};

fn one(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, to, count: 1 }
}

#[test]
fn robert_plays_only_the_top_waste_card_to_the_wrapping_target() -> std::io::Result<()> {
    let mut table = GenericTable::new(ROBERT, 477)?;
    let spec = table.game.spec();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let target = spec.first_of(ZoneRole::Foundation).unwrap();
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), ROBERT);
    assert!(spec.zones_of(ZoneRole::Tableau).is_empty());
    assert_eq!(table.game.zone(stock).len(), 51);
    assert!(table.game.zone(stock).iter().all(|card| !card.face_up));
    assert!(table.game.zone(waste).is_empty());
    assert!(!board.places_own_zones());
    let ace = table.game.zone(target)[0];
    assert!(ace.face_up);
    assert_eq!((ace.card.suit, ace.card.rank), (Suit::Diamonds, Rank::Ace));
    assert!(table.lift(top(&table, &board, target)).is_none());
    assert!(table.game.check(one(target, waste)).is_err());

    table.activate(top(&table, &board, stock));
    let king = table.game.zone(waste)[0];
    assert_eq!((king.card.suit, king.card.rank), (Suit::Spades, Rank::King));
    assert!(table.game.check(one(waste, target)).is_ok());
    table.transfer(top(&table, &board, waste), top(&table, &board, target));
    assert_eq!(table.game.zone(target), &[ace, king]);
    table.activate(top(&table, &board, stock));
    let two = table.game.zone(waste)[0];
    assert_eq!((two.card.suit, two.card.rank), (Suit::Hearts, Rank::Two));
    assert_eq!(
        table.game.check(one(waste, target)),
        Err(IllegalMove::DoesNotFit)
    );
    let before = table.game.clone();
    table.transfer(top(&table, &board, waste), top(&table, &board, target));
    assert_eq!(table.game, before);
    table.activate(top(&table, &board, stock));
    let top_waste = top(&table, &board, waste);
    assert_eq!(top_waste.index, 1);
    assert_eq!(table.at(table.ordinal(top_waste)), top_waste);
    assert!(table
        .game
        .check(Action::Move {
            from: waste,
            to: target,
            count: 2
        })
        .is_err());

    // Reverse wrap (Ace over King) must not be forced by suited autoplay.
    let mut reverse = GenericTable::new(ROBERT, 459)?;
    reverse.activate(top(&reverse, &board, stock));
    assert_eq!(reverse.game.zone(target)[0].card.rank, Rank::King);
    assert_eq!(reverse.game.zone(waste)[0].card.rank, Rank::Ace);
    assert!(reverse.game.check(one(waste, target)).is_ok());
    assert!(assist::safe_foundation_action(&reverse.game).is_none());
    reverse.toggle_autoplay();
    reverse.tick_autoplay();
    assert_eq!(reverse.game.zone(waste).len(), 1);
    reverse.transfer(top(&reverse, &board, waste), top(&reverse, &board, target));
    assert_eq!(
        reverse.game.zone(target).last().unwrap().card.rank,
        Rank::Ace
    );
    Ok(())
}

#[test]
fn robert_preserves_waste_order_through_two_redeals_and_checkpoint() -> std::io::Result<()> {
    let mut table = GenericTable::new(ROBERT, 477)?;
    let spec = table.game.spec();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let target = spec.first_of(ZoneRole::Foundation).unwrap();
    let board = GenericBoard::for_game(&table.game);
    table.activate(top(&table, &board, stock));
    table.transfer(top(&table, &board, waste), top(&table, &board, target));
    let order: Vec<_> = table
        .game
        .zone(stock)
        .iter()
        .rev()
        .map(|card| card.instance)
        .collect();
    let history = History::new(std::env::temp_dir().join("solgame-robert-history"));
    for pass in 0..=2 {
        assert_eq!(table.game.redeals_used(), pass);
        for expected in &order {
            table.activate(top(&table, &board, stock));
            assert_eq!(table.game.zone(waste).last().unwrap().instance, *expected);
        }
        assert!(table.game.zone(stock).is_empty());
        assert_eq!(table.game.zone(waste).len(), 50);
        if pass < 2 {
            let before = table.game.clone();
            table.activate(top(&table, &board, stock));
            assert_eq!(table.game.zone(stock).len(), 50);
            assert!(table.game.zone(waste).is_empty());
            if pass == 1 {
                let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
                let mut resumed = GenericTable::from_save(saved, &history)?;
                assert_eq!(resumed.game, table.game);
                resumed.undo();
                assert_eq!(resumed.game, before);
                resumed.redo();
                assert_eq!(resumed.game, table.game);
                table = resumed;
            }
        }
    }
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoRedeals));
    let exhausted = table.game.clone();
    table.activate(top(&table, &board, stock));
    assert_eq!(table.game, exhausted);
    Ok(())
}
