//! Signora and the other relatives of Terrace in #874, checked against rules
//! written out here rather than against the specs.

mod shared;

use shared::{first_win, start};
use solgame_core::engine::{
    save::SaveGame, Action, CardState, Game as _, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};
use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};

#[derive(Clone, Copy, PartialEq)]
enum Build {
    Alternating,
    Suit,
    Any,
}

impl Build {
    /// Whether `high` follows `low`; the Ace comes after the King.
    fn follows(self, high: Card, low: Card) -> bool {
        low.rank.value() % 13 + 1 == high.rank.value()
            && match self {
                Self::Alternating => high.suit.is_red() != low.suit.is_red(),
                Self::Suit => high.suit == low.suit,
                Self::Any => true,
            }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Gaps {
    /// Filled at once from the waste, or from the stock without one.
    WasteFirst,
    StockFirst,
    /// Only the player fills them, and only from the waste.
    ByHand,
    /// Only the player fills them, also from other columns.
    ByAnyHand,
}

struct Written {
    id: &'static str,
    decks: usize,
    columns: usize,
    reserve: usize,
    dealt_base: bool,
    down: Build,
    up: Build,
    runs: bool,
    passes: usize,
    gaps: Gaps,
    /// The columns that get a card at first, if one of these has to start the homes.
    first: Option<usize>,
    /// The reserve may go to an empty column.
    reserve_in_gaps: bool,
}

fn games() -> Vec<Written> {
    use Build::{Alternating, Any, Suit};
    let game = |id, columns, reserve, dealt_base| Written {
        id,
        decks: 2,
        columns,
        reserve,
        dealt_base,
        down: Alternating,
        up: Alternating,
        runs: false,
        passes: 1,
        gaps: Gaps::WasteFirst,
        first: None,
        reserve_in_gaps: false,
    };
    let terrace = |id, columns, reserve, first| Written {
        first: Some(first),
        ..game(id, columns, reserve, false)
    };
    vec![
        game("signora", 9, 11, false),
        game("falling-star", 8, 11, true),
        Written {
            gaps: Gaps::StockFirst,
            ..game("blondes-and-brunettes", 9, 10, true)
        },
        Written {
            down: Suit,
            up: Suit,
            runs: true,
            passes: 2,
            ..game("colonel", 10, 11, false)
        },
        Written {
            down: Any,
            up: Suit,
            ..game("roman", 9, 11, false)
        },
        Written {
            decks: 4,
            ..game("double-signora", 11, 21, false)
        },
        Written {
            gaps: Gaps::ByHand,
            ..game("wood", 8, 10, true)
        },
        Written {
            decks: 1,
            gaps: Gaps::StockFirst,
            reserve_in_gaps: true,
            ..game("balcony", 7, 7, true)
        },
        terrace("terrace", 9, 11, 4),
        Written {
            gaps: Gaps::ByAnyHand,
            ..terrace("queen-of-italy", 9, 11, 4)
        },
        Written {
            up: Suit,
            ..terrace("generals-patience", 9, 13, 4)
        },
        Written {
            decks: 3,
            ..terrace("madame", 10, 15, 10)
        },
        Written {
            decks: 4,
            ..terrace("big-terrace", 11, 19, 5)
        },
        Written {
            decks: 4,
            up: Suit,
            ..terrace("admirals-patience", 11, 13, 5)
        },
        Written {
            decks: 4,
            gaps: Gaps::ByAnyHand,
            ..terrace("empress-of-italy", 11, 19, 5)
        },
    ]
}

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<CardState>> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&z| game.zone(z).to_vec()).collect()
}

fn held(game: &RuleGame, role: ZoneRole) -> usize {
    piles(game, role).iter().map(Vec::len).sum()
}

fn top(game: &RuleGame, role: ZoneRole) -> Option<Card> {
    piles(game, role).concat().last().map(|state| state.card)
}

