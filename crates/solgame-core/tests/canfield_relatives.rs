//! The Canfield relatives of #873 and the games whose stock turns fewer cards
//! in every pass, checked against rules written out here rather than against
//! the specs.

use solgame_core::engine::{
    registry, save::SaveGame, Action, CardState, Event, Game as _, IllegalMove, RuleGame, ZoneId,
    ZoneRole,
};
use solgame_core::{Card, Rank};
use std::hash::{Hash, Hasher};
use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};

#[derive(Clone, Copy, PartialEq)]
enum Build {
    Alternating,
    Suit,
    Any,
}

#[derive(Clone, Copy, PartialEq)]
enum Homes {
    /// Every home starts on the rank of the first dealt card.
    Dealt,
    /// All Aces lie there from the start.
    AcesDealt,
    /// All Twos lie there from the start, and the Aces go there last.
    TwosDealt,
    /// Aces go there during play.
    Aces,
    /// Four go up from the Ace and four down from the King.
    BothWays,
}

#[derive(Clone, Copy, PartialEq)]
enum Gap {
    Any,
    /// Any card, but not from another column.
    NotFromColumns,
    Only(Rank),
}

struct Written {
    id: &'static str,
    decks: usize,
    /// Cards and open cards of each column.
    columns: Vec<(usize, usize)>,
    /// Cards of each reserve, and whether all of them are open.
    reserves: (Vec<usize>, bool),
    /// An empty column takes the top of the reserve at once.
    refill: bool,
    build: Build,
    homes: Homes,
    gap: Gap,
    /// Cards turned at a time in each pass; the last one goes on for ever
    /// where the flag is set.
    passes: (Vec<usize>, bool),
    single: bool,
}

fn games() -> Vec<Written> {
    use Build::{Alternating, Any as AnySuit, Suit};
    use Homes::{Aces, AcesDealt, BothWays, Dealt, TwosDealt};
    let canfield = |id, columns, build, homes, passes: &[usize], for_ever| Written {
        id,
        decks: 1,
        columns: vec![(1, 1); columns],
        reserves: (vec![13], false),
        refill: true,
        build,
        homes,
        gap: Gap::Any,
        passes: (passes.to_vec(), for_ever),
        single: false,
    };
    let double = |id, columns, reserve, homes, passes: &[usize], for_ever| Written {
        decks: 2,
        reserves: (vec![reserve], false),
        ..canfield(id, columns, Alternating, homes, passes, for_ever)
    };
    let minerva = |id, decks, columns, reserve, passes| Written {
        decks,
        columns: vec![(4, 2); columns],
        reserves: (vec![reserve], true),
        refill: false,
        gap: Gap::Only(Rank::King),
        ..canfield(id, columns, Alternating, Aces, passes, false)
    };
    let rush: &[usize] = &[3, 2, 1];
    vec![
        canfield("rainbow", 4, AnySuit, Dealt, &[1], false),
        canfield("kansas", 3, AnySuit, Dealt, &[1], false),
        canfield("coyote", 4, Suit, AcesDealt, &[1, 1], false),
        canfield("storehouse", 4, Suit, TwosDealt, &[1, 1, 1], false),
        canfield("canfield-rush", 4, Alternating, Dealt, rush, false),
        Written {
            reserves: (vec![13], true),
            refill: false,
            ..canfield("superior-canfield", 4, Alternating, Dealt, &[3], true)
        },
        Written {
            reserves: (vec![3; 4], true),
            refill: false,
            ..canfield("countess", 4, Alternating, Dealt, rush, false)
        },
        double("double-canfield", 5, 13, Dealt, &[3], true),
        double("two-demons", 8, 40, Dealt, &[3], true),
        double("variegated-canfield", 5, 13, AcesDealt, &[3, 3, 3], false),
        Written {
            gap: Gap::NotFromColumns,
            ..double("american-toad", 8, 20, Dealt, &[1, 1], false)
        },
        Written {
            gap: Gap::Only(Rank::Seven),
            ..canfield("lafayette", 4, Alternating, BothWays, &[3], true)
        },
        minerva("minerva", 1, 7, 11, &[1, 1]),
        minerva("munger", 1, 7, 7, &[1]),
        minerva("mystique", 1, 7, 9, &[1]),
        minerva("double-minerva", 2, 9, 13, &[1, 1]),
        Written {
            columns: (1..=7).map(|height| (height, 1)).collect(),
            reserves: (vec![], false),
            refill: false,
            gap: Gap::Only(Rank::King),
            ..canfield("gold-rush", 7, Alternating, Aces, rush, false)
        },
        Written {
            decks: 2,
            columns: vec![(4, 4); 10],
            reserves: (vec![], false),
            refill: false,
            single: true,
            ..canfield("thieves-rush", 10, Suit, Aces, rush, false)
        },
    ]
}

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<CardState>> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&z| game.zone(z).to_vec()).collect()
}

