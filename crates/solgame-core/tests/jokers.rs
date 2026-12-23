//! The games with jokers (#884), checked against rules written out here: every
//! joker in a column is tried as every ordinary card.

use solgame_core::engine::{
    registry, save::SaveGame, Action, CardState, Game as _, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank, Suit};
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use ZoneRole::{Cell, Discard, Foundation, Stock, Tableau, Waste};

const GAMES: [(&str, &str); 3] = [
    ("joker-klondike", "klondike-draw1"),
    ("joker-freecell", "freecell"),
    ("joker-scorpion", "scorpion"),
];

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn role(game: &RuleGame, zone: ZoneId) -> ZoneRole {
    game.spec().zones[zone.index()].role
}

fn ordinary() -> Vec<Card> {
    let suits = Suit::ALL.into_iter();
    suits
        .flat_map(|suit| Rank::ALL.map(|rank| Card { suit, rank }))
        .collect()
}

fn builds(id: &str, upper: Card, lower: Card) -> bool {
    upper.rank.value() + 1 == lower.rank.value()
        && if id == "joker-scorpion" {
            upper.suit == lower.suit
        } else {
            upper.suit.is_red() != lower.suit.is_red()
        }
}

fn choices(card: Card) -> Vec<Card> {
    if card.is_joker() {
        ordinary()
    } else {
        vec![card]
    }
}

/// Whether `rest` can go on from `below` when every joker becomes some card.
fn goes_on(id: &str, below: Card, rest: &[Card]) -> bool {
    rest.split_first().is_none_or(|(&next, rest)| {
        choices(next)
            .into_iter()
            .any(|next| builds(id, next, below) && goes_on(id, next, rest))
    })
}

/// What the top of this column can stand for.
fn tops(id: &str, column: &[CardState]) -> Vec<Card> {
    let Some((top, below)) = column.split_last() else {
        return ordinary();
    };
    if !top.face_up {
        return Vec::new();
    }
    if !top.card.is_joker() {
        return vec![top.card];
    }
    let below = if below.is_empty() {
        Vec::new()
    } else {
        tops(id, below)
    };
    let fits: Vec<_> = ordinary()
        .into_iter()
        .filter(|&card| below.iter().any(|&lower| builds(id, card, lower)))
        .collect();
    if fits.is_empty() {
        ordinary()
    } else {
        fits
    }
}

/// Whether the last `count` cards of `from` may go to `to`, by the written rules.
fn allowed(id: &str, game: &RuleGame, from: ZoneId, count: usize, to: ZoneId) -> bool {
    let source = game.zone(from);
    let run = &source[source.len() - count..];
    let cards: Vec<_> = run.iter().map(|state| state.card).collect();
    let target = game.zone(to);
    let scorpion = id == "joker-scorpion";
    let empty = |role| {
        let zones = game.spec().zones_of(role).into_iter();
        zones
            .filter(|&zone| zone != to && game.zone(zone).is_empty())
            .count()
    };
    if from == to || run.iter().any(|state| !state.face_up) {
        return false;
    }
    match (role(game, from), role(game, to)) {
        (Tableau | Waste | Cell, Discard) => count == 1 && cards[0].is_joker(),
        (Tableau, Cell) => count == 1 && target.is_empty(),
        (Tableau | Waste | Cell | Foundation, Foundation) if !scorpion => {
            let suit = game.spec().zones[to.index()].fixed_suit;
            role(game, from) != Foundation
                && count == 1
                && !cards[0].is_joker()
                && suit.is_none_or(|suit| suit == cards[0].suit)
                && target
                    .last()
                    .is_none_or(|top| top.card.suit == cards[0].suit)
                && target.len() + 1 == usize::from(cards[0].rank.value())
        }
        (source @ (Tableau | Waste | Cell | Foundation), Tableau) => {
            if source != Tableau && count > 1 || (source == Foundation && id != "joker-klondike") {
                return false;
            }
            if id == "joker-freecell" && count > (empty(Cell) + 1) << empty(Tableau) {
                return false;
            }
            // Scorpion moves any open card with whatever lies on it.
            let rest = if scorpion { &cards[..1] } else { &cards[..] };
            let first = choices(cards[0]);
            if target.is_empty() {
                let starts =
                    id == "joker-freecell" || cards[0].is_joker() || cards[0].rank == Rank::King;
                return starts && first.iter().any(|&card| goes_on(id, card, &rest[1..]));
            }
            tops(id, target)
                .into_iter()
                .any(|top| goes_on(id, top, rest))
        }
        _ => false,
    }
}

#[test]
fn two_jokers_are_dealt_with_the_whole_deck() {
    for (id, plain) in GAMES {
        let sizes = |game: &RuleGame| -> Vec<usize> {
            let columns = game.spec().zones_of(Tableau).into_iter();
            columns.map(|zone| game.zone(zone).len()).collect()
        };
        let mut hidden = 0;
        for seed in 0..60 {
            let game = start(id, seed);
            let cards: Vec<_> = game.view().zones.iter().flat_map(|z| z.cards).collect();
            assert_eq!(cards.len(), 54);
            let different: HashSet<_> = cards.iter().map(|state| state.card).collect();
            assert_eq!(different.len(), 54, "{id}");
            hidden += cards
                .iter()
                .filter(|state| state.card.is_joker() && !state.face_up)
                .count();
        }
        assert_eq!(hidden > 0, id != "joker-freecell");
        let expected = if id == "joker-freecell" {
            vec![7, 7, 7, 7, 7, 7, 6, 6]
        } else {
            sizes(&start(plain, 1))
        };
        assert_eq!(sizes(&start(id, 1)), expected);
    }
}