fn base(game: &RuleGame) -> Option<Rank> {
    let homes = piles(game, Foundation).concat();
    homes.first().map(|state| state.card.rank)
}

impl Written {
    fn check_moves(&self, game: &RuleGame) {
        let spec = game.spec();
        let base = base(game);
        let unopened = self.first.is_some() && base.is_none();
        let draws = !unopened && held(game, Stock) > 0;
        if self.passes == 1 {
            assert_eq!(game.can_apply(Action::Draw), draws && !game.is_won());
        }
        for (from, zone) in spec.zones.iter().enumerate() {
            let source = game.zone(ZoneId(from as u16));
            for count in 1..=source.len() {
                let run = &source[source.len() - count..];
                let lead = run[0].card;
                let movable = matches!(zone.role, Tableau | Waste | Reserve)
                    && run.iter().all(|card| card.face_up)
                    && (count == 1
                        || self.runs
                            && zone.role == Tableau
                            && run
                                .windows(2)
                                .all(|pair| self.down.follows(pair[0].card, pair[1].card)));
                for (to, destination) in spec.zones.iter().enumerate() {
                    let target = game.zone(ZoneId(to as u16));
                    let fits = match (destination.role, target.last()) {
                        (Tableau, Some(top)) => {
                            zone.role != Reserve && self.down.follows(top.card, lead)
                        }
                        (Tableau, None) => match zone.role {
                            Reserve => self.reserve_in_gaps,
                            Tableau => self.gaps != Gaps::ByHand,
                            _ => true,
                        },
                        (Foundation, last) => {
                            count == 1
                                && destination.fixed_suit.is_none_or(|suit| suit == lead.suit)
                                && match last {
                                    None => base.is_none_or(|rank| rank == lead.rank),
                                    Some(top) => {
                                        target.len() < 13 && self.up.follows(lead, top.card)
                                    }
                                }
                        }
                        _ => false,
                    };
                    let action = Action::Move {
                        from: ZoneId(from as u16),
                        count: count as u8,
                        to: ZoneId(to as u16),
                    };
                    assert_eq!(
                        game.can_apply(action),
                        from != to
                            && movable
                            && fits
                            && !game.is_won()
                            && (!unopened
                                || (zone.role, destination.role) == (Tableau, Foundation)),
                        "{}: {action:?}",
                        self.id
                    );
                }
            }
        }
    }
}

#[test]
fn openings_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        let game = start(id, 6);
        assert_eq!(piles(&game, Tableau).len(), written.columns, "{id}");
        let first = written.first.unwrap_or(written.columns);
        let heights: Vec<_> = piles(&game, Tableau).iter().map(Vec::len).collect();
        assert!(heights[..first].iter().all(|&height| height == 1), "{id}");
        assert_eq!(heights.iter().sum::<usize>(), first, "{id}");
        assert_eq!(piles(&game, Reserve).len(), 1, "{id}");
        assert_eq!(held(&game, Reserve), written.reserve, "{id}");
        assert!([Tableau, Reserve, Foundation]
            .iter()
            .flat_map(|&role| piles(&game, role).concat())
            .all(|card| card.face_up));
        assert_eq!(piles(&game, Foundation).len(), 4 * written.decks, "{id}");
        let homes = usize::from(written.dealt_base);
        assert_eq!(held(&game, Foundation), homes, "{id}");
        let left = 52 * written.decks - first - written.reserve - homes;
        assert_eq!(held(&game, Stock), left, "{id}");
        assert_eq!(held(&game, Waste), 0, "{id}");
    }
}

