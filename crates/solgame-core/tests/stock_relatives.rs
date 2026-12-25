//! Openings, building rules and stocks of the Klondike relatives added in #868
//! and #1001 and the Forty Thieves and Busy Aces relatives added in #871 and #872,
//! checked against rules written out here rather than against the specs.
mod shared;

use shared::start;
use solgame_core::engine::{
    save::SaveGame, Action, CardState, Event, Game as _, Redeals, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::Card;

#[derive(Clone, Copy, PartialEq)]
enum Build {
    Alternating,
    Colour,
    Suit,
    OtherSuit,
    AnySuit,
    /// One rank higher in the same suit.
    UpInSuit,
    /// One rank higher or lower.
    EitherWayInSuit,
    EitherWayAlternating,
}

impl Build {
    fn fits(self, upper: Card, lower: Card, wraps: bool) -> bool {
        let (red, suit) = (
            upper.suit.is_red() == lower.suit.is_red(),
            upper.suit == lower.suit,
        );
        let (u, l) = (upper.rank.value(), lower.rank.value());
        let (u, l) = if self == Self::UpInSuit {
            (l, u)
        } else {
            (u, l)
        };
        let either = matches!(self, Self::EitherWayInSuit | Self::EitherWayAlternating);
        (u + 1 == l || either && u == l + 1 || wraps && u == 13 && l == 1)
            && match self {
                Self::Alternating | Self::EitherWayAlternating => !red,
                Self::Colour => red,
                Self::Suit | Self::UpInSuit | Self::EitherWayInSuit => suit,
                Self::OtherSuit => !suit,
                Self::AnySuit => true,
            }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Group {
    /// Ordered runs under this build rule.
    Run(Build),
    /// Whatever lies on an open card.
    Loose,
    Single,
}

#[derive(Clone, Copy, PartialEq)]
enum Stock {
    None,
    /// Cards per draw and redeals.
    Waste(u8, Redeals),
    /// Full rows and the size of the last one.
    Rows(usize, usize),
    /// Cards that each of three wastes ends up with.
    ThreeWastes([usize; 3]),
    /// Three cards to each of two wastes, this many times.
    TwoWastes(usize),
}

struct Case {
    id: &'static str,
    /// Number of cards and of open cards at the end of each column.
    columns: Vec<(usize, usize)>,
    build: Build,
    group: Group,
    any_vacancy: bool,
    stock: Stock,
}

fn stairs(n: usize) -> Vec<(usize, usize)> {
    (1..=n).map(|height| (height, 1)).collect()
}

fn open(columns: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    columns.into_iter().map(|(n, _)| (n, n)).collect()
}

fn cases() -> Vec<Case> {
    use Build::*;
    use Group::*;
    use Redeals::{Limited, Unlimited};
    use Stock::*;
    let case = |id, columns, build, group, any_vacancy, stock| Case {
        id,
        columns,
        build,
        group,
        any_vacancy,
        stock,
    };
    let alternating = Run(Alternating);
    let ten: Vec<_> = [1, 2, 3, 4, 5, 6, 7, 8, 8, 8].map(|n| (n, n)).into();
    let once = Waste(1, Limited(0));
    vec![
        case(
            "pantagruel",
            stairs(9),
            Alternating,
            alternating,
            true,
            once,
        ),
        case(
            "harp",
            stairs(9),
            Alternating,
            Single,
            false,
            Waste(1, Limited(3)),
        ),
        case(
            "endless-harp",
            stairs(10),
            Alternating,
            alternating,
            false,
            Waste(3, Unlimited),
        ),
        case(
            "carlton",
            stairs(8),
            Alternating,
            alternating,
            true,
            Rows(8, 4),
        ),
        case(
            "lexington-harp",
            stairs(8),
            Alternating,
            Loose,
            true,
            Rows(8, 4),
        ),
        case(
            "double-easthaven",
            vec![(3, 1); 8],
            Alternating,
            alternating,
            true,
            Rows(10, 0),
        ),
        case("somerset", ten.clone(), Alternating, Single, true, None),
        case("morehead", ten, OtherSuit, Single, true, None),
        case(
            "pas-seul",
            vec![(3, 1); 6],
            Alternating,
            alternating,
            true,
            once,
        ),
        case(
            "motley",
            stairs(7),
            OtherSuit,
            Run(OtherSuit),
            false,
            Waste(3, Limited(1)),
        ),
        case(
            "smokey",
            stairs(7),
            Colour,
            Run(Suit),
            false,
            Waste(1, Limited(2)),
        ),
        case(
            "athena",
            vec![(4, 1); 7],
            Alternating,
            alternating,
            false,
            Waste(3, Unlimited),
        ),
        case(
            "gold-mine",
            vec![(0, 0); 7],
            Alternating,
            alternating,
            true,
            Waste(3, Limited(0)),
        ),
        case(
            "whitehorse",
            vec![(1, 1); 7],
            Alternating,
            alternating,
            false,
            Waste(3, Unlimited),
        ),
        case(
            "spike",
            stairs(7),
            Alternating,
            alternating,
            false,
            ThreeWastes([8; 3]),
        ),
        case(
            "steve",
            open(stairs(8)),
            AnySuit,
            Run(Suit),
            true,
            Rows(8, 4),
        ),
        case(
            "batsford-again",
            stairs(10),
            Alternating,
            alternating,
            false,
            Waste(1, Limited(1)),
        ),
        case(
            "tasmanian-patience",
            vec![(4, 4); 7],
            Suit,
            Loose,
            false,
            Waste(3, Unlimited),
        ),
        case(
            "small-triangle",
            stairs(7),
            Alternating,
            alternating,
            false,
            Rows(3, 3),
        ),
        case(
            "westhaven",
            vec![(3, 1); 10],
            Alternating,
            alternating,
            true,
            Rows(2, 2),
        ),
        case(
            "thirty-six",
            vec![(6, 6); 6],
            AnySuit,
            Run(AnySuit),
            true,
            once,
        ),
        case(
            "legion",
            [1, 3, 5, 7, 7, 5, 3, 1].map(|n| (n, 1)).into(),
            Alternating,
            alternating,
            false,
            once,
        ),
        case("lanes", vec![(3, 3); 6], Alternating, Single, true, once),
        case(
            "eternal-triangle",
            open(stairs(10)),
            Alternating,
            alternating,
            false,
            Rows(4, 9),
        ),
        case(
            "suit-triangle",
            stairs(10),
            Suit,
            Run(Suit),
            false,
            Waste(3, Unlimited),
        ),
        case(
            "brazilian",
            stairs(10),
            Alternating,
            alternating,
            false,
            Rows(4, 9),
        ),
        case(
            "irmgard",
            vec![(3, 1); 9],
            Alternating,
            alternating,
            false,
            Rows(8, 5),
        ),
        case(
            "lady-jane",
            open(stairs(10)),
            AnySuit,
            Run(Suit),
            true,
            Waste(3, Limited(1)),
        ),
        case(
            "inquisitor",
            open(stairs(10)),
            Suit,
            Run(Suit),
            true,
            Waste(3, Limited(2)),
        ),
        case(
            "agnes-sorel",
            open(stairs(7)),
            Colour,
            Run(Suit),
            true,
            Rows(3, 2),
        ),
        case(
            "number-ten",
            vec![(4, 2); 10],
            Alternating,
            alternating,
            true,
            once,
        ),
        case(
            "little-forty",
            vec![(4, 4); 10],
            AnySuit,
            Run(AnySuit),
            true,
            Waste(3, Limited(2)),
        ),
        case(
            "big-forty",
            vec![(4, 4); 10],
            Suit,
            Run(Suit),
            true,
            Waste(1, Unlimited),
        ),
        case("ali-baba", vec![(4, 4); 10], Suit, Run(Suit), true, once),
        case(
            "cassim",
            vec![(4, 4); 7],
            Suit,
            Run(Suit),
            true,
            Waste(1, Unlimited),
        ),
        case(
            "roosevelt",
            vec![(4, 4); 7],
            Alternating,
            Single,
            true,
            once,
        ),
        case("san-juan-hill", vec![(4, 4); 10], Suit, Single, true, once),
        case("waning-moon", vec![(4, 4); 13], Suit, Single, true, once),
        case("lucas-leaps", vec![(4, 4); 13], Suit, Run(Suit), true, once),
        case(
            "thirty-nine-steps",
            vec![(3, 3); 13],
            Suit,
            Single,
            true,
            once,
        ),
        case(
            "eclipse",
            vec![(4, 4); 13],
            Suit,
            Run(Suit),
            true,
            Rows(4, 0),
        ),
        case("waxing-moon", vec![(4, 4); 12], Suit, Single, false, once),
        case(
            "thieves-of-egypt",
            [1, 3, 5, 7, 9, 10, 8, 6, 4, 2].map(|n| (n, n)).into(),
            Alternating,
            alternating,
            false,
            once,
        ),
        case(
            "cleopatra",
            [1, 2, 3, 4, 5, 6, 7, 6, 5, 4, 3, 2, 1]
                .map(|n| (n, 1))
                .into(),
            Suit,
            Single,
            true,
            once,
        ),
        case(
            "red-and-black",
            vec![(1, 1); 8],
            Alternating,
            alternating,
            true,
            once,
        ),
        case(
            "three-pirates",
            vec![(4, 4); 10],
            Suit,
            Single,
            true,
            ThreeWastes([22, 21, 21]),
        ),
        case(
            "mamy-susan",
            vec![(4, 4); 10],
            Alternating,
            Single,
            true,
            once,
        ),
        case(
            "little-napoleon",
            vec![(4, 1); 8],
            AnySuit,
            Run(Suit),
            true,
            once,
        ),
        case("mcclellan", vec![(4, 1); 8], Suit, Run(Suit), true, once),
        case("waterloo", vec![(1, 1); 6], AnySuit, Run(Suit), true, once),
        case(
            "double-rail",
            vec![(1, 1); 5],
            AnySuit,
            Run(AnySuit),
            true,
            once,
        ),
        case("forty-nine", vec![(7, 7); 7], AnySuit, Single, true, once),
        case(
            "lower-48",
            vec![(5, 5); 8],
            Alternating,
            Single,
            true,
            Waste(1, Limited(1)),
        ),
        case("midshipman", vec![(4, 2); 9], OtherSuit, Single, true, once),
        case(
            "unlimited",
            vec![(7, 1); 7],
            Suit,
            Run(Suit),
            false,
            Waste(1, Unlimited),
        ),
        case(
            "single-interchange",
            vec![(5, 1); 5],
            Suit,
            Run(Suit),
            false,
            Waste(1, Unlimited),
        ),
        case(
            "elba",
            vec![(5, 1); 10],
            Alternating,
            alternating,
            false,
            Rows(5, 4),
        ),
        case("robie", vec![(0, 0); 10], Suit, Single, true, once),
        case("fortunes-favor", vec![(1, 1); 12], Suit, Single, true, once),
        case("preference", vec![(1, 1); 8], Suit, Single, true, once),
        case("stages", vec![(1, 1); 12], Suit, Run(Suit), true, once),
        case("courtyard", vec![(1, 1); 12], Suit, Single, true, once),
        case("dimes", vec![(1, 1); 8], Suit, Single, true, once),
        case(
            "fours-up",
            vec![(1, 1); 6],
            AnySuit,
            Run(AnySuit),
            true,
            once,
        ),
        case(
            "threes-company",
            vec![(1, 1); 8],
            Suit,
            Run(Suit),
            true,
            once,
        ),
        case(
            "eights-down",
            vec![(1, 1); 6],
            UpInSuit,
            Run(UpInSuit),
            true,
            Waste(1, Limited(1)),
        ),
        case("cast-out-nines", vec![(1, 1); 7], Suit, Single, true, once),
        case("parliament", vec![(1, 1); 8], AnySuit, Single, false, once),
        case(
            "rows-of-four",
            vec![(4, 4); 8],
            AnySuit,
            Single,
            false,
            Waste(1, Limited(2)),
        ),
        case(
            "lady-palk",
            vec![(4, 4); 8],
            AnySuit,
            Run(AnySuit),
            false,
            once,
        ),
        case("corona", vec![(3, 3); 12], Suit, Single, true, once),
        case("quadrangle", vec![(3, 3); 12], Suit, Single, true, once),
        // Added in #1017.
        case(
            "big-courtyard",
            vec![(1, 1); 12],
            Suit,
            Run(Suit),
            true,
            once,
        ),
        case(
            "big-streets",
            vec![(4, 4); 12],
            Alternating,
            Single,
            true,
            once,
        ),
        case("delivery", vec![(3, 3); 12], Suit, Single, true, once),
        case("express", vec![(3, 3); 14], Suit, Single, true, once),
        case(
            "foothold",
            vec![(5, 5); 8],
            EitherWayAlternating,
            Single,
            true,
            once,
        ),
        case(
            "kilowatt",
            vec![(1, 1); 12],
            Suit,
            Single,
            true,
            TwoWastes(14),
        ),
        case(
            "the-spark",
            vec![(1, 1); 12],
            UpInSuit,
            Single,
            true,
            TwoWastes(16),
        ),
        case("mumbai", vec![(3, 2); 13], OtherSuit, Single, true, once),
        case(
            "napoleons-exile",
            vec![(4, 4); 10],
            AnySuit,
            Single,
            true,
            once,
        ),
        case(
            "number-twelve",
            vec![(4, 2); 12],
            Alternating,
            alternating,
            true,
            once,
        ),
        case(
            "octagon",
            vec![(5, 5); 4],
            Suit,
            Single,
            true,
            Waste(1, Limited(3)),
        ),
        case("pluto", vec![(1, 1); 12], Suit, Single, true, once),
        case(
            "triple-line",
            vec![(3, 3); 12],
            Alternating,
            alternating,
            true,
            Waste(1, Limited(1)),
        ),
        case(
            "triple-rail",
            vec![(1, 1); 9],
            AnySuit,
            Run(AnySuit),
            true,
            once,
        ),
        case(
            "twin-queens",
            vec![(1, 1); 8],
            Suit,
            Single,
            true,
            Waste(1, Limited(1)),
        ),
        case(
            "wheatsheaf",
            vec![(1, 1); 8],
            EitherWayInSuit,
            Single,
            true,
            once,
        ),
        case(
            "rueil",
            vec![(5, 5); 12],
            Suit,
            Run(Suit),
            true,
            Waste(1, Limited(1)),
        ),
        case(
            "crossroads",
            vec![(7, 1); 7],
            Alternating,
            Single,
            true,
            once,
        ),
        case("soother", vec![(5, 5); 9], AnySuit, Single, false, once),
        case(
            "cornelius",
            vec![(4, 4); 10],
            Suit,
            Loose,
            false,
            Waste(1, Limited(1)),
        ),
        case(
            "qc",
            vec![(4, 4); 6],
            Suit,
            Single,
            true,
            Waste(1, Limited(1)),
        ),
    ]
}

fn zones(game: &RuleGame, role: ZoneRole) -> Vec<ZoneId> {
    game.spec().zones_of(role)
}

fn cards_in(game: &RuleGame, role: ZoneRole) -> usize {
    zones(game, role).iter().map(|&z| game.zone(z).len()).sum()
}

#[test]
fn openings_match_the_written_rules() {
    for case in cases() {
        let game = start(case.id, 3);
        let columns = zones(&game, ZoneRole::Tableau);
        assert_eq!(columns.len(), case.columns.len(), "{}", case.id);
        for (&column, &(height, open)) in columns.iter().zip(&case.columns) {
            let cards = game.zone(column);
            assert_eq!(cards.len(), height, "{}", case.id);
            for (i, card) in cards.iter().enumerate() {
                let up = match case.id {
                    // Hidden and open cards take turns.
                    "athena" | "unlimited" | "legion" | "single-interchange" | "cleopatra"
                    | "crossroads" => (height - i) % 2 == 1,
                    _ => i + open >= height,
                };
                assert_eq!(card.face_up, up, "{}: card {i} of {height}", case.id);
            }
        }
        let homes: Vec<_> = zones(&game, ZoneRole::Foundation)
            .iter()
            .map(|&z| game.zone(z).len())
            .collect();
        let decks = usize::from(game.spec().decks);
        assert_eq!(homes.len(), 4 * decks, "{}", case.id);
        let dealt_home = match case.id {
            "lanes" => 4,
            "agnes-sorel" | "quadrangle" => 1,
            "fortunes-favor" | "preference" => 4,
            "san-juan-hill" | "red-and-black" | "fours-up" | "threes-company" | "eights-down"
            | "parliament" | "kilowatt" | "octagon" => 8,
            _ => 0,
        };
        assert_eq!(homes.iter().sum::<usize>(), dealt_home, "{}", case.id);
        let reserve = match case.id {
            "mamy-susan" => 5,
            _ => 0,
        };
        assert_eq!(cards_in(&game, ZoneRole::Reserve), reserve, "{}", case.id);
        let cells = cards_in(&game, ZoneRole::Cell);
        let table = cells + reserve + case.columns.iter().map(|c| c.0).sum::<usize>();
        assert_eq!(
            cards_in(&game, ZoneRole::Stock),
            52 * decks - table - dealt_home,
            "{}",
            case.id
        );
    }
}

/// Whether the top `count` cards may leave a column together.
fn moves_together(group: Group, cards: &[CardState], wraps: bool) -> bool {
    cards.iter().all(|c| c.face_up)
        && match group {
            Group::Loose => true,
            Group::Single => cards.len() == 1,
            Group::Run(build) => cards
                .windows(2)
                .all(|pair| build.fits(pair[1].card, pair[0].card, wraps)),
        }
}

fn check_columns(case: &Case, game: &RuleGame) -> (usize, usize) {
    let wraps = case.id == "agnes-sorel";
    let columns = zones(game, ZoneRole::Tableau);
    let mut seen = (0, 0);
    for &from in &columns {
        for &to in columns.iter().filter(|&&to| to != from) {
            for count in 1..=game.zone(from).len() {
                let cards = game.zone(from);
                let moving = &cards[cards.len() - count..];
                let lands = match game.zone(to).last() {
                    Some(top) => case.build.fits(moving[0].card, top.card, wraps),
                    // Gaps in these two take cards from the waste only.
                    None if matches!(case.id, "parliament" | "rows-of-four") => false,
                    None => case.any_vacancy || moving[0].card.rank.value() == 13,
                };
                let expected = lands && moves_together(case.group, moving, wraps);
                let action = Action::Move {
                    from,
                    to,
                    count: count as u8,
                };
                assert_eq!(
                    game.can_apply(action),
                    expected,
                    "{}: {count} cards {from:?} to {to:?}",
                    case.id
                );
                if expected {
                    seen.0 += 1;
                    seen.1 += usize::from(count > 1);
                }
            }
        }
    }
    seen
}

#[test]
fn column_moves_follow_the_written_rules_during_play() {
    for case in cases() {
        let (mut singles, mut runs) = (0, 0);
        // Runs are rare on few columns built in suit.
        let deals = match case.id {
            "single-interchange" | "threes-company" | "eights-down" => 80,
            _ => 12,
        };
        for seed in 0..deals {
            let mut game = start(case.id, seed);
            let mut save = SaveGame::new(game.deal_id());
            let opening = game.clone();
            let total = 52 * usize::from(game.spec().decks);
            let mut pick: u64 = seed + 1;
            for _ in 0..60 {
                let seen = check_columns(&case, &game);
                singles += seen.0;
                runs += seen.1;
                let actions = game.legal_actions();
                if actions.is_empty() || game.outcome() != solgame_core::engine::Outcome::Playing {
                    break;
                }
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let action = actions[(pick >> 33) as usize % actions.len()];
                game.apply(action).unwrap();
                save.actions.push(action);
                let cards: usize = game.view().zones.iter().map(|z| z.cards.len()).sum();
                assert_eq!(cards, total, "{}", case.id);
            }
            let restored = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(restored.replay().unwrap(), game, "{}", case.id);
            while game.undo() {}
            assert_eq!(game.view(), opening.view(), "{}", case.id);
        }
        assert!(singles > 0, "{} never moved a card", case.id);
        assert!(
            (runs > 0) == (case.group != Group::Single),
            "{}: {runs} group moves",
            case.id
        );
    }
}

#[test]
fn stocks_deal_and_recycle_as_written() {
    for case in cases() {
        let mut game = start(case.id, 1);
        let mut stock = cards_in(&game, ZoneRole::Stock);
        match case.stock {
            Stock::None => {
                assert!(!game.can_apply(Action::Draw) && !game.can_apply(Action::DealRow));
                assert!(zones(&game, ZoneRole::Stock).is_empty());
            }
            Stock::Rows(full, last) => {
                let columns = zones(&game, ZoneRole::Tableau);
                for size in [columns.len()]
                    .repeat(full)
                    .into_iter()
                    .chain((last > 0).then_some(last))
                {
                    game.apply(Action::DealRow).unwrap();
                    stock -= size;
                    assert_eq!(cards_in(&game, ZoneRole::Stock), stock, "{}", case.id);
                }
                assert_eq!(stock, 0, "{}", case.id);
                assert!(!game.can_apply(Action::DealRow) && !game.can_apply(Action::Draw));
            }
            Stock::ThreeWastes(ends) => {
                let wastes = zones(&game, ZoneRole::Waste);
                for round in 1..=ends[0] {
                    game.apply(Action::DealRow).unwrap();
                    for (&waste, &end) in wastes.iter().zip(&ends) {
                        assert_eq!(game.zone(waste).len(), round.min(end));
                        assert!(game.zone(waste).last().unwrap().face_up);
                    }
                }
                assert!(!game.can_apply(Action::DealRow));
            }
            Stock::TwoWastes(deals) => {
                let wastes = zones(&game, ZoneRole::Waste);
                assert_eq!(wastes.len(), 2);
                for deal in 1..=deals {
                    game.apply(Action::DealRow).unwrap();
                    let left = stock.saturating_sub(6 * deal);
                    assert_eq!(cards_in(&game, ZoneRole::Stock), left, "{}", case.id);
                    let piles = wastes.iter().map(|&waste| game.zone(waste).len());
                    assert_eq!(piles.sum::<usize>(), stock - left, "{}", case.id);
                    if left > 0 {
                        assert!(wastes.iter().all(|&w| game.zone(w).len() == 3 * deal));
                    }
                }
                assert_eq!(cards_in(&game, ZoneRole::Stock), 0, "{}", case.id);
                assert!(!game.can_apply(Action::DealRow));
            }
            Stock::Waste(draw, redeals) => {
                let passes = match redeals {
                    Redeals::Limited(n) => usize::from(n) + 1,
                    Redeals::Unlimited => 5,
                    Redeals::OneFewerEachPass | Redeals::OneMoreEachPass => {
                        unreachable!("in canfield_relatives.rs and column_heads.rs")
                    }
                };
                for pass in 0..passes {
                    for _ in 0..stock.div_ceil(draw.into()) {
                        game.apply(Action::Draw).unwrap();
                    }
                    assert_eq!(cards_in(&game, ZoneRole::Stock), 0, "{}", case.id);
                    let again = pass + 1 < passes || redeals == Redeals::Unlimited;
                    assert_eq!(game.can_apply(Action::Draw), again, "{}", case.id);
                    if again {
                        let events = game.apply(Action::Draw).unwrap();
                        assert!(events.contains(&Event::StockRecycled));
                    }
                }
            }
        }
    }
}

#[test]
fn whitehorse_fills_gaps_from_the_waste_and_then_the_stock() {
    let (mut from_waste, mut from_stock) = (false, false);
    for seed in 0..64 {
        let game = start("whitehorse", seed);
        let waste = zones(&game, ZoneRole::Waste)[0];
        let stock = zones(&game, ZoneRole::Stock)[0];
        for drawn in [false, true] {
            let mut game = game.clone();
            if drawn {
                game.apply(Action::Draw).unwrap();
            }
            let supply = if drawn { waste } else { stock };
            let next = game.zone(supply).last().unwrap().instance;
            let columns = zones(&game, ZoneRole::Tableau);
            let action = game.legal_actions().into_iter().find(
                |action| matches!(action, Action::Move { from, .. } if columns.contains(from)),
            );
            let Some(action @ Action::Move { from, .. }) = action else {
                continue;
            };
            game.apply(action).unwrap();
            let filled = game.zone(from);
            assert_eq!((filled.len(), filled[0].instance), (1, next));
            assert!(filled[0].face_up);
            *(if drawn {
                &mut from_waste
            } else {
                &mut from_stock
            }) = true;
        }
    }
    assert!(from_waste && from_stock);
}

#[test]
fn agnes_sorel_starts_every_home_on_the_dealt_rank_and_wraps() {
    let mut wrapped = false;
    let mut started = false;
    for seed in 0..64 {
        let mut game = start("agnes-sorel", seed);
        let homes = zones(&game, ZoneRole::Foundation);
        let base = homes
            .iter()
            .find_map(|&z| game.zone(z).first())
            .unwrap()
            .card
            .rank;
        loop {
            let home = game
                .legal_actions()
                .into_iter()
                .find(|a| matches!(a, Action::Move { to, .. } if homes.contains(to)));
            let Some(action) = home.or(game.can_apply(Action::DealRow).then_some(Action::DealRow))
            else {
                break;
            };
            game.apply(action).unwrap();
        }
        for pile in homes.iter().map(|&z| game.zone(z)) {
            for (i, card) in pile.iter().enumerate() {
                let rank = (usize::from(base.value()) - 1 + i) % 13 + 1;
                assert_eq!(usize::from(card.card.rank.value()), rank);
                assert_eq!(card.card.suit, pile[0].card.suit);
                wrapped |= i > 0 && rank == 1;
            }
        }
        started |= homes.iter().filter(|&&z| !game.zone(z).is_empty()).count() > 1;
    }
    assert!(started && wrapped);
}

#[test]
fn batsford_again_keeps_three_kings() {
    let game = start("batsford-again", 0);
    let reserve = zones(&game, ZoneRole::Reserve);
    assert_eq!(reserve.len(), 1);
    assert_eq!(game.spec().zones[reserve[0].index()].capacity, Some(3));
    let mut stored = false;
    for seed in 0..32 {
        let mut game = start("batsford-again", seed);
        while game.can_apply(Action::Draw) && cards_in(&game, ZoneRole::Stock) > 0 {
            game.apply(Action::Draw).unwrap();
            let waste = zones(&game, ZoneRole::Waste)[0];
            let card = game.zone(waste).last().unwrap().card;
            let park = Action::Move {
                from: waste,
                to: reserve[0],
                count: 1,
            };
            let room = game.zone(reserve[0]).len() < 3;
            assert_eq!(game.can_apply(park), room && card.rank.value() == 13);
            if game.can_apply(park) {
                game.apply(park).unwrap();
                stored = true;
                if cards_in(&game, ZoneRole::Stock) == 0 {
                    break;
                }
            }
        }
    }
    assert!(stored);
}

#[test]
fn red_and_black_builds_its_homes_in_alternating_colours() {
    let (mut same_suit, mut other_suit) = (false, false);
    for seed in 0..32 {
        let mut game = start("red-and-black", seed);
        let homes = zones(&game, ZoneRole::Foundation);
        assert!(homes
            .iter()
            .all(|&home| game.zone(home)[0].card.rank.value() == 1));
        loop {
            let waste = zones(&game, ZoneRole::Waste)[0];
            let sources = zones(&game, ZoneRole::Tableau).into_iter().chain([waste]);
            let mut next = None;
            for from in sources {
                let Some(card) = game.zone(from).last().map(|card| card.card) else {
                    continue;
                };
                for &to in &homes {
                    let top = game.zone(to).last().unwrap().card;
                    let fits = Build::Alternating.fits(top, card, false);
                    let action = Action::Move { from, to, count: 1 };
                    assert_eq!(game.can_apply(action), fits);
                    if fits {
                        same_suit |= game.zone(to)[0].card.suit == card.suit;
                        other_suit |= game.zone(to)[0].card.suit != card.suit;
                        next = Some(action);
                    }
                }
            }
            let next = next.unwrap_or(Action::Draw);
            if !game.can_apply(next) {
                break;
            }
            game.apply(next).unwrap();
        }
    }
    assert!(same_suit && other_suit);
}

#[test]
fn mamy_susan_opens_one_reserve_card_after_another() {
    let mut taken = 0;
    for seed in 0..32 {
        let mut game = start("mamy-susan", seed);
        let reserve = zones(&game, ZoneRole::Reserve)[0];
        while let Some(action) = game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::Move { from, .. } if *from == reserve))
        {
            game.apply(action).unwrap();
            taken += 1;
            let cards = game.zone(reserve);
            let open = cards.iter().filter(|card| card.face_up).count();
            assert_eq!(open, usize::from(!cards.is_empty()));
            assert!(cards.last().is_none_or(|card| card.face_up));
        }
        for from in zones(&game, ZoneRole::Tableau) {
            assert!(!game.can_apply(Action::Move {
                from,
                to: reserve,
                count: 1
            }));
        }
    }
    assert!(taken > 0);
}

/// Tries every card on every home, plays the first that fits and draws otherwise.
/// Returns the homes when the stock is out and nothing fits.
fn send_home(id: &str, seed: u64, fits: impl Fn(usize, Option<Card>, Card) -> bool) -> RuleGame {
    let mut game = start(id, seed);
    let homes = zones(&game, ZoneRole::Foundation);
    loop {
        let mut next = None;
        for role in [ZoneRole::Tableau, ZoneRole::Waste] {
            for from in zones(&game, role) {
                let Some(card) = game.zone(from).last().map(|card| card.card) else {
                    continue;
                };
                for (i, &to) in homes.iter().enumerate() {
                    let pile = game.zone(to);
                    let expected =
                        pile.len() < 13 && fits(i, pile.last().map(|card| card.card), card);
                    let action = Action::Move { from, to, count: 1 };
                    assert_eq!(game.can_apply(action), expected, "{id}: {card:?} to {i}");
                    if expected {
                        next.get_or_insert(action);
                    }
                }
            }
        }
        let next = next.unwrap_or(Action::Draw);
        if !game.can_apply(next) {
            return game;
        }
        game.apply(next).unwrap();
    }
}

#[test]
fn shifted_homes_start_on_their_rank_and_pass_the_king() {
    for (id, base, down) in [
        ("dimes", 10, false),
        ("fours-up", 4, false),
        ("jacks-in-the-box", 11, false),
        ("threes-company", 3, false),
        ("eights-down", 8, true),
        ("cast-out-nines", 9, false),
    ] {
        let mut wrapped = false;
        for seed in 0..64 {
            let game = send_home(id, seed, |_, top, card| match top {
                None => card.rank.value() == base,
                Some(top) => {
                    let (low, high) = if down { (card, top) } else { (top, card) };
                    card.suit == top.suit && low.rank.value() % 13 + 1 == high.rank.value()
                }
            });
            wrapped |= zones(&game, ZoneRole::Foundation).iter().any(|&home| {
                let ranks: Vec<_> = game
                    .zone(home)
                    .iter()
                    .map(|c| c.card.rank.value())
                    .collect();
                ranks.contains(&1) && ranks.contains(&13)
            });
        }
        // The others are eight or more cards away from the King, too far for this simple play.
        assert!(wrapped || base < 9, "{id} never passed the King");
    }
}

#[test]
fn quadrangle_starts_every_home_on_the_dealt_rank() {
    let mut started = 0;
    for seed in 0..32 {
        let opening = start("quadrangle", seed);
        let base = zones(&opening, ZoneRole::Foundation)
            .into_iter()
            .find_map(|home| opening.zone(home).first())
            .unwrap()
            .card
            .rank
            .value();
        let game = send_home("quadrangle", seed, |_, top, card| match top {
            None => card.rank.value() == base,
            Some(top) => card.suit == top.suit && card.rank.value() == top.rank.value() % 13 + 1,
        });
        for home in zones(&game, ZoneRole::Foundation) {
            if let Some(first) = game.zone(home).first() {
                assert_eq!(first.card.rank.value(), base);
                started += 1;
            }
        }
    }
    assert!(started > 32);
}

#[test]
fn penta_builds_one_half_up_and_the_other_down() {
    let next = |low: Card, high: Card| low.rank.value() % 13 + 1 == high.rank.value();
    let mut built = [false; 2];
    for seed in 0..32 {
        let game = send_home("penta", seed, |home, top, card| match top {
            None => card.rank.value() == 5,
            Some(top) if home < 4 => next(top, card),
            Some(top) => next(card, top),
        });
        for (i, &home) in zones(&game, ZoneRole::Foundation).iter().enumerate() {
            built[i / 4] |= game.zone(home).len() > 1;
        }
        let game = start("penta", seed);
        let columns = zones(&game, ZoneRole::Tableau);
        assert_eq!(columns.len(), 6);
        for &from in &columns {
            for (i, &to) in columns.iter().enumerate().filter(|&(_, &to)| to != from) {
                let [card, top] = [from, to].map(|column| game.zone(column)[0].card);
                let fits = if i < 3 {
                    next(card, top)
                } else {
                    next(top, card)
                };
                assert_eq!(game.can_apply(Action::Move { from, to, count: 1 }), fits);
            }
        }
    }
    assert_eq!(built, [true; 2]);
}

#[test]
fn jacks_in_the_box_parks_single_cards_in_four_cells() {
    let mut game = start("jacks-in-the-box", 1);
    let cells = zones(&game, ZoneRole::Cell);
    let columns = zones(&game, ZoneRole::Tableau);
    assert_eq!((cells.len(), columns.len()), (4, 6));
    assert_eq!(cards_in(&game, ZoneRole::Stock), 90);
    for (&from, &to) in columns.iter().zip(&cells) {
        game.apply(Action::Move { from, to, count: 1 }).unwrap();
        let next = Action::Move {
            from: columns[5],
            to,
            count: 1,
        };
        assert!(!game.can_apply(next), "a cell holds one card");
    }
    for &from in &cells {
        // Any card may start one of the vacant columns.
        assert!(game.can_apply(Action::Move {
            from,
            to: columns[0],
            count: 1
        }));
    }
}

#[test]
fn gaps_in_parliament_and_rows_of_four_wait_for_the_waste() {
    let mut filled = 0;
    for (id, seed) in ["parliament", "rows-of-four"]
        .into_iter()
        .flat_map(|id| (0..40).map(move |seed| (id, seed)))
    {
        let mut game = start(id, seed);
        let columns = zones(&game, ZoneRole::Tableau);
        let waste = zones(&game, ZoneRole::Waste)[0];
        for _ in 0..200 {
            let gap = columns.iter().find(|&&column| game.zone(column).is_empty());
            if let (Some(&to), Some(_)) = (gap, game.zone(waste).last()) {
                game.apply(Action::Move {
                    from: waste,
                    to,
                    count: 1,
                })
                .unwrap();
                filled += 1;
                break;
            }
            let leave = game.legal_actions().into_iter().find(
                |action| matches!(action, Action::Move { from, .. } if columns.contains(from) && game.zone(*from).len() == 1),
            );
            let action = leave.unwrap_or(Action::Draw);
            if !game.can_apply(action) {
                break;
            }
            game.apply(action).unwrap();
        }
    }
    assert!(filled > 0);
}

#[test]
fn self_filling_columns_stay_occupied_until_the_supply_runs_out() {
    for id in [
        "fortunes-favor",
        "preference",
        "courtyard",
        "corona",
        "quadrangle",
        "big-courtyard",
        "triple-line",
        "twin-queens",
        "wheatsheaf",
        "qc",
    ] {
        let mut gaps = 0;
        for seed in 0..12 {
            let mut game = start(id, seed);
            let mut pick = seed + 1;
            for _ in 0..400 {
                let supply = cards_in(&game, ZoneRole::Waste) + cards_in(&game, ZoneRole::Stock);
                let empty = zones(&game, ZoneRole::Tableau)
                    .iter()
                    .filter(|&&column| game.zone(column).is_empty())
                    .count();
                assert!(empty == 0 || supply == 0, "{id}: a gap was left open");
                gaps += empty;
                let actions = game.legal_actions();
                if actions.is_empty() || game.outcome() != solgame_core::engine::Outcome::Playing {
                    break;
                }
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                game.apply(actions[(pick >> 33) as usize % actions.len()])
                    .unwrap();
            }
        }
        // The easy ones must also reach the stage where columns can stay empty.
        assert!(
            gaps > 0 || !matches!(id, "fortunes-favor" | "preference"),
            "{id}"
        );
    }
}

/// Turn cards and send home whatever fits, and return the foundations.
fn homes_after_play(id: &str, seed: u64) -> Vec<Vec<Card>> {
    let mut game = start(id, seed);
    let homes = zones(&game, ZoneRole::Foundation);
    for _ in 0..600 {
        let home = game
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::Move { to, .. } if homes.contains(to)));
        let supply = [Action::DealRow, Action::Draw];
        let next = home.or(supply.into_iter().find(|&action| game.can_apply(action)));
        let Some(action) = next else { break };
        game.apply(action).unwrap();
    }
    let cards = |&home: &ZoneId| game.zone(home).iter().map(|c| c.card).collect();
    homes.iter().map(cards).collect()
}

