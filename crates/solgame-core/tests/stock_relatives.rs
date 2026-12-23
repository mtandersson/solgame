//! Openings, building rules and stocks of the Klondike relatives added in #868
//! and the Forty Thieves relatives added in #871,
//! checked against rules written out here rather than against the specs.
use solgame_core::engine::{
    registry, save::SaveGame, Action, CardState, Event, Game as _, Redeals, RuleGame, ZoneId,
    ZoneRole,
};
use solgame_core::Card;

#[derive(Clone, Copy, PartialEq)]
enum Build {
    Alternating,
    Colour,
    Suit,
    OtherSuit,
    AnySuit,
}

impl Build {
    fn fits(self, upper: Card, lower: Card, wraps: bool) -> bool {
        let (red, suit) = (
            upper.suit.is_red() == lower.suit.is_red(),
            upper.suit == lower.suit,
        );
        let (u, l) = (upper.rank.value(), lower.rank.value());
        (u + 1 == l || wraps && u == 13 && l == 1)
            && match self {
                Self::Alternating => !red,
                Self::Colour => red,
                Self::Suit => suit,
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
    ]
}

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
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
                    "athena" | "unlimited" | "single-interchange" | "cleopatra" => {
                        (height - i) % 2 == 1
                    }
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
            "agnes-sorel" => 1,
            "san-juan-hill" | "red-and-black" => 8,
            _ => 0,
        };
        assert_eq!(homes.iter().sum::<usize>(), dealt_home, "{}", case.id);
        let reserve = match case.id {
            "mamy-susan" => 5,
            _ => 0,
        };
        assert_eq!(cards_in(&game, ZoneRole::Reserve), reserve, "{}", case.id);
        let table = reserve + case.columns.iter().map(|c| c.0).sum::<usize>();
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
        // Runs are rare on five columns built in suit.
        let deals = if case.id == "single-interchange" {
            80
        } else {
            12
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
            Stock::Waste(draw, redeals) => {
                let passes = match redeals {
                    Redeals::Limited(n) => usize::from(n) + 1,
                    Redeals::Unlimited => 5,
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
fn irmgard_alone_takes_cards_back_from_the_foundations() {
    for case in cases() {
        let takes_back = registry::lookup_str(case.id)
            .unwrap()
            .spec()
            .rules
            .iter()
            .any(|rule| rule.from == ZoneRole::Foundation);
        assert_eq!(takes_back, case.id == "irmgard", "{}", case.id);
    }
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
