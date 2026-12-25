//! The FreeCell family on the shared rules engine: pinned openings, the rules
//! that differ between the profiles, and winning lines.
use solgame_core::engine::{
    freecell::{bakers, eight_off, freecell, seahaven, BAKERS, EIGHT_OFF},
    Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Rank, Suit};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Pile {
    Column(usize),
    Cell(usize),
    Foundation(Suit),
}

fn zone(g: &RuleGame, p: Pile) -> ZoneId {
    let s = g.spec();
    match p {
        Pile::Cell(i) => s.zones_of(ZoneRole::Cell)[i],
        Pile::Foundation(suit) => s.zones_of(ZoneRole::Foundation)[suit as usize],
        Pile::Column(i) => s.zones_of(ZoneRole::Tableau)[i],
    }
}

fn mv(g: &RuleGame, from: Pile, to: Pile, count: u8) -> Action {
    Action::Move {
        from: zone(g, from),
        count,
        to: zone(g, to),
    }
}

/// Piles as the move fixtures number them: columns, then cells, then homes.
fn numbered(g: &RuleGame, code: &str) -> Pile {
    let columns = g.spec().zones_of(ZoneRole::Tableau).len();
    let cells = g.spec().zones_of(ZoneRole::Cell).len();
    let n: usize = code.parse().unwrap();
    if n < columns {
        Pile::Column(n)
    } else if n < columns + cells {
        Pile::Cell(n - columns)
    } else {
        Pile::Foundation(Suit::ALL[n - columns - cells])
    }
}

fn cards_home(g: &RuleGame) -> usize {
    Suit::ALL
        .iter()
        .map(|&suit| g.zone(zone(g, Pile::Foundation(suit))).len())
        .sum()
}

#[test]
fn illegal_actions_change_nothing() {
    let mut g = RuleGame::new(freecell(), 9).unwrap();
    let before = g.clone();
    let cells = g.spec().zones_of(ZoneRole::Cell);
    let tab = g.spec().zones_of(ZoneRole::Tableau);
    for bad in [
        Action::Draw,
        Action::Move {
            from: tab[0],
            count: 8,
            to: cells[0],
        },
        Action::Move {
            from: cells[0],
            count: 1,
            to: tab[0],
        },
        Action::Move {
            from: tab[0],
            count: 1,
            to: tab[0],
        },
    ] {
        assert!(g.apply(bad).is_err());
        assert_eq!(g, before);
    }
}

#[test]
fn bakers_changes_destination_and_sequence_but_preserves_seed_layout_capacity_and_undo() {
    let seed = 1;
    let mut game = RuleGame::new(bakers(), seed).unwrap();
    let classic = RuleGame::new(freecell(), seed).unwrap();
    assert_eq!(game.spec().id.as_str(), BAKERS);
    let initial = game.clone();
    let fixture = include_str!("fixtures/bakers-seed-1.instances")
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|word| word.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
        });
    let tab = game.spec().zones_of(ZoneRole::Tableau);
    for (column, pinned) in tab.into_iter().zip(fixture) {
        assert_eq!(game.zone(column), classic.zone(column));
        assert!(game
            .zone(column)
            .iter()
            .map(|card| card.instance.0)
            .eq(pinned));
    }
    let column = |g: &RuleGame, from, to, count| mv(g, Pile::Column(from), Pile::Column(to), count);
    // 7♦ on 8♦ fits only Baker's; 8♥ on 9♣ fits only classic.
    for (from, to, count, legal) in [(3, 7, 1, true), (0, 2, 1, false), (1, 4, 2, true)] {
        assert_eq!(game.can_apply(column(&game, from, to, count)), legal);
        assert_eq!(classic.can_apply(column(&classic, from, to, count)), !legal);
    }
    // A two-card same-suit sequence fits within the existing spare-space formula.
    let line = [
        column(&game, 1, 4, 2),
        mv(&game, Pile::Column(0), Pile::Cell(0), 1),
        column(&game, 3, 7, 1),
    ];
    for action in line {
        game.apply(action).unwrap();
    }
    while game.undo() {}
    assert_eq!(game, initial);
}

fn wins_and_rewinds(mut game: RuleGame, moves: &str) {
    let start = game.clone();
    for step in moves.split_whitespace() {
        let mut parts = step.split(':');
        let from = numbered(&game, parts.next().unwrap());
        let to = numbered(&game, parts.next().unwrap());
        let count = parts.next().unwrap().parse().unwrap();
        game.apply(mv(&game, from, to, count)).unwrap();
    }
    assert_eq!(game.outcome(), Outcome::Won);
    assert_eq!(cards_home(&game), 52);
    while game.undo() {}
    assert_eq!(game, start);
}

#[test]
fn a_pinned_freecell_seed_wins_and_rewinds() {
    wins_and_rewinds(
        RuleGame::new(freecell(), 5).unwrap(),
        include_str!("fixtures/freecell-seed-5.moves"),
    );
}

#[test]
fn a_pinned_bakers_seed_wins_and_rewinds() {
    wins_and_rewinds(
        RuleGame::new(bakers(), 4).unwrap(),
        include_str!("fixtures/bakers-seed-4.moves"),
    );
}

