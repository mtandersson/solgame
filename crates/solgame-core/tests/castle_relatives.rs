//! Openings and rules of the castle, Baker's Dozen and King Albert relatives
//! added in #875, checked against rules written out here rather than against the specs.
use solgame_core::engine::{
    registry, save::SaveGame, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::Card;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Build {
    Alternating,
    AnySuit,
    /// Up or down in suit.
    BothWays,
    /// The same, with King and Ace as neighbours.
    BothWaysRound,
}

impl Build {
    fn fits(self, card: Card, onto: Card) -> bool {
        let (c, o) = (card.rank.value(), onto.rank.value());
        match self {
            Self::Alternating => c + 1 == o && card.suit.is_red() != onto.suit.is_red(),
            Self::AnySuit => c + 1 == o,
            Self::BothWays => card.suit == onto.suit && c.abs_diff(o) == 1,
            Self::BothWaysRound => card.suit == onto.suit && matches!(c.abs_diff(o), 1 | 12),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Gap {
    Any,
    Kings,
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Carry {
    Single,
    /// As many as the empty cells and columns could carry one by one.
    Helped,
    Run,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Home {
    Aces,
    /// The first card home sets the first rank.
    Chosen,
    /// Four homes up from the Ace and four down from the King.
    BothEnds,
    /// Eight homes to the Queen and one for the Kings.
    KingsApart,
}

struct Case {
    id: &'static str,
    heights: Vec<usize>,
    /// Cells, and how many of them start with a card.
    cells: (usize, usize),
    reserves: usize,
    /// Cards that the deal puts home; `None` when the deck decides.
    dealt: Option<usize>,
    build: Build,
    gap: Gap,
    carry: Carry,
    home: Home,
}

fn cases() -> Vec<Case> {
    use Build::*;
    use Carry::*;
    use Gap::*;
    let case = |id, heights: &[(usize, usize)], build, gap, carry| Case {
        id,
        heights: heights
            .iter()
            .flat_map(|&(n, height)| vec![height; n])
            .collect(),
        cells: (0, 0),
        reserves: 0,
        dealt: Some(0),
        build,
        gap,
        carry,
        home: Home::Aces,
    };
    let castle = [(4, 7), (4, 6)];
    let ten = [(2, 6), (8, 5)];
    let stairs: Vec<_> = (1..=9).map(|height| (1, height)).collect();
    vec![
        Case {
            cells: (2, 2),
            ..case("bastion", &[(10, 5)], BothWays, Any, Helped)
        },
        Case {
            home: Home::Chosen,
            ..case("selective-castle", &castle, AnySuit, Any, Helped)
        },
        case("penelopes-web", &castle, AnySuit, Kings, Single),
        Case {
            cells: (2, 0),
            ..case("private-lane", &castle, AnySuit, Any, Helped)
        },
        Case {
            home: Home::Chosen,
            ..case("lasker", &ten, BothWaysRound, Any, Run)
        },
        Case {
            dealt: None,
            ..case("exiled-kings", &[], AnySuit, Kings, Single)
        },
        Case {
            reserves: 12,
            ..case("beleaguered-fortress", &[(8, 5)], BothWays, Any, Helped)
        },
        case("canister", &castle, AnySuit, Any, Run),
        case("american-canister", &castle, Alternating, Any, Run),
        case("british-canister", &castle, Alternating, Kings, Single),
        Case {
            dealt: Some(4),
            ..case("stewart", &[(12, 4)], Alternating, Any, Helped)
        },
        Case {
            dealt: Some(2),
            ..case("good-measure", &[(10, 5)], AnySuit, Nothing, Single)
        },
        case("spanish", &[(13, 4)], AnySuit, Any, Helped),
        case("vineyard", &ten, Alternating, Any, Helped),
        Case {
            cells: (2, 2),
            ..case("winery", &[(10, 5)], Alternating, Any, Helped)
        },
        Case {
            reserves: 7,
            ..case("queen-victoria", &stairs, Alternating, Any, Run)
        },
        Case {
            cells: (7, 7),
            ..case("muse", &stairs, Alternating, Any, Run)
        },
        Case {
            reserves: 14,
            home: Home::KingsApart,
            ..case("big-bertha", &[(15, 6)], Alternating, Any, Run)
        },
        Case {
            cells: (2, 2),
            reserves: 14,
            ..case("trevi-garden", &[(6, 6)], Alternating, Any, Run)
        },
        Case {
            dealt: Some(4),
            home: Home::BothEnds,
            ..case("bisley", &[(4, 3), (9, 4)], BothWays, Nothing, Single)
        },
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
        for seed in 0..20 {
            let game = start(case.id, seed);
            let columns = zones(&game, ZoneRole::Tableau);
            let heights: Vec<_> = columns.iter().map(|&z| game.zone(z).len()).collect();
            let dealt = cards_in(&game, ZoneRole::Foundation);
            match case.dealt {
                Some(home) => {
                    assert_eq!(heights, case.heights, "{}", case.id);
                    assert_eq!(dealt, home, "{}", case.id);
                }
                // Every card has a seat in turn, also those that go home instead.
                None => {
                    assert_eq!(columns.len(), 8);
                    assert!(dealt >= 4 && heights.iter().all(|&height| height <= 6));
                    assert_eq!(heights.iter().sum::<usize>() + dealt, 52);
                }
            }
            let cells = zones(&game, ZoneRole::Cell).len();
            assert_eq!(
                (cells, cards_in(&game, ZoneRole::Cell)),
                case.cells,
                "{}",
                case.id
            );
            let reserves = zones(&game, ZoneRole::Reserve);
            assert_eq!(reserves.len(), case.reserves, "{}", case.id);
            assert!(reserves.iter().all(|&zone| game.zone(zone).len() == 1));
            assert!(zones(&game, ZoneRole::Stock).is_empty());
            for &column in &columns {
                for (i, card) in game.zone(column).iter().enumerate() {
                    let up = !matches!(case.id, "stewart" | "trevi-garden") || i % 2 == 1;
                    assert_eq!(card.face_up, up, "{}", case.id);
                }
            }
            if case.id == "good-measure" {
                for &column in &columns {
                    let kings: Vec<_> = game
                        .zone(column)
                        .iter()
                        .map(|card| card.card.rank.value() == 13)
                        .collect();
                    assert!(kings.is_sorted_by(|a, b| a >= b), "Kings lie at the bottom");
                }
            }
        }
    }
}

impl Case {
    fn goes_home(&self, game: &RuleGame, home: usize, card: Card) -> bool {
        let homes = zones(game, ZoneRole::Foundation);
        let pile = game.zone(homes[home]);
        let suited = game.spec().zones[homes[home].index()]
            .fixed_suit
            .is_none_or(|suit| suit == card.suit);
        let rank = card.rank.value();
        let kings = self.home == Home::KingsApart && home == 8;
        let down = self.home == Home::BothEnds && home >= 4;
        let Some(top) = pile.last().map(|card| card.card) else {
            let first = match self.home {
                Home::Chosen => homes
                    .iter()
                    .find_map(|&home| game.zone(home).first())
                    .map_or(rank, |card| card.card.rank.value()),
                _ if kings || down => 13,
                _ => 1,
            };
            return suited && rank == first;
        };
        if kings {
            return rank == 13;
        }
        let next = match (down, self.home) {
            (true, _) => top.rank.value().checked_sub(1),
            (_, Home::Chosen) => (pile.len() < 13).then_some(top.rank.value() % 13 + 1),
            // The Kings have a home of their own.
            (_, Home::KingsApart) if top.rank.value() == 12 => None,
            _ => Some(top.rank.value() + 1),
        };
        card.suit == top.suit && next == Some(rank)
    }

    fn carries(&self, game: &RuleGame, to_gap: bool) -> usize {
        let empty = |role| {
            zones(game, role)
                .iter()
                .filter(|&&zone| game.zone(zone).is_empty())
                .count()
        };
        match self.carry {
            Carry::Single => 1,
            Carry::Run => usize::MAX,
            Carry::Helped => {
                (empty(ZoneRole::Cell) + 1) << (empty(ZoneRole::Tableau) - usize::from(to_gap))
            }
        }
    }

    /// Checks every move and returns how many there were: single cards between
    /// columns, runs, home, and out of a cell or the reserve.
    fn check(&self, game: &RuleGame) -> [usize; 4] {
        let mut seen = [0; 4];
        let view = game.view();
        let roles: Vec<_> = game.spec().zones.iter().map(|zone| zone.role).collect();
        let homes = zones(game, ZoneRole::Foundation);
        for (f, &from) in roles.iter().enumerate() {
            for (t, &to) in roles.iter().enumerate().filter(|&(t, _)| t != f) {
                let (source, target) = (view.zones[f].cards, view.zones[t].cards);
                for count in 1..=source.len() {
                    let moving = &source[source.len() - count..];
                    let run = moving.iter().all(|card| card.face_up)
                        && moving
                            .windows(2)
                            .all(|two| self.build.fits(two[1].card, two[0].card));
                    let card = moving[0].card;
                    let expected = match to {
                        _ if from == ZoneRole::Foundation => false,
                        ZoneRole::Tableau => {
                            let lands = match (target.last(), self.gap) {
                                (Some(top), _) => self.build.fits(card, top.card),
                                (None, Gap::Any) => true,
                                (None, Gap::Kings) => card.rank.value() == 13,
                                (None, Gap::Nothing) => false,
                            };
                            lands && run && count <= self.carries(game, target.is_empty())
                        }
                        ZoneRole::Cell => count == 1 && target.is_empty(),
                        ZoneRole::Foundation => {
                            let home = homes.iter().position(|home| home.index() == t).unwrap();
                            count == 1 && self.goes_home(game, home, card)
                        }
                        _ => false,
                    };
                    let action = Action::Move {
                        from: ZoneId(f as u16),
                        to: ZoneId(t as u16),
                        count: count as u8,
                    };
                    // Shuffling a card between two cells changes nothing.
                    if from == ZoneRole::Cell && to == ZoneRole::Cell {
                        continue;
                    }
                    assert_eq!(
                        game.can_apply(action),
                        expected,
                        "{}: {count} from {f} to {t}",
                        self.id
                    );
                    if expected {
                        seen[0] +=
                            usize::from(from == ZoneRole::Tableau && to == from && count == 1);
                        seen[1] += usize::from(count > 1);
                        seen[2] += usize::from(to == ZoneRole::Foundation);
                        seen[3] += usize::from(matches!(from, ZoneRole::Cell | ZoneRole::Reserve));
                    }
                }
            }
        }
        seen
    }
}

#[test]
fn moves_follow_the_written_rules_during_play() {
    for case in cases() {
        let mut seen = [0; 4];
        // Runs in suit need a gap here, so few deals show one.
        let rare = case.build == Build::BothWays && case.carry == Carry::Helped;
        for seed in 0..if rare { 120 } else { 12 } {
            let mut game = start(case.id, seed);
            let mut save = SaveGame::new(game.deal_id());
            let opening = game.clone();
            let homes = zones(&game, ZoneRole::Foundation);
            let mut pick: u64 = seed + 1;
            for _ in 0..80 {
                for (sum, found) in seen.iter_mut().zip(case.check(&game)) {
                    *sum += found;
                }
                let actions = game.legal_actions();
                if actions.is_empty() || game.outcome() != Outcome::Playing {
                    break;
                }
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let home = actions
                    .iter()
                    .find(|action| matches!(action, Action::Move { to, .. } if homes.contains(to)));
                let action = *home.unwrap_or(&actions[(pick >> 33) as usize % actions.len()]);
                game.apply(action).unwrap();
                save.actions.push(action);
            }
            let restored = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(restored.replay().unwrap(), game, "{}", case.id);
            while game.undo() {}
            assert_eq!(game.view(), opening.view(), "{}", case.id);
        }
        let runs = case.carry != Carry::Single;
        let extra = case.cells.0 + case.reserves > 0;
        assert!(seen[0] > 0 && seen[2] > 0, "{} {seen:?}", case.id);
        assert_eq!(
            (seen[1] > 0, seen[3] > 0),
            (runs, extra),
            "{} {seen:?}",
            case.id
        );
    }
}

#[test]
fn bisley_is_won_wherever_the_two_homes_of_a_suit_meet() {
    let mut wins = 0;
    for seed in 0..400 {
        let mut game = start("bisley", seed);
        let homes = zones(&game, ZoneRole::Foundation);
        while let Some(action) = game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::Move { to, .. } if homes.contains(to)))
            .or_else(|| {
                let moves = game.legal_actions();
                (game.move_count() < 200)
                    .then(|| moves.get(seed as usize % moves.len().max(1)).copied())?
            })
        {
            game.apply(action).unwrap();
            if game.outcome() != Outcome::Playing {
                break;
            }
        }
        if cards_in(&game, ZoneRole::Foundation) == 52 {
            assert_eq!(game.outcome(), Outcome::Won);
            wins += usize::from(homes[4..].iter().any(|&home| !game.zone(home).is_empty()));
        }
    }
    assert!(wins > 0);
}