fn held(game: &RuleGame, role: ZoneRole) -> usize {
    piles(game, role).iter().map(Vec::len).sum()
}

impl Written {
    /// The sequence goes round only where the homes start on a dealt rank.
    fn next(&self, low: Card, high: Card) -> bool {
        let (low, high) = (low.rank.value(), high.rank.value());
        low + 1 == high
            || matches!(self.homes, Homes::Dealt | Homes::TwosDealt) && low == 13 && high == 1
    }

    fn builds(&self, upper: Card, lower: Card) -> bool {
        self.next(upper, lower)
            && match self.build {
                Build::Alternating => upper.suit.is_red() != lower.suit.is_red(),
                Build::Suit => upper.suit == lower.suit,
                Build::Any => true,
            }
    }

    fn goes_home(&self, card: Card, place: usize, home: &[CardState], base: Rank) -> bool {
        let down = self.homes == Homes::BothWays && place >= 4;
        match home.last() {
            None if down => card.rank == Rank::King,
            None => card.rank == base,
            Some(_) if home.len() == 13 => false,
            Some(top) => {
                card.suit == top.card.suit
                    && if down {
                        self.next(card, top.card)
                    } else {
                        self.next(top.card, card)
                    }
            }
        }
    }

    fn check_moves(&self, game: &RuleGame, base: Rank) {
        let spec = game.spec();
        let homes = spec.zones_of(Foundation);
        for (from, zone) in spec.zones.iter().enumerate() {
            let source = game.zone(ZoneId(from as u16));
            for count in 1..=source.len() {
                let run = &source[source.len() - count..];
                let together = count == 1
                    || zone.role == Tableau
                        && !self.single
                        && run
                            .windows(2)
                            .all(|pair| self.builds(pair[1].card, pair[0].card));
                let movable = matches!(zone.role, Tableau | Waste | Reserve)
                    && together
                    && run.iter().all(|card| card.face_up);
                let lead = run[0].card;
                for (to, destination) in spec.zones.iter().enumerate() {
                    let target = game.zone(ZoneId(to as u16));
                    let fits = match destination.role {
                        Tableau => match (target.last(), self.gap) {
                            (Some(top), _) => self.builds(lead, top.card),
                            (None, Gap::Any) => true,
                            (None, Gap::NotFromColumns) => zone.role != Tableau,
                            (None, Gap::Only(rank)) => lead.rank == rank,
                        },
                        Foundation => {
                            let place = homes.iter().position(|home| home.index() == to).unwrap();
                            count == 1
                                && destination.fixed_suit.is_none_or(|suit| suit == lead.suit)
                                && self.goes_home(lead, place, target, base)
                        }
                        _ => false,
                    };
                    let action = Action::Move {
                        from: ZoneId(from as u16),
                        count: count as u8,
                        to: ZoneId(to as u16),
                    };
                    // Only Klondike's close relative lets cards return.
                    if zone.role == Foundation && self.id == "gold-rush" {
                        continue;
                    }
                    assert_eq!(
                        game.can_apply(action),
                        from != to && movable && fits && !game.is_won(),
                        "{}: {action:?}",
                        self.id
                    );
                }
            }
        }
    }

    fn base(&self, game: &RuleGame) -> Rank {
        match self.homes {
            Homes::Dealt => piles(game, Foundation).concat()[0].card.rank,
            Homes::TwosDealt => Rank::Two,
            _ => Rank::Ace,
        }
    }
}

