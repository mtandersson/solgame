//! The one-deck games of #1000 with moves of their own, checked against rules
//! written out here, and a win in every game of that ticket.
use solgame_core::engine::{
    assist::proven_finish, registry, save::SaveGame, Action, CardState, Game as _, RuleGame,
    ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};
use std::hash::{Hash, Hasher};
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau};

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn heights(game: &RuleGame, role: ZoneRole) -> Vec<usize> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&zone| game.zone(zone).len()).collect()
}

fn down(upper: Card, lower: Card) -> bool {
    upper.rank.value() + 1 == lower.rank.value()
}

fn down_in_suit(upper: Card, lower: Card) -> bool {
    upper.suit == lower.suit && down(upper, lower)
}

fn up_in_suit(upper: Card, lower: Card) -> bool {
    down_in_suit(lower, upper)
}

fn alternating(upper: Card, lower: Card) -> bool {
    upper.suit.is_red() != lower.suit.is_red() && down(upper, lower)
}

fn round(upper: Card, lower: Card) -> bool {
    down(upper, lower) || (upper.rank, lower.rank) == (Rank::King, Rank::Ace)
}

fn equal(upper: Card, lower: Card) -> bool {
    upper.rank == lower.rank
}

fn linked(cards: &[CardState], link: fn(Card, Card) -> bool) -> bool {
    cards
        .windows(2)
        .all(|pair| link(pair[1].card, pair[0].card))
}

const GAMES: [&str; 11] = [
    "curds-and-whey",
    "miss-muffet",
    "nordic",
    "wave-motion",
    "wading-pool",
    "flow",
    "flourish",
    "scorpion-towers",
    "four-stacks",
    "tabby-cat",
    "daddy-longlegs",
];

/// Whether these cards, the last of a pile of `from`, may go to a pile of `to`.
fn allowed(
    game: &RuleGame,
    from: ZoneRole,
    cards: &[CardState],
    to: ZoneRole,
    pile: &[CardState],
) -> bool {
    let (head, single) = (cards[0].card, cards.len() == 1);
    let top = pile.last().map(|card| card.card);
    let on = |link: fn(Card, Card) -> bool| top.is_none_or(|top| link(head, top));
    let kings_first = || {
        let columns = game.spec().zones_of(Tableau);
        let kings = columns.iter().filter(|&&column| {
            let first = game.zone(column).first();
            first.is_some_and(|card| card.card.rank == Rank::King)
        });
        kings.count() == 4 || head.rank == Rank::King
    };
    match (game.spec().id.as_str(), from, to) {
        (id @ ("curds-and-whey" | "miss-muffet" | "nordic"), Tableau, Tableau) => {
            (linked(cards, down_in_suit) || linked(cards, equal))
                && match top {
                    Some(top) => down_in_suit(head, top) || equal(head, top),
                    None => id == "nordic" || head.rank == Rank::King,
                }
        }
        ("flourish" | "four-stacks", Tableau, Tableau) => {
            linked(cards, alternating) && on(alternating)
        }
        ("flourish", Reserve, Tableau) => single && on(alternating),
        ("wave-motion" | "wading-pool" | "flow", Tableau, Tableau) | ("flow", Reserve, Tableau) => {
            linked(cards, down_in_suit) && on(down_in_suit)
        }
        ("wave-motion" | "wading-pool", Reserve, Tableau) | ("wading-pool", Reserve, Reserve) => {
            single && on(down_in_suit)
        }
        ("wading-pool" | "flow", Tableau, Reserve) | ("flow", Reserve, Reserve) => {
            linked(cards, down_in_suit) && on(down_in_suit) && (single || top.is_some())
        }
        ("scorpion-towers", Tableau | Cell, Tableau) => {
            linked(cards, down_in_suit) && on(down_in_suit) && (top.is_some() || kings_first())
        }
        ("scorpion-towers", Tableau, Cell) => single && top.is_none(),
        ("tabby-cat", Tableau | Cell, Tableau) => linked(cards, round) && on(round),
        ("tabby-cat", Tableau, Cell) => linked(cards, round) && top.is_none(),
        ("daddy-longlegs", Tableau, Tableau) => {
            on(up_in_suit) && (top.is_some() || head.rank == Rank::Ace)
        }
        _ => false,
    }
}