#[test]
fn homes_of_the_second_round_start_and_step_as_written() {
    // First rank, step, and how many homes go the other way from King down.
    for (id, first, up, down_homes) in [
        ("kilowatt", 13, true, 0),
        ("the-spark", 13, false, 0),
        ("pluto", 2, true, 0),
        ("twin-queens", 13, true, 0),
        ("wheatsheaf", 1, true, 4),
        ("octagon", 1, true, 0),
    ] {
        let mut longest = [0; 2];
        for seed in 0..20 {
            let homes = homes_after_play(id, seed);
            for (i, pile) in homes.iter().enumerate() {
                let turned = i >= homes.len() - down_homes;
                let (first, up) = if turned { (13, false) } else { (first, up) };
                for (step, card) in pile.iter().enumerate() {
                    let rank = if up {
                        (first - 1 + step) % 13 + 1
                    } else {
                        first - step
                    };
                    assert_eq!(usize::from(card.rank.value()), rank, "{id}");
                    assert_eq!(card.suit, pile[0].suit, "{id}");
                }
                let longest = &mut longest[usize::from(turned)];
                *longest = pile.len().max(*longest);
            }
        }
        assert!(longest[0] > 1, "{id}");
        assert_eq!(longest[1] > 1, down_homes > 0, "{id}");
    }
}