#[test]
fn openings_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        let game = start(id, 6);
        let shape = |role| {
            piles(&game, role)
                .iter()
                .map(|pile| (pile.len(), pile.iter().filter(|card| card.face_up).count()))
                .collect::<Vec<_>>()
        };
        assert_eq!(shape(Tableau), written.columns, "{id}");
        if id.contains("minerva") || ["munger", "mystique"].contains(&id) {
            for column in piles(&game, Tableau) {
                let open: Vec<_> = column.iter().map(|card| card.face_up).collect();
                assert_eq!(open, [false, true, false, true], "{id}");
            }
        }
        let (heights, open) = &written.reserves;
        let reserves: Vec<_> = heights
            .iter()
            .map(|&height| (height, if *open { height } else { 1 }))
            .collect();
        assert_eq!(shape(Reserve), reserves, "{id}");
        assert!(piles(&game, Reserve)
            .iter()
            .all(|pile| pile.last().unwrap().face_up));
        let homes = match written.homes {
            Homes::Dealt => 1,
            Homes::AcesDealt | Homes::TwosDealt => 4 * written.decks,
            Homes::Aces | Homes::BothWays => 0,
        };
        assert_eq!(held(&game, Foundation), homes, "{id}");
        let dealt: usize = written.columns.iter().map(|column| column.0).sum();
        let left = 52 * written.decks - dealt - heights.iter().sum::<usize>() - homes;
        assert_eq!(held(&game, Stock), left, "{id}");
        assert_eq!(held(&game, Waste), 0, "{id}");
        let mut copies = std::collections::HashMap::new();
        for zone in 0..game.spec().zones.len() {
            for state in game.zone(ZoneId(zone as u16)) {
                *copies.entry(state.card).or_insert(0) += 1;
            }
        }
        assert!(copies.len() == 52 && copies.values().all(|&n| n == written.decks));
    }
}

#[test]
fn moves_and_refills_match_the_written_rules() {
    for written in games() {
        let id = written.id;
        let (mut refills, mut own_gaps) = (0, 0);
        for seed in 0..3 {
            let mut game = start(id, seed);
            let base = written.base(&game);
            let mut save = SaveGame::new(game.deal_id());
            for turn in 0..160_usize {
                written.check_moves(&game, base);
                let legal: Vec<_> = game
                    .legal_actions()
                    .into_iter()
                    .filter(|action| !matches!(action, Action::CompoundMove { .. }))
                    .collect();
                if legal.is_empty() {
                    break;
                }
                let action = legal[(turn * 7 + seed as usize) % legal.len()];
                let reserve = held(&game, Reserve);
                let top = piles(&game, Reserve).concat().last().map(|c| c.card);
                let cleared = match action {
                    Action::Move { from, count, .. }
                        if game.spec().zones[from.index()].role == Tableau
                            && game.zone(from).len() == usize::from(count) =>
                    {
                        Some(from)
                    }
                    _ => None,
                };
                game.apply(action).unwrap();
                save.actions.push(action);
                if let Some(column) = cleared {
                    if written.refill && reserve > 0 {
                        assert_eq!(held(&game, Reserve), reserve - 1, "{id}");
                        assert_eq!(game.zone(column).len(), 1, "{id}");
                        assert_eq!(Some(game.zone(column)[0].card), top, "{id}");
                        refills += 1;
                    } else {
                        assert!(game.zone(column).is_empty(), "{id}");
                        own_gaps += 1;
                    }
                }
                for pile in piles(&game, Reserve) {
                    let open = pile.iter().filter(|card| card.face_up).count();
                    let expected = if written.reserves.1 {
                        pile.len()
                    } else {
                        pile.len().min(1)
                    };
                    assert_eq!(open, expected, "{id}");
                }
            }
            let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(saved.replay().unwrap().view(), game.view(), "{id}");
        }
        assert!(refills + own_gaps > 0, "{id}");
        assert_eq!(refills > 0, written.refill, "{id}");
    }
}