#[test]
fn moves_and_gaps_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        let (mut from_waste, mut from_stock, mut open) = (0, 0, 0);
        for seed in 0..6_u64 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            for turn in 0..260_usize {
                written.check_moves(&game);
                let legal = game.legal_actions();
                if legal.is_empty() {
                    break;
                }
                let action = legal[(turn * 7 + seed as usize) % legal.len()];
                let (waste, stock) = (top(&game, Waste), top(&game, Stock));
                let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
                let cleared = match action {
                    Action::Move { from, count, .. }
                        if role(from) == Tableau && game.zone(from).len() == usize::from(count) =>
                    {
                        Some(from)
                    }
                    _ => None,
                };
                let opens = written.first.is_some() && base(&game).is_none();
                let next = piles(&game, Stock).concat();
                game.apply(action).unwrap();
                save.actions.push(action);
                if opens {
                    // The first gap and all columns that had no card yet.
                    let columns = piles(&game, Tableau).concat();
                    assert_eq!(columns.len(), written.columns, "{id}");
                    let gaps = written.columns + 1 - written.first.unwrap();
                    assert_eq!(held(&game, Stock), next.len() - gaps, "{id}");
                    continue;
                }
                if let Some(column) = cleared {
                    let filled = game.zone(column).iter().map(|state| state.card);
                    let expected = match written.gaps {
                        Gaps::WasteFirst => waste.or(stock),
                        Gaps::StockFirst => stock.or(waste),
                        Gaps::ByHand | Gaps::ByAnyHand => None,
                    };
                    assert_eq!(filled.collect::<Vec<_>>(), Vec::from_iter(expected), "{id}");
                    from_waste += usize::from(expected.is_some() && expected == waste);
                    from_stock += usize::from(expected.is_some() && expected == stock);
                    open += usize::from(expected.is_none());
                }
            }
            let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(saved.replay().unwrap().view(), game.view(), "{id}");
        }
        match written.gaps {
            Gaps::WasteFirst => assert!(from_waste > 0, "{id}"),
            Gaps::StockFirst => assert!(from_stock > 0, "{id}"),
            Gaps::ByHand | Gaps::ByAnyHand => assert!(open > 0, "{id}"),
        }
    }
}

#[test]
fn the_stock_lasts_as_many_passes_as_written() {
    for written in games() {
        let mut game = start(written.id, 3);
        if written.first.is_some() {
            assert!(!game.can_apply(Action::Draw));
            let opening = game.legal_actions()[0];
            game.apply(opening).unwrap();
        }
        let cards = held(&game, Stock);
        for pass in 0..written.passes {
            if pass > 0 {
                game.apply(Action::Draw).unwrap();
                assert_eq!(held(&game, Stock), cards, "{}", written.id);
            }
            for turned in 1..=cards {
                game.apply(Action::Draw).unwrap();
                assert_eq!(held(&game, Waste), turned, "{}", written.id);
            }
        }
        assert!(!game.can_apply(Action::Draw), "{}", written.id);
    }
}

/// What a position is worth to the player below.
fn worth(game: &RuleGame, written: &Written) -> i64 {
    let ordered: i64 = piles(game, Tableau)
        .iter()
        .flat_map(|column| column.windows(2))
        .map(
            |pair| match written.down.follows(pair[0].card, pair[1].card) {
                true => 3,
                false => -3,
            },
        )
        .sum();
    12 * held(game, Foundation) as i64 + ordered
        - 25 * held(game, Reserve) as i64
        - 6 * held(game, Waste) as i64
        - held(game, Stock) as i64
        - 25 * i64::from(game.redeals_used())
}

/// A player that follows the most promising lines side by side.
fn wins(written: &Written, seed: u64, width: usize) -> bool {
    first_win(start(written.id, seed), 700, width, |game| {
        worth(game, written)
    })
    .is_some()
}

/// Seeds that the player above wins while it follows few lines.
#[test]
fn every_game_can_be_won() {
    let found = [
        ("signora", 1, 12),
        ("falling-star", 5, 12),
        ("blondes-and-brunettes", 1, 12),
        ("colonel", 2, 12),
        ("roman", 124, 20),
        ("double-signora", 2, 12),
        ("wood", 1, 12),
        ("balcony", 1, 12),
    ];
    for (id, seed, width) in found {
        let games = games();
        let written = games.iter().find(|game| game.id == id).unwrap();
        assert!(wins(written, seed, width), "{id}");
    }
}