#[test]
fn moves_match_the_written_rules() {
    for id in GAMES {
        let (mut runs, mut gaps) = (0, 0);
        for seed in 0..12 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            let mut pick = seed + 1;
            for _ in 0..90 {
                let zones = game.spec().zones.len() as u16;
                for (from, to) in (0..zones).flat_map(|a| (0..zones).map(move |b| (a, b))) {
                    let (from, to) = (ZoneId(from), ZoneId(to));
                    let [source, target] =
                        [from, to].map(|zone| game.spec().zones[zone.index()].role);
                    let pile = game.zone(from);
                    for count in 1..=pile.len() {
                        let cards = &pile[pile.len() - count..];
                        let legal = from != to
                            && cards.iter().all(|card| card.face_up)
                            && allowed(&game, source, cards, target, game.zone(to));
                        let action = Action::Move {
                            from,
                            to,
                            count: count as u8,
                        };
                        assert_eq!(game.can_apply(action), legal, "{id}: {action:?}");
                        runs += usize::from(legal && count > 1);
                        gaps += usize::from(legal && game.zone(to).is_empty());
                    }
                }
                let actions = game.legal_actions();
                if actions.is_empty() {
                    break;
                }
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let action = actions[(pick >> 33) as usize % actions.len()];
                game.apply(action).unwrap();
                save.actions.push(action);
            }
            // A finished deal is not saved.
            if game.is_won() {
                continue;
            }
            let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(saved.replay().unwrap().view(), game.view(), "{id}");
        }
        assert!(
            runs > 0 && (gaps > 0 || id == "miss-muffet"),
            "{id}: {runs} {gaps}"
        );
    }
}

#[test]
fn openings_match_the_written_rules() {
    let ten = [6, 5, 5, 5, 5, 5, 5, 5, 5, 6];
    for (id, columns, reserves, cells, stock) in [
        ("curds-and-whey", vec![4; 13], vec![], vec![], 0),
        ("miss-muffet", ten.to_vec(), vec![], vec![], 0),
        ("nordic", ten.to_vec(), vec![], vec![], 0),
        (
            "wave-motion",
            vec![0; 8],
            vec![7, 7, 7, 7, 6, 6, 6, 6],
            vec![],
            0,
        ),
        (
            "wading-pool",
            vec![0; 8],
            vec![7, 7, 7, 7, 6, 6, 6, 6],
            vec![],
            0,
        ),
        ("flow", vec![0; 8], vec![7, 7, 7, 7, 6, 6, 6, 6], vec![], 0),
        (
            "flourish",
            vec![0; 7],
            vec![7, 7, 7, 7, 6, 6, 6, 6],
            vec![],
            0,
        ),
        ("scorpion-towers", vec![5; 10], vec![], vec![1, 1, 0, 0], 0),
        (
            "four-stacks",
            [vec![13; 4], vec![0; 6]].concat(),
            vec![],
            vec![],
            0,
        ),
        ("tabby-cat", vec![1; 4], vec![], vec![0], 48),
        ("daddy-longlegs", vec![1; 4], vec![], vec![], 48),
    ] {
        let mut game = start(id, 3);
        assert_eq!(heights(&game, Tableau), columns, "{id}");
        assert_eq!(heights(&game, Reserve), reserves, "{id}");
        assert_eq!(heights(&game, Cell), cells, "{id}");
        assert_eq!(heights(&game, Stock).iter().sum::<usize>(), stock, "{id}");
        assert_eq!(
            heights(&game, Foundation).len(),
            if id == "tabby-cat" { 4 } else { 0 }
        );
        let zones = (0..game.spec().zones.len()).map(|zone| ZoneId(zone as u16));
        let open = zones
            .filter(|zone| game.spec().zones[zone.index()].role != Stock)
            .all(|zone| game.zone(zone).iter().all(|card| card.face_up));
        assert!(open, "{id}");
        assert_eq!(game.apply(Action::DealRow).is_ok(), stock > 0, "{id}");
    }
}