#[test]
fn the_stock_turns_as_many_cards_as_each_pass_allows() {
    for written in games() {
        let id = written.id;
        let mut game = start(id, 3);
        let (mut passes, for_ever) = written.passes.clone();
        if for_ever {
            passes = vec![passes[0]; 5];
        }
        let cards = held(&game, Stock);
        let order: Vec<_> = piles(&game, Stock)
            .concat()
            .iter()
            .map(|c| c.card)
            .collect();
        for (pass, &draw) in passes.iter().enumerate() {
            let again: Vec<_> = piles(&game, Stock)
                .concat()
                .iter()
                .map(|c| c.card)
                .collect();
            assert_eq!(again, order, "{id}");
            let mut left = cards;
            while left > 0 {
                assert_eq!(usize::from(game.cards_per_draw()), draw, "{id}");
                game.apply(Action::Draw).unwrap();
                assert_eq!(game.waste_fan(), draw.min(left), "{id} pass {pass}");
                left -= draw.min(left);
                assert_eq!(held(&game, Stock), left, "{id} pass {pass}");
                assert_eq!(held(&game, Waste), cards - left, "{id}");
            }
            if pass + 1 < passes.len() || for_ever {
                let before = game.clone();
                let events = game.apply(Action::Draw).unwrap();
                assert!(events.contains(&Event::StockRecycled), "{id}");
                // Taking the redeal back also takes back the smaller draw.
                assert!(game.undo());
                assert_eq!(game.view(), before.view(), "{id}");
                assert_eq!(usize::from(game.cards_per_draw()), draw, "{id}");
                game.apply(Action::Draw).unwrap();
            } else {
                assert_eq!(
                    game.check(Action::Draw),
                    Err(IllegalMove::NoRedeals),
                    "{id}"
                );
            }
        }
    }
}

/// What a position is worth to the player below.
fn worth(game: &RuleGame, written: &Written) -> i64 {
    let columns = piles(game, Tableau);
    let ordered: i64 = columns
        .iter()
        .flat_map(|column| column.windows(2))
        .map(|pair| match pair[0].face_up {
            false => -10,
            true if written.builds(pair[1].card, pair[0].card) => 4,
            true => -4,
        })
        .sum();
    let empty = columns.iter().filter(|column| column.is_empty()).count() as i64;
    20 * held(game, Foundation) as i64 + ordered + 3 * empty
        - 8 * held(game, Reserve) as i64
        - (held(game, Stock) + held(game, Waste)) as i64
        - 25 * i64::from(game.redeals_used())
}

/// A player that follows the most promising lines side by side.
fn wins(written: &Written, seed: u64, width: usize) -> bool {
    let mut seen = std::collections::HashSet::new();
    let mut lines = vec![start(written.id, seed)];
    for _ in 0..600 {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                if matches!(action, Action::CompoundMove { .. }) {
                    continue;
                }
                game.apply(action).unwrap();
                if game.is_won() {
                    return true;
                }
                let mut hash = std::hash::DefaultHasher::new();
                game.redeals_used().min(9).hash(&mut hash);
                for zone in 0..game.spec().zones.len() {
                    for state in game.zone(ZoneId(zone as u16)) {
                        (zone, state.card).hash(&mut hash);
                    }
                }
                if seen.insert(hash.finish()) {
                    next.push((worth(game, written), line, action));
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

/// Seeds that the player above wins while it follows few lines.
#[test]
fn every_game_can_be_won() {
    let found = [
        ("rainbow", 1, 20),
        ("kansas", 122, 40),
        ("coyote", 12, 20),
        ("storehouse", 3, 20),
        ("canfield-rush", 1, 20),
        ("superior-canfield", 2, 20),
        ("countess", 1, 20),
        ("double-canfield", 1, 20),
        ("two-demons", 12, 20),
        ("variegated-canfield", 826, 20),
        ("american-toad", 1, 20),
        ("lafayette", 4, 20),
        ("minerva", 8, 20),
        ("munger", 12, 20),
        ("mystique", 7, 20),
        ("double-minerva", 12, 20),
        ("gold-rush", 2, 20),
        ("thieves-rush", 2, 20),
    ];
    for written in games() {
        let &(id, seed, width) = found.iter().find(|(id, ..)| *id == written.id).unwrap();
        assert!(wins(&written, seed, width), "{id}");
    }
}
