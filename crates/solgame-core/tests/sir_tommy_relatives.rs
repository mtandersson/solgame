//! Openings and rules of the Sir Tommy, Four Seasons and Little Billie relatives
//! added in #880, checked against rules written out here rather than against the specs.
use std::collections::BTreeSet;

use solgame_core::engine::{
    demo::caption, registry, save::SaveGame, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};

use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

/// How the foundations build.
#[derive(Clone, Copy, PartialEq)]
enum Home {
    /// Up from the Ace in suit, or in any suit.
    Suit,
    AnySuit,
    /// Half up from the Ace, half down from the King, in suit.
    BothWays,
    /// The same in alternating colours, from cards dealt there.
    Colours,
    /// Up in suit from the rank dealt first, round the corner.
    Dealt,
}

/// What a card must lie on in a column.
type Fits = fn(Card, Card) -> bool;

const NOTHING: Fits = |_, _| false;
const ANYTHING: Fits = |_, _| true;
const DOWN: Fits = |card, on| card.rank.value() + 1 == on.rank.value();

struct Case {
    id: &'static str,
    columns: Vec<usize>,
    cells: usize,
    reserve: usize,
    waste: usize,
    /// Cards on the foundations at the start; `None` if the deck decides.
    dealt: Option<usize>,
    homes: usize,
    home: Home,
    /// What cards from the waste and from other columns go on.
    from_waste: Fits,
    between: Fits,
    /// Whether an ordered run moves as one, alone or over empty columns.
    runs: Runs,
    /// Whether cards from the waste and from columns go to empty columns.
    fills: (bool, bool),
}

#[derive(Clone, Copy, PartialEq)]
enum Runs {
    One,
    Buffered,
    Whole,
}

fn cases() -> Vec<Case> {
    let heaps = |id, columns, homes, home| Case {
        id,
        columns: vec![0; columns],
        cells: 0,
        reserve: 0,
        waste: 1,
        dealt: Some(0),
        homes,
        home,
        from_waste: ANYTHING,
        between: NOTHING,
        runs: Runs::One,
        fills: (true, false),
    };
    let build = |id, columns, homes, home, fits| Case {
        columns,
        waste: 0,
        from_waste: fits,
        between: fits,
        fills: (true, true),
        ..heaps(id, 0, homes, home)
    };
    let fans = |id, count, full: usize| Case {
        columns: vec![4; count],
        cells: full,
        fills: (false, false),
        ..build(id, vec![], 8, Home::BothWays, NOTHING)
    };
    vec![
        heaps("lady-betty", 6, 4, Home::Suit),
        Case {
            dealt: Some(4),
            ..heaps("alternate", 4, 4, Home::Colours)
        },
        Case {
            reserve: 13,
            dealt: None,
            ..heaps("frog", 5, 8, Home::AnySuit)
        },
        Case {
            reserve: 13,
            dealt: Some(8),
            ..heaps("fly", 5, 8, Home::AnySuit)
        },
        Case {
            columns: vec![1; 20],
            waste: 0,
            fills: (false, false),
            ..heaps("colorado", 0, 8, Home::BothWays)
        },
        Case {
            dealt: Some(4),
            fills: (false, false),
            ..build("acquaintance", vec![1; 4], 4, Home::AnySuit, NOTHING)
        },
        Case {
            runs: Runs::Buffered,
            ..build("assembly", vec![1; 4], 4, Home::AnySuit, DOWN)
        },
        Case {
            runs: Runs::Whole,
            ..build("blockade", vec![1; 12], 8, Home::Suit, |card, on| {
                DOWN(card, on) && card.suit == on.suit
            })
        },
        build("barricade-a", vec![3; 12], 8, Home::AnySuit, DOWN),
        build("barricade-b", vec![2; 14], 8, Home::Suit, |card, on| {
            DOWN(card, on) && card.suit.is_red() != on.suit.is_red()
        }),
        fans("little-billie", 24, 8),
        fans("buffalo-bill", 26, 0),
        Case {
            dealt: Some(1),
            fills: (true, false),
            ..build("corners", vec![1; 5], 4, Home::Dealt, NOTHING)
        },
        Case {
            dealt: Some(1),
            ..build("czarina", vec![1; 5], 4, Home::Dealt, |card, on| {
                card.rank.value() % 13 + 1 == on.rank.value()
            })
        },
    ]
}

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn sizes(game: &RuleGame, role: ZoneRole) -> Vec<usize> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&zone| game.zone(zone).len()).collect()
}