#[test]
fn eight_off_pins_filled_cells_and_single_card_king_vacancies_through_replay_and_undo() {
    use std::collections::HashSet;
    let seed = 810;
    let mut generic = RuleGame::new(eight_off(), seed).unwrap();
    assert_eq!(generic.spec().id.as_str(), EIGHT_OFF);
    let initial = generic.clone();
    let mut fixture = include_str!("fixtures/eight-off-seed-810.instances")
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|word| word.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
        });
    let tab = generic.spec().zones_of(ZoneRole::Tableau);
    for id in tab {
        let pile = generic.zone(id);
        assert!(pile.iter().all(|card| card.face_up));
        assert_eq!(pile.len(), 6);
        assert!(pile
            .iter()
            .map(|card| card.instance.0)
            .eq(fixture.next().unwrap()));
    }
    let cells = generic.spec().zones_of(ZoneRole::Cell);
    assert_eq!(cells.len(), 8);
    assert!(cells[..4].iter().all(|&id| generic.zone(id).len() == 1));
    assert!(cells[4..].iter().all(|&id| generic.zone(id).is_empty()));
    assert!(cells
        .iter()
        .flat_map(|&id| generic.zone(id))
        .map(|card| card.instance.0)
        .eq(fixture.next().unwrap()));
    assert!(fixture.next().is_none());

    // Q♥–J♥ would fit onto K♥ if supermoves were allowed, despite four spare cells.
    let pair = mv(&generic, Pile::Column(4), Pile::Column(2), 2);
    assert!(!generic.can_apply(pair));
    assert!(!generic.can_lift(zone(&generic, Pile::Column(4)), 2));
    let moves = [
        (Pile::Column(7), Pile::Column(3)),                // 4♣ onto 5♣
        (Pile::Column(7), Pile::Foundation(Suit::Hearts)), // expose and take A♥
        (Pile::Column(7), Pile::Cell(4)),
        (Pile::Column(7), Pile::Cell(5)),
        (Pile::Column(7), Pile::Cell(6)),
        (Pile::Column(7), Pile::Cell(7)),
        (Pile::Column(2), Pile::Column(7)), // a King fills the new vacancy
    ];
    let vacated = zone(&generic, Pile::Column(7));
    for (from, to) in moves {
        if generic.zone(vacated).is_empty() {
            for source in [Pile::Column(0), Pile::Cell(4)] {
                assert!(!generic.can_apply(mv(&generic, source, Pile::Column(7), 1)));
            }
        }
        generic.apply(mv(&generic, from, to, 1)).unwrap();
        let view = generic.view();
        let unique: HashSet<_> = view
            .zones
            .iter()
            .flat_map(|zone| zone.cards)
            .map(|card| card.instance)
            .collect();
        assert_eq!(unique.len(), 52);
    }
    assert_eq!(generic.zone(vacated).last().unwrap().card.rank, Rank::King);
    while generic.undo() {}
    assert_eq!(generic, initial);
}

#[test]
fn seahaven_canonical_deal_winning_replay_and_full_undo() {
    let mut game = RuleGame::new(seahaven(), 3).unwrap();
    let initial = game.clone();
    let board_opening: Vec<Vec<usize>> = game
        .spec()
        .zones_of(ZoneRole::Tableau)
        .into_iter()
        .chain(game.spec().zones_of(ZoneRole::Cell).into_iter().take(2))
        .map(|z| game.zone(z).iter().map(|card| card.instance.0).collect())
        .collect();
    let expected_opening: Vec<Vec<usize>> = include_str!("fixtures/seahaven-seed-3.instances")
        .lines()
        .flat_map(|line| {
            let cards: Vec<_> = line
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect();
            if cards.len() == 2 {
                cards.into_iter().map(|card| vec![card]).collect()
            } else {
                vec![cards]
            }
        })
        .collect();
    assert_eq!(board_opening, expected_opening);
    let cells = game.spec().zones_of(ZoneRole::Cell);
    assert_eq!(
        cells
            .iter()
            .map(|&id| !game.zone(id).is_empty())
            .collect::<Vec<_>>(),
        [true, true, false, false]
    );
    let mut king_vacancy = false;
    let mut rejects_other_rank = false;
    let mut rejects_wrong_suit = false;
    let columns = game.spec().zones_of(ZoneRole::Tableau);
    for step in include_str!("fixtures/seahaven-seed-3.moves").split_whitespace() {
        // What a single card may do from one column to another.
        for &from in &columns {
            for &to in columns.iter().filter(|&&to| to != from) {
                let Some(head) = game.zone(from).last().map(|c| c.card) else {
                    continue;
                };
                let legal = game.can_apply(Action::Move { from, count: 1, to });
                match game.zone(to).last().map(|c| c.card) {
                    None if head.rank == Rank::King => king_vacancy |= legal,
                    None => rejects_other_rank |= !legal,
                    Some(onto)
                        if onto.suit != head.suit && onto.rank.value() == head.rank.value() + 1 =>
                    {
                        rejects_wrong_suit |= !legal
                    }
                    Some(_) => (),
                }
            }
        }
        let (from, to) = step.split_once(':').unwrap();
        let action = mv(&game, numbered(&game, from), numbered(&game, to), 1);
        game.apply(action).unwrap();
    }
    assert_eq!(game.outcome(), Outcome::Won);
    assert_eq!(cards_home(&game), 52);
    assert!(king_vacancy && rejects_other_rank && rejects_wrong_suit);
    while game.undo() {}
    assert_eq!(game, initial);
}