#[test]
fn moves_match_the_written_rules() {
    for (id, _) in GAMES {
        let (mut on_joker, mut joker_run, mut aside) = (0, 0, 0);
        for seed in 0..25 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            for step in 0..70_usize {
                if game.is_won() {
                    break;
                }
                let zones = (0..game.spec().zones.len()).map(|i| ZoneId(i as u16));
                for from in zones.clone() {
                    for count in 1..=game.zone(from).len() {
                        for to in zones.clone() {
                            let action = Action::Move {
                                from,
                                count: count as u8,
                                to,
                            };
                            let legal = game.can_apply(action);
                            assert_eq!(
                                legal,
                                allowed(id, &game, from, count, to),
                                "{id} {seed} {action:?}: {:?} on {:?}",
                                &game.zone(from)[game.zone(from).len() - count..],
                                game.zone(to).last()
                            );
                            if legal {
                                let joker = |state: Option<&CardState>| {
                                    state.is_some_and(|state| state.card.is_joker())
                                };
                                let run = &game.zone(from)[game.zone(from).len() - count..];
                                aside += usize::from(role(&game, to) == Discard);
                                on_joker += usize::from(
                                    role(&game, to) == Tableau && joker(game.zone(to).last()),
                                );
                                joker_run += usize::from(
                                    count > 1 && run.iter().any(|state| joker(Some(state))),
                                );
                            }
                        }
                    }
                }
                // Keep the jokers in play as long as something else can be done.
                let mut legal = game.legal_actions();
                legal.sort_by_key(|action| {
                    matches!(action, Action::Move { to, .. } if role(&game, *to) == Discard)
                });
                let useful = legal
                    .iter()
                    .filter(|action| {
                        !matches!(action, Action::Move { to, .. } if role(&game, *to) == Discard)
                    })
                    .count();
                let Some(&action) = legal.get((step * 7 + seed as usize) % useful.max(1)) else {
                    break;
                };
                let before = game.clone();
                game.apply(action).unwrap();
                assert!(game.undo());
                assert_eq!(game.view(), before.view(), "{id}");
                game.apply(action).unwrap();
                save.actions.push(action);
            }
            let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(saved.replay().unwrap().view(), game.view(), "{id}");
        }
        assert!(on_joker > 0 && joker_run > 0 && aside > 0, "{id}");
    }
}

/// What a position is worth to the player below.
fn worth(id: &str, game: &RuleGame) -> i64 {
    let mut worth = 0;
    for zone in game.view().zones {
        let cards = zone.cards;
        worth += match zone.role {
            Foundation => 20 * cards.len() as i64,
            Discard => -15 * cards.len() as i64,
            Cell => -2 * cards.len() as i64,
            Stock => -(cards.len() as i64),
            Tableau => cards
                .windows(2)
                .map(|pair| match pair[0].face_up {
                    false => -10,
                    true if goes_on(id, pair[0].card, &[pair[1].card]) => 4,
                    true => -4,
                })
                .sum(),
            _ => 0,
        };
    }
    worth
}

/// A player that follows the most promising lines side by side.
fn wins(id: &str, seed: u64, width: usize) -> bool {
    let mut seen = HashSet::new();
    let mut lines = vec![start(id, seed)];
    for _ in 0..300 {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                game.apply(action).unwrap();
                if game.is_won() {
                    return true;
                }
                let mut hash = std::hash::DefaultHasher::new();
                for zone in 0..game.spec().zones.len() {
                    for state in game.zone(ZoneId(zone as u16)) {
                        (zone, state.card).hash(&mut hash);
                    }
                }
                if seen.insert(hash.finish()) {
                    next.push((worth(id, game), line, action));
                }
                game.undo();
            }
        }
        next.sort_by_key(|&(worth, ..)| std::cmp::Reverse(worth));
        next.truncate(width);
        lines = next
            .into_iter()
            .map(|(_, line, action)| {
                let mut game = lines[line].clone();
                game.apply(action).unwrap();
                game
            })
            .collect();
    }
    false
}

#[test]
fn every_game_can_be_won() {
    for (id, _) in GAMES {
        let won = (0..8).find(|&seed| wins(id, seed, 10));
        eprintln!("{id} {won:?}");
        assert!(won.is_some(), "{id}");
    }
}

#[test]
fn help_describes_the_deal_and_the_moves_with_jokers() {
    let text = |id: &str| registry::lookup_str(id).unwrap().metadata().rules;
    let scorpion = text("joker-scorpion");
    assert!(scorpion.layout.contains("five cards form the stock"));
    assert!(
        scorpion.stock.contains("last five cards"),
        "{}",
        scorpion.stock
    );
    let starts = |id| {
        let moves = text(id).moves;
        moves.iter().any(|line| line.contains("start an empty"))
    };
    assert!(starts("joker-klondike"));
    assert!(!starts("joker-klondike--en"));
}