fn held(game: &RuleGame, role: ZoneRole) -> usize {
    sizes(game, role).iter().sum()
}

fn goes_home(game: &RuleGame, case: &Case, card: Card, home: ZoneId) -> bool {
    let homes = game.spec().zones_of(Foundation);
    let at = homes.iter().position(|&zone| zone == home).unwrap();
    let down = matches!(case.home, Home::BothWays | Home::Colours) && at >= homes.len() / 2;
    let pile = game.zone(home);
    let suit = game.spec().zones[home.index()].fixed_suit;
    if suit.is_some_and(|suit| suit != card.suit) {
        return false;
    }
    let Some(top) = pile.last().map(|card| card.card) else {
        let first = match case.home {
            Home::Dealt => {
                homes
                    .iter()
                    .find_map(|&home| game.zone(home).first())
                    .unwrap()
                    .card
                    .rank
            }
            _ if down => Rank::King,
            _ => Rank::Ace,
        };
        return card.rank == first;
    };
    let (new, old) = (card.rank.value(), top.rank.value());
    let next = match case.home {
        Home::Dealt => pile.len() < 13 && old % 13 + 1 == new,
        _ if down => new + 1 == old,
        _ => old + 1 == new,
    };
    next && match case.home {
        Home::AnySuit => true,
        Home::Colours => card.suit.is_red() != top.suit.is_red(),
        _ => card.suit == top.suit,
    }
}

fn legal(game: &RuleGame, case: &Case, from: ZoneId, to: ZoneId, count: usize) -> bool {
    let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
    let pile = game.zone(from);
    let moved = &pile[pile.len() - count..];
    let card = moved[0].card;
    let target = game.zone(to).last().map(|card| card.card);
    match (role(from), role(to)) {
        (Tableau | Waste | Reserve | Cell, Foundation) => {
            count == 1 && goes_home(game, case, card, to)
        }
        (Tableau, Cell) => count == 1 && target.is_none(),
        (Waste, Tableau) => {
            count == 1 && target.map_or(case.fills.0, |on| (case.from_waste)(card, on))
        }
        (Tableau, Tableau) => {
            let spare = sizes(game, Tableau).iter().filter(|&&n| n == 0).count()
                - usize::from(target.is_none());
            let most = match case.runs {
                Runs::One => 1,
                Runs::Buffered => 1 << spare,
                Runs::Whole => usize::MAX,
            };
            count <= most
                && moved
                    .windows(2)
                    .all(|two| (case.between)(two[1].card, two[0].card))
                && target.map_or(case.fills.1, |on| (case.between)(card, on))
        }
        _ => false,
    }
}

fn check(game: &RuleGame, case: &Case) -> BTreeSet<(u8, u8)> {
    let mut seen = BTreeSet::new();
    let zones = (0..game.spec().zones.len() as u16).map(ZoneId);
    for from in zones.clone() {
        for to in zones.clone().filter(|&to| to != from) {
            for count in 1..=game.zone(from).len() {
                let expected = legal(game, case, from, to, count);
                // Runs over empty columns are an action of their own.
                let count = count as u8;
                let action = if case.runs == Runs::Buffered && count > 1 {
                    Action::CompoundMove { from, to, count }
                } else {
                    Action::Move { from, to, count }
                };
                assert_eq!(game.can_apply(action), expected, "{}: {action:?}", case.id);
                if expected {
                    let role = |zone: ZoneId| game.spec().zones[zone.index()].role as u8;
                    seen.insert((role(from), role(to)));
                }
            }
        }
    }
    seen
}

