//! Memory games (#885), checked against rules written out here.

use solgame_core::engine::{
    assist, demo, registry, save::SaveGame, Action, Event, Game as _, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{scoring::Natural, Card};

type Pairs = fn(Card, Card) -> bool;

const GAMES: [(&str, usize, Pairs); 5] = [
    ("concentration", 52, |a, b| {
        a.rank == b.rank && a.suit.is_red() == b.suit.is_red()
    }),
    ("concentration-any-colour", 52, |a, b| a.rank == b.rank),
    ("zebra", 52, |a, b| {
        a.rank == b.rank && a.suit.is_red() != b.suit.is_red()
    }),
    ("double-concentration", 104, |a, b| a == b),
    ("little-concentration", 26, |a, b| a.rank == b.rank),
];

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn cards(game: &RuleGame) -> Vec<Option<(Card, bool)>> {
    let grid = game.spec().zones_of(ZoneRole::Tableau).into_iter();
    grid.map(|zone| {
        game.zone(zone)
            .first()
            .map(|state| (state.card, state.face_up))
    })
    .collect()
}

#[test]
fn turning_cards_follows_the_written_rules() {
    for (id, count, pairs) in GAMES {
        for seed in 0..8 {
            let mut game = start(id, seed);
            let mut table = cards(&game);
            assert_eq!(table.len(), count, "{id}");
            assert!(table.iter().all(|card| card.is_some_and(|(_, up)| !up)));
            let mut found = 0;
            let mut open: Vec<usize> = Vec::new();
            // Any order that reaches every card will do.
            let mut pick = seed as usize;
            for _ in 0..400 {
                pick = (pick * 31 + 17) % count;
                let zone = ZoneId(pick as u16);
                let legal = table[pick].is_some_and(|(_, up)| !up);
                assert_eq!(game.can_apply(Action::TurnUp(zone)), legal, "{id} {seed}");
                if !legal {
                    pick += 1;
                    continue;
                }
                if open.len() == 2 {
                    for at in open.drain(..) {
                        table[at].as_mut().unwrap().1 = false;
                    }
                }
                table[pick].as_mut().unwrap().1 = true;
                open.push(pick);
                let events = game.apply(Action::TurnUp(zone)).unwrap();
                if let [a, b] = open[..] {
                    if pairs(table[a].unwrap().0, table[b].unwrap().0) {
                        (table[a], table[b]) = (None, None);
                        open.clear();
                        found += 2;
                        let gone = |event: &&Event| matches!(event, Event::CardsMoved { .. });
                        assert_eq!(events.iter().filter(gone).count(), 2);
                    }
                }
                assert_eq!(cards(&game), table, "{id} {seed}");
                assert_eq!(game.cards_home(), found);
                if game.is_won() {
                    break;
                }
            }
        }
    }
}

#[test]
fn a_perfect_memory_finds_every_pair() {
    for (id, count, _) in GAMES {
        for seed in 0..10 {
            let game = start(id, seed);
            let search = demo::Search::new(&game);
            assert!(search.is_done() && search.is_won(), "{id} {seed}");
            let mut again = game.clone();
            let mut seen = vec![0; count];
            for action in search.moves() {
                assert!(!demo::caption(&again, action).is_empty());
                let Action::TurnUp(zone) = action else {
                    panic!("{action:?}")
                };
                seen[zone.index()] += 1;
                again.apply(action).unwrap();
            }
            assert!(again.is_won());
            // Once to learn it, once to use it and rarely once more.
            assert!(seen.iter().all(|&times| (1..=3).contains(&times)), "{id}");
            let turns = again.move_count() / 2;
            assert!(turns >= count / 2 && turns < count, "{id} {seed}: {turns}");
            let points = Natural::of(again.spec()).points(&again);
            assert_eq!(points, (5 * count - (turns - count / 2)) as i64);
            assert!(Natural::Memory.allows(points, again.spec().decks));
        }
    }
}

#[test]
fn nothing_gives_a_hidden_card_away() {
    for (id, ..) in GAMES {
        let mut game = start(id, 3);
        assert!(assist::hints(&game).is_empty());
        for zone in [0, 1, 2] {
            game.apply(Action::TurnUp(ZoneId(zone))).unwrap();
        }
        let before = cards(&game);
        assert!(!game.undo(), "{id}");
        assert_eq!(cards(&game), before);
        assert!(assist::hints(&game).is_empty());
        for (a, b) in [(0, 1), (2, 5), (4, 5)] {
            assert!(!game.can_apply(Action::Pair(ZoneId(a), ZoneId(b))));
        }
        for zone in 0..before.len() as u16 {
            assert!(!game.takes_cards(ZoneId(zone)), "{id}");
            assert!(game.fitting(ZoneId(zone)).is_empty(), "{id}");
        }
    }
}

#[test]
fn a_saved_game_opens_with_the_same_cards_up() {
    let mut game = start("concentration", 5);
    let mut save = SaveGame::new(game.deal_id());
    for zone in [3, 9, 20, 21, 40] {
        let action = Action::TurnUp(ZoneId(zone));
        game.apply(action).unwrap();
        save.actions.push(action);
    }
    let read = SaveGame::decode(&save.encode().unwrap()).unwrap();
    assert_eq!(read.actions, save.actions);
    assert_eq!(read.replay().unwrap().view(), game.view());
}