#[test]
fn squadron_cells_start_full_and_soothers_cell_holds_eight() {
    let game = start("squadron", 1);
    let cells = zones(&game, ZoneRole::Cell);
    assert_eq!(cells.len(), 3);
    assert!(cells.iter().all(|&cell| game.zone(cell).len() == 1));
    let into_cell = |a: &Action| matches!(a, Action::Move { to, .. } if cells.contains(to));
    assert!(!game.legal_actions().iter().any(into_cell));

    let mut game = start("soother", 1);
    let cell = zones(&game, ZoneRole::Cell)[0];
    let waste = zones(&game, ZoneRole::Waste)[0];
    let park = Action::Move {
        from: waste,
        to: cell,
        count: 1,
    };
    let mut parked = Vec::new();
    for _ in 0..8 {
        game.apply(Action::Draw).unwrap();
        parked.push(game.zone(waste).last().unwrap().card);
        game.apply(park).unwrap();
    }
    game.apply(Action::Draw).unwrap();
    assert!(!game.can_apply(park), "the cell holds eight cards");
    let held: Vec<_> = game.zone(cell).iter().map(|c| c.card).collect();
    assert_eq!(held, parked);
    for action in game.legal_actions() {
        if let Action::Move { from, count, .. } = action {
            assert!(from != cell || count == 1, "only the top card leaves");
        }
    }
}