#[test]
fn sir_tommy_relatives_follow_the_written_rules() {
    for case in cases() {
        let id = case.id;
        let mut seen = BTreeSet::new();
        let (mut home, mut redeals) = (0, 0);
        for seed in 0..12 {
            let mut game = start(id, seed);
            assert_eq!(sizes(&game, Tableau), case.columns, "{id}");
            assert_eq!(held(&game, Reserve), case.reserve, "{id}");
            assert_eq!(held(&game, Cell), case.cells, "{id}");
            assert_eq!(held(&game, Waste), case.waste, "{id}");
            assert_eq!(sizes(&game, Foundation).len(), case.homes, "{id}");
            if let Some(dealt) = case.dealt {
                assert_eq!(held(&game, Foundation), dealt, "{id}");
            }
            let opening = game.clone();
            let mut save = SaveGame::new(game.deal_id());
            let mut pick = seed + 1;
            for _ in 0..400 {
                if game.outcome() != Outcome::Playing {
                    break;
                }
                seen.extend(check(&game, &case));
                let actions = game.legal_actions();
                if actions.is_empty() {
                    break;
                }
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let homes = game.spec().zones_of(Foundation);
                let homeward = actions
                    .iter()
                    .copied()
                    .find(|action| matches!(action, Action::Move { to, .. } if homes.contains(to)));
                // Bring most cards home, and leave a redeal for when little else is left.
                let others: Vec<_> = actions
                    .iter()
                    .copied()
                    .filter(|&action| action != Action::Redeal)
                    .collect();
                let action = match homeward {
                    Some(action) if pick >> 62 != 0 => action,
                    _ if others.is_empty() || pick >> 58 == 0 => {
                        actions[(pick >> 33) as usize % actions.len()]
                    }
                    _ => others[(pick >> 33) as usize % others.len()],
                };
                redeals += usize::from(action == Action::Redeal);
                game.apply(action).unwrap();
                save.actions.push(action);
            }
            home = home.max(held(&game, Foundation));
            if game.outcome() != Outcome::Won {
                let restored = SaveGame::decode(&save.encode().unwrap()).unwrap();
                assert_eq!(restored.replay().unwrap(), game, "{id}");
            }
            while game.undo() {}
            assert_eq!(game.view(), opening.view(), "{id}");
        }
        println!("{id}: at most {home} cards home, {redeals} redeals, {seen:?}");
        assert!(
            seen.contains(&(Tableau as u8, Foundation as u8)),
            "{id}: {seen:?}"
        );
        assert_eq!(
            redeals > 0,
            matches!(id, "acquaintance" | "little-billie"),
            "{id}"
        );
    }
}

/// The stock turns up its next card by itself, fills gaps and deals rows as written.
#[test]
fn stocks_work_as_written() {
    for id in ["lady-betty", "alternate", "frog", "fly"] {
        let mut game = start(id, 2);
        let waste = game.spec().first_of(Waste).unwrap();
        let heap = game.spec().first_of(Tableau).unwrap();
        while held(&game, Stock) > 0 {
            let left = held(&game, Stock);
            assert!(!game.can_apply(Action::Draw) && !game.can_apply(Action::DealRow));
            game.apply(Action::Move {
                from: waste,
                to: heap,
                count: 1,
            })
            .unwrap();
            assert_eq!((held(&game, Stock), held(&game, Waste)), (left - 1, 1));
        }
    }
    for (id, passes) in [("czarina", 1), ("corners", 3)] {
        let mut game = start(id, 2);
        let mut turned = 0;
        while game.can_apply(Action::Draw) {
            turned += usize::from(held(&game, Stock) > 0);
            game.apply(Action::Draw).unwrap();
        }
        assert_eq!(turned, 46 * passes, "{id}");
    }
    let mut game = start("blockade", 2);
    for row in 1..=7 {
        game.apply(Action::DealRow).unwrap();
        assert_eq!(sizes(&game, Tableau), [row + 1; 12]);
    }
    game.apply(Action::DealRow).unwrap();
    assert_eq!(held(&game, Stock), 0);
    assert!(!game.can_apply(Action::DealRow));
    // The waste holds one card where each must be played before the next.
    for id in ["colorado", "barricade-a"] {
        let mut game = start(id, 2);
        game.apply(Action::Draw).unwrap();
        assert!(!game.can_apply(Action::Draw), "{id}");
    }
    // No column stays empty while the stock lasts.
    for id in [
        "colorado",
        "blockade",
        "barricade-a",
        "barricade-b",
        "czarina",
        "corners",
    ] {
        let mut filled = 0;
        for seed in 0..30 {
            let mut game = start(id, seed);
            for _ in 0..60 {
                let homes = game.spec().zones_of(Foundation);
                let actions = game.legal_actions();
                let homeward = actions
                    .iter()
                    .copied()
                    .find(|action| matches!(action, Action::Move { to, .. } if homes.contains(to)));
                let Some(action) = homeward.or_else(|| actions.first().copied()) else {
                    break;
                };
                let before = held(&game, Stock);
                game.apply(action).unwrap();
                if held(&game, Stock) > 0 {
                    assert!(!sizes(&game, Tableau).contains(&0), "{id}");
                }
                filled += usize::from(
                    matches!(action, Action::Move { .. }) && held(&game, Stock) < before,
                );
            }
        }
        assert!(filled > 0, "{id}");
    }
}