/// All Kings lie on four other cards, and wait until the reserve has been cleared once.
#[test]
fn the_bastille_opens_when_the_reserve_is_cleared() {
    let game = start("bastille-day", 2);
    let reserves = piles(&game, Reserve);
    let kings = |cards: &[CardState]| cards.iter().filter(|c| c.card.rank == Rank::King).count();
    assert_eq!([reserves[0].len(), reserves[1].len()], [9, 12]);
    assert_eq!([kings(&reserves[1][..4]), kings(&reserves[1][4..])], [0, 8]);
    assert!(reserves[1].iter().all(|card| !card.face_up));
    assert!(piles(&game, Tableau).iter().all(|column| column.len() == 4));
    assert_eq!(held(&game, Stock), 51);
    let zones = game.spec().zones_of(Reserve);
    let (reserve, bastille) = (zones[0], zones[1]);
    let (mut opened, mut stacked) = (0, 0);
    for seed in 0..40_u64 {
        let mut game = start("bastille-day", seed);
        let mut open = false;
        for turn in 0..400_usize {
            open |= game.zone(reserve).is_empty();
            let legal = game.legal_actions();
            for &action in &legal {
                if let Action::Move { from, to, .. } = action {
                    assert_ne!(to, bastille);
                    assert!(open || from != bastille);
                    assert!(to != reserve || from == bastille);
                }
            }
            let to_reserve = Action::Move {
                from: bastille,
                count: 1,
                to: reserve,
            };
            let left = !game.zone(bastille).is_empty();
            assert_eq!(legal.contains(&to_reserve), open && left, "{seed}");
            opened += usize::from(open && left);
            stacked += usize::from(open && left && !game.zone(reserve).is_empty());
            // Reserve cards first, so that it is cleared.
            let from_reserve =
                |a: &&Action| matches!(a, Action::Move { from, .. } if *from == reserve);
            let chosen = legal.iter().find(from_reserve).filter(|_| !open);
            let Some(&action) = chosen.or(legal.get((turn * 7 + 3) % legal.len().max(1))) else {
                break;
            };
            game.apply(action).unwrap();
        }
    }
    assert!(opened > 0 && stacked > 0, "{opened} {stacked}");
}

/// Seeds that a search wins, with the lines it follows and what it takes off for a card
/// in the reserve, on the waste, and out of order. None was found for Admiral's Patience.
#[test]
fn games_with_a_chosen_opening_can_be_won() {
    for (id, seed, width, reserve, waste, unordered) in [
        ("terrace", 1, 8, 20, 4, 3),
        ("queen-of-italy", 5, 8, 8, 1, 1),
        ("generals-patience", 211, 8, 20, 4, 3),
        ("madame", 4, 8, 20, 4, 3),
        ("big-terrace", 5, 5, 8, 1, 1),
        ("empress-of-italy", 67, 5, 8, 1, 1),
        ("bastille-day", 50, 12, 2, 1, 1),
    ] {
        let worth = |game: &RuleGame| {
            let columns = piles(game, Tableau);
            let ordered = columns
                .iter()
                .flat_map(|column| column.windows(2))
                .map(|pair| {
                    let (lower, upper) = (pair[0], pair[1]);
                    let fits = lower.face_up && Build::Alternating.follows(lower.card, upper.card);
                    let hidden = if lower.face_up { 0 } else { 10 };
                    (if fits { 3 } else { -unordered }) - hidden
                });
            let empty = columns.iter().filter(|column| column.is_empty()).count() as i64;
            12 * held(game, Foundation) as i64 + ordered.sum::<i64>()
                - 3 * empty
                - reserve * held(game, Reserve) as i64
                - waste * held(game, Waste) as i64
                - held(game, Stock) as i64
        };
        let won = first_win(start(id, seed), 600, width, worth);
        assert!(won.is_some(), "no win in {id}");
    }
}