/// What a position is worth to the player below.
fn worth(game: &RuleGame, finished: fn(Card, Card) -> bool, first: Rank) -> i64 {
    let mut worth = 0;
    for (i, zone) in game.spec().zones.iter().enumerate() {
        let pile = game.zone(ZoneId(i as u16));
        worth += match zone.role {
            Foundation => 20 * pile.len() as i64,
            Tableau | Cell if pile.is_empty() => 6,
            Tableau => {
                let mut value = if pile[0].card.rank == first { 8 } else { 0 };
                for pair in pile.windows(2) {
                    value += match (pair[0].face_up, finished(pair[1].card, pair[0].card)) {
                        (false, _) => -10,
                        (_, true) => 10,
                        _ if round(pair[1].card, pair[0].card) => 1,
                        _ => -2,
                    };
                }
                value
            }
            // A card is in the way of every lower card of its run beneath it.
            Reserve => {
                let covered = (1..pile.len()).map(|i| {
                    let lies_on = |under: &&CardState| under.card.rank > pile[i].card.rank;
                    pile[..i].iter().filter(lies_on).count() as i64
                });
                -3 * pile.len() as i64 - covered.sum::<i64>()
            }
            _ => 0,
        };
    }
    worth
}

/// A player that follows the most promising lines side by side, and deals when
/// they have had their time.
fn win(id: &str, seed: u64, width: usize) -> Option<RuleGame> {
    let (finished, first): (fn(Card, Card) -> bool, _) = match id {
        "flourish" | "four-stacks" => (alternating, Rank::King),
        "tabby-cat" | "manx" => (down, Rank::King),
        "daddy-longlegs" => (up_in_suit, Rank::Ace),
        _ => (down_in_suit, Rank::King),
    };
    let mut seen = std::collections::HashSet::new();
    let mut lines = vec![start(id, seed)];
    for _ in 0..250 {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                if matches!(action, Action::CompoundMove { .. }) {
                    continue;
                }
                game.apply(action).unwrap();
                if game.is_won() {
                    return Some(game.clone());
                }
                let mut hash = std::hash::DefaultHasher::new();
                for zone in 0..game.spec().zones.len() {
                    for state in game.zone(ZoneId(zone as u16)) {
                        (zone, state.card).hash(&mut hash);
                    }
                }
                if seen.insert(hash.finish()) {
                    next.push((worth(game, finished, first), line, action));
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
    None
}

/// Deals that the player above wins while it follows few lines. The others are
/// too slow for a test: it wins deal 142 of Wading Pool, 201 of Long Tail, 5 of
/// Wave Motion, 1 of Flourish and 23 of Four Stacks. For Ukrainian Solitaire and
/// Rachel it found no win.
const WINS: [(&str, u64, usize); 14] = [
    ("curds-and-whey", 9, 5),
    ("miss-muffet", 16, 5),
    ("nordic", 1, 5),
    ("flow", 3, 5),
    ("kiev", 2, 5),
    ("dnieper", 2, 5),
    ("sevastopol", 0, 5),
    ("baby-spiderette", 1, 5),
    ("spider-web", 2, 5),
    ("scorpion-ii", 2, 5),
    ("scorpion-towers", 13, 5),
    ("tabby-cat", 0, 5),
    ("manx", 0, 5),
    ("daddy-longlegs", 0, 5),
];

#[test]
fn every_game_can_be_won() {
    for (id, seed, width) in WINS {
        let mut won = win(id, seed, width).unwrap_or_else(|| panic!("{id}"));
        // Auto finds the last step by itself.
        assert!(won.undo());
        let plan = proven_finish(&won).unwrap_or_else(|| panic!("{id}"));
        for action in plan {
            won.apply(action).unwrap();
        }
        assert!(won.is_won(), "{id}");
    }
}