/// Thirteen cards that are no Aces, and at least one Ace at home.
#[test]
fn frog_sends_aces_home_while_it_deals() {
    let mut late = 0;
    for seed in 0..60 {
        let game = start("frog", seed);
        let reserve = game.zone(game.spec().first_of(Reserve).unwrap());
        assert!(reserve.iter().all(|card| card.card.rank != Rank::Ace));
        let homes = game.spec().zones_of(Foundation);
        let aces: Vec<_> = homes.iter().filter_map(|&z| game.zone(z).last()).collect();
        assert!(!aces.is_empty() && aces.iter().all(|card| card.card.rank == Rank::Ace));
        assert_eq!(held(&game, Stock), 104 - 13 - 1 - aces.len());
        late += usize::from(aces.len() == 1);
    }
    assert!(late > 0);
}

/// Acquaintance keeps the order of the gathered cards; Little Billie shuffles
/// them and leaves its cells alone.
#[test]
fn redeals_gather_as_written() {
    let mut game = start("acquaintance", 4);
    while held(&game, Stock) > 0 {
        game.apply(Action::DealRow).unwrap();
    }
    for _ in 0..2 {
        let columns = game.spec().zones_of(Tableau);
        let gathered: Vec<Card> = columns
            .iter()
            .flat_map(|&zone| game.zone(zone).iter().map(|card| card.card))
            .collect();
        game.apply(Action::Redeal).unwrap();
        assert_eq!(sizes(&game, Tableau), [1; 4]);
        assert!(!game.can_apply(Action::Redeal));
        while held(&game, Stock) > 0 {
            game.apply(Action::DealRow).unwrap();
        }
        for (at, card) in gathered.iter().enumerate() {
            assert_eq!(game.zone(columns[at % 4])[at / 4].card, *card);
        }
    }
    assert!(!game.can_apply(Action::Redeal));

    let mut game = start("little-billie", 4);
    let cards = |game: &RuleGame, role| -> Vec<Card> {
        let zones = game.spec().zones_of(role).into_iter();
        zones
            .flat_map(|zone| {
                game.zone(zone)
                    .iter()
                    .map(|card| card.card)
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    let (cells, before) = (cards(&game, Cell), cards(&game, Tableau));
    for _ in 0..2 {
        game.apply(Action::Redeal).unwrap();
        assert_eq!(sizes(&game, Tableau), [4; 24]);
    }
    assert!(!game.can_apply(Action::Redeal));
    assert_eq!(cards(&game, Cell), cells);
    let after = cards(&game, Tableau);
    assert_ne!(after, before);
    let sorted = |mut cards: Vec<Card>| {
        cards.sort_by_key(|card| (card.suit as u8, card.rank as u8));
        cards
    };
    assert_eq!(sorted(after), sorted(before));
}

#[test]
fn help_and_demo_say_what_the_rules_do() {
    for id in ["lady-betty", "alternate", "fly", "frog"] {
        let moves = registry::lookup_str(id).unwrap().metadata().rules.moves;
        assert!(
            moves.contains(&"Only a card from the waste can fill an empty heap."),
            "{id}: {moves:?}"
        );
    }
    for id in ["barricade-a--r1", "colorado--r1"] {
        let stock = registry::lookup_str(id).unwrap().metadata().rules.stock;
        assert!(!stock.contains("no redeal"), "{id}: {stock}");
        assert!(stock.contains("turned over once"), "{id}: {stock}");
    }
    let said = caption(&start("little-billie", 7), Action::Redeal);
    assert!(said.contains("shuffled"), "{said}");
}
