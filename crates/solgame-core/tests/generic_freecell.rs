//! The FreeCell spec on the generic engine must match the legacy engine: same
//! deals, same legality for every candidate move (including the free-cell run
//! capacity formula), same boards and undo. Cell-to-cell moves are the one
//! deliberate difference for the older profiles and are excluded for those profiles.
use solgame_core::engine::{
    freecell::{bakers, eight_off, freecell, seahaven, BAKERS, EIGHT_OFF},
    Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::freecell::{Game, Move, Pile, Profile};
use solgame_core::Suit;

fn zone(g: &RuleGame, p: Pile) -> ZoneId {
    let s = g.spec();
    match p {
        Pile::Cell(i) => s.zones_of(ZoneRole::Cell)[i],
        Pile::Foundation(suit) => s.zones_of(ZoneRole::Foundation)[suit as usize],
        Pile::Column(i) => s.zones_of(ZoneRole::Tableau)[i],
    }
}

fn to_action(g: &RuleGame, mv: Move) -> Action {
    Action::Move {
        from: zone(g, mv.from),
        count: mv.count as u8,
        to: zone(g, mv.to),
    }
}

fn candidates(legacy: &Game) -> Vec<Move> {
    let mut sources = vec![];
    for c in 0..legacy.columns().len() {
        for count in 1..=legacy.columns()[c].len() {
            sources.push((Pile::Column(c), count));
        }
    }
    for c in 0..legacy.cells().len() {
        sources.push((Pile::Cell(c), 1));
    }
    let mut dests: Vec<_> = (0..legacy.columns().len()).map(Pile::Column).collect();
    dests.extend((0..legacy.cells().len()).map(Pile::Cell));
    dests.extend(Suit::ALL.map(Pile::Foundation));
    let mut out = vec![];
    for &(from, count) in &sources {
        for &to in &dests {
            if legacy.profile() != Profile::Seahaven
                && matches!((from, to), (Pile::Cell(_), Pile::Cell(_)))
            {
                continue;
            }
            out.push(Move { from, to, count });
        }
    }
    out
}

fn assert_same_board(g: &RuleGame, legacy: &Game) {
    let s = g.spec();
    let tab = s.zones_of(ZoneRole::Tableau);
    assert_eq!(tab.len(), legacy.columns().len());
    for (c, &zone) in tab.iter().enumerate() {
        let cards: Vec<_> = g.zone(zone).iter().map(|x| x.card).collect();
        assert_eq!(cards, legacy.columns()[c]);
        assert!(g.zone(zone).iter().all(|x| x.face_up));
    }
    for (i, cell) in s.zones_of(ZoneRole::Cell).into_iter().enumerate() {
        assert_eq!(g.zone(cell).first().map(|x| x.card), legacy.cells()[i]);
    }
    for suit in Suit::ALL {
        let f = zone(g, Pile::Foundation(suit));
        let cards: Vec<_> = g.zone(f).iter().map(|x| x.card).collect();
        assert_eq!(cards, legacy.foundation(suit));
    }
    assert_eq!(g.outcome() == Outcome::Won, legacy.is_won());
}

struct Lcg(u64);
impl Lcg {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

#[test]
fn deals_match_legacy() {
    for seed in [0, 1, 5, 42, 617, u64::MAX] {
        let g = RuleGame::new(freecell(), seed).unwrap();
        assert_same_board(&g, &Game::new(seed));
        assert_eq!(g.deal_id().game.as_str(), "freecell");
    }
}

#[test]
fn random_playouts_have_identical_legality_state_and_undo() {
    for seed in [1u64, 2, 3, 42] {
        let mut legacy = Game::new(seed);
        let mut g = RuleGame::new(freecell(), seed).unwrap();
        let mut rng = Lcg(seed * 31 + 7);
        let mut played = 0;
        for _ in 0..500 {
            let mut legal = vec![];
            for mv in candidates(&legacy) {
                let l = legacy.can_apply(mv);
                assert_eq!(l, g.can_apply(to_action(&g, mv)), "seed {seed} {mv:?}");
                if l {
                    legal.push(mv);
                }
            }
            assert_eq!(g.legal_actions().len(), legal.len(), "seed {seed}");
            if legal.is_empty() {
                break;
            }
            let home: Vec<_> = legal
                .iter()
                .filter(|m| matches!(m.to, Pile::Foundation(_)))
                .collect();
            let roomy: Vec<_> = legal
                .iter()
                .filter(|m| !matches!(m.to, Pile::Cell(_)))
                .collect();
            let mv = if !roomy.is_empty() && !matches!(rng.below(12), 0) {
                *roomy[rng.below(roomy.len())]
            } else if !home.is_empty() && rng.below(4) > 0 {
                *home[rng.below(home.len())]
            } else {
                legal[rng.below(legal.len())]
            };
            g.apply(to_action(&g, mv)).unwrap();
            legacy.apply(mv).unwrap();
            played += 1;
            assert_same_board(&g, &legacy);
            if rng.below(9) == 0 {
                assert_eq!(g.undo(), legacy.undo());
                assert_same_board(&g, &legacy);
            }
        }
        assert!(played > 50, "seed {seed} played only {played}");
        while g.undo() {
            assert!(legacy.undo());
        }
        assert_same_board(&g, &legacy);
    }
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
    let mut generic = RuleGame::new(bakers(), seed).unwrap();
    let mut native = Game::with_profile(seed, Profile::Bakers);
    let ordinary = Game::new(seed);
    assert_eq!(generic.spec().id.as_str(), BAKERS);
    assert_eq!(native.columns(), ordinary.columns());
    assert_same_board(&generic, &native);
    let initial = (native.clone(), generic.clone());
    let fixture = include_str!("fixtures/bakers-seed-1.instances")
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|word| word.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
        });
    let tab = generic.spec().zones_of(ZoneRole::Tableau);
    for (column, pinned) in tab.into_iter().zip(fixture) {
        assert!(generic
            .zone(column)
            .iter()
            .map(|card| card.instance.0)
            .eq(pinned));
    }
    let mv = |from, to, count| Move {
        from: Pile::Column(from),
        to: Pile::Column(to),
        count,
    };
    // 7♦ on 8♦ fits only Baker's; 8♥ on 9♣ fits only classic.
    for (action, legal) in [
        (mv(3, 7, 1), true),
        (mv(0, 2, 1), false),
        (mv(1, 4, 2), true),
    ] {
        assert_eq!(native.can_apply(action), legal);
        assert_eq!(generic.can_apply(to_action(&generic, action)), legal);
        assert_eq!(ordinary.can_apply(action), !legal);
    }
    // A two-card same-suit sequence fits within the existing spare-space formula.
    assert_eq!(native.sequence_capacity(4), Some(5));
    for action in [
        mv(1, 4, 2),
        Move {
            from: Pile::Column(0),
            to: Pile::Cell(0),
            count: 1,
        },
        mv(3, 7, 1),
    ] {
        for candidate in candidates(&native) {
            assert_eq!(
                native.can_apply(candidate),
                generic.can_apply(to_action(&generic, candidate))
            );
        }
        generic.apply(to_action(&generic, action)).unwrap();
        native.apply(action).unwrap();
        assert_same_board(&generic, &native);
    }
    while native.undo() {
        assert!(generic.undo());
        assert_same_board(&generic, &native);
    }
    assert_eq!((native, generic), initial);
}

#[derive(Hash, PartialEq, Eq)]
struct BakerPosition {
    columns: [Vec<u8>; 8],
    cells: [Option<u8>; 4],
    homes: [usize; 4],
}

impl From<&Game> for BakerPosition {
    fn from(g: &Game) -> Self {
        let index = |card: solgame_core::Card| card.suit as u8 * 13 + card.rank.value();
        // Equivalent choices of column/cell slots are the same search state.
        let mut columns =
            std::array::from_fn(|i| g.columns()[i].iter().copied().map(index).collect());
        let mut cells: [Option<u8>; 4] = std::array::from_fn(|i| g.cells()[i].map(index));
        columns.sort();
        cells.sort();
        Self {
            columns,
            cells,
            homes: Suit::ALL.map(|suit| g.foundation(suit).len()),
        }
    }
}

fn bounded_bakers_search(
    game: &mut Game,
    remaining: &mut usize,
    seen: &mut std::collections::HashSet<BakerPosition>,
    path: &mut Vec<Move>,
) -> bool {
    if game.is_won() {
        return true;
    }
    if *remaining == 0 || path.len() == 135 || !seen.insert(BakerPosition::from(&*game)) {
        return false;
    }
    *remaining -= 1;
    let slot_code = |p| match p {
        Pile::Column(i) => i,
        Pile::Cell(i) => 8 + i,
        Pile::Foundation(s) => 12 + s as usize,
    };
    let sources = (0..8).map(Pile::Column).chain((0..4).map(Pile::Cell));
    let safe_home = sources.filter_map(|from| game.foundation_move(from)).next();
    let mut ranked = Vec::new();
    if let Some(action) = safe_home {
        // Legal Baker's foundation moves cannot remove a needed same-suit parent.
        ranked.push((0, action));
    } else {
        let empty_column = game.columns().iter().position(Vec::is_empty);
        let empty_cell = game.cells().iter().position(Option::is_none);
        for action in candidates(game) {
            let from_empties = match action.from {
                Pile::Column(i) => game.columns()[i].len() == action.count,
                Pile::Cell(_) => true,
                Pile::Foundation(_) => unreachable!(),
            };
            let score = match action.to {
                Pile::Column(i) => {
                    let occupied = !game.columns()[i].is_empty();
                    if !occupied
                        && (Some(i) != empty_column
                            || (from_empties && matches!(action.from, Pile::Column(_))))
                    {
                        continue;
                    }
                    12 * i32::from(from_empties) + 5 * i32::from(occupied) + action.count as i32
                }
                Pile::Cell(i) if Some(i) == empty_cell => {
                    if from_empties {
                        0
                    } else {
                        -5
                    }
                }
                _ => continue,
            };
            if game.can_apply(action) {
                ranked.push((score, action));
            }
        }
        ranked.sort_by_key(|&(score, a)| (-score, slot_code(a.from), slot_code(a.to), a.count));
    }

    for (_, action) in ranked {
        game.apply(action).unwrap();
        path.push(action);
        let solved = bounded_bakers_search(game, remaining, seen, path);
        assert!(game.undo());
        if solved {
            return true;
        }
        path.pop();
        if *remaining == 0 {
            return false;
        }
    }
    false
}

#[test]
fn bounded_bakers_solver_finds_and_replays_a_pinned_seed_without_promising_every_deal() {
    let seed = 4;
    let mut native = Game::with_profile(seed, Profile::Bakers);
    let initial = native.clone();
    let mut budget = 2_500;
    let mut found = Vec::new();
    assert!(bounded_bakers_search(
        &mut native,
        &mut budget,
        &mut Default::default(),
        &mut found
    ));
    assert_eq!(native, initial);
    assert!(!found.is_empty());
    assert!(budget < 2_500);
    let mut generic = RuleGame::new(bakers(), seed).unwrap();
    let start = generic.clone();
    for action in found {
        generic.apply(to_action(&generic, action)).unwrap();
        native.apply(action).unwrap();
        assert_same_board(&generic, &native);
    }
    assert!(native.is_won());
    assert_eq!(generic.outcome(), Outcome::Won);
    assert_eq!(
        Suit::ALL
            .into_iter()
            .map(|suit| native.foundation(suit).len())
            .sum::<usize>(),
        52
    );
    while native.undo() {
        assert!(generic.undo());
    }
    assert_eq!(native, initial);
    assert_eq!(generic, start);
}

#[test]
fn quick_and_safe_foundation_advice_match_legacy() {
    use solgame_core::engine::assist::{foundation_action, safe_foundation_action};
    let (mut seen_safe, mut seen_quick) = (0, 0);
    for seed in [1u64, 2, 3] {
        let mut legacy = Game::new(seed);
        let mut g = RuleGame::new(freecell(), seed).unwrap();
        let mut rng = Lcg(seed);
        for _ in 0..250 {
            let safe = legacy.safe_foundation_move().map(|m| to_action(&g, m));
            assert_eq!(safe_foundation_action(&g), safe);
            seen_safe += safe.is_some() as usize;
            let piles = (0..4).map(Pile::Cell).chain((0..8).map(Pile::Column));
            for from in piles {
                let want = legacy.foundation_move(from).map(|m| to_action(&g, m));
                assert_eq!(foundation_action(&g, zone(&g, from)), want, "{from:?}");
                seen_quick += want.is_some() as usize;
            }
            let legal: Vec<_> = candidates(&legacy)
                .into_iter()
                .filter(|m| legacy.can_apply(*m))
                .collect();
            if legal.is_empty() {
                break;
            }
            let home: Vec<_> = legal
                .iter()
                .filter(|m| matches!(m.to, Pile::Foundation(_)))
                .collect();
            let mv = if !home.is_empty() && rng.below(3) > 0 {
                *home[rng.below(home.len())]
            } else {
                legal[rng.below(legal.len())]
            };
            g.apply(to_action(&g, mv)).unwrap();
            legacy.apply(mv).unwrap();
        }
    }
    assert!(seen_safe > 0 && seen_quick > 0);
}

#[test]
fn eight_off_pins_filled_cells_and_single_card_king_vacancies_through_replay_and_undo() {
    use std::collections::HashSet;
    let seed = 810;
    let mut generic = RuleGame::new(eight_off(), seed).unwrap();
    let mut native = Game::with_profile(seed, Profile::EightOff);
    assert_eq!(generic.spec().id.as_str(), EIGHT_OFF);
    assert_eq!(native.cells().len(), 8);
    assert!(native.cells()[..4].iter().all(Option::is_some));
    assert!(native.cells()[4..].iter().all(Option::is_none));
    let initial = (native.clone(), generic.clone());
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
    assert_same_board(&generic, &native);

    let mv = |from, to| Move { from, to, count: 1 };
    let pair = Move {
        from: Pile::Column(4),
        to: Pile::Column(2),
        count: 2,
    };
    // Q♥–J♥ would fit onto K♥ if supermoves were allowed, despite four spare cells.
    assert_eq!(native.sequence_capacity(2), Some(1));
    assert!(!native.can_apply(pair));
    assert!(!generic.can_apply(to_action(&generic, pair)));
    assert!(!generic.can_lift(zone(&generic, pair.from), 2));
    // FreeCell's existing generic/native distinction around pointless cell-to-cell
    // moves is kept out of this comparison, as for the other FreeCell profiles.
    let moves = [
        mv(Pile::Column(7), Pile::Column(3)), // 4♣ onto 5♣
        mv(Pile::Column(7), Pile::Foundation(Suit::Hearts)), // expose and take A♥
        mv(Pile::Column(7), Pile::Cell(4)),
        mv(Pile::Column(7), Pile::Cell(5)),
        mv(Pile::Column(7), Pile::Cell(6)),
        mv(Pile::Column(7), Pile::Cell(7)),
        mv(Pile::Column(2), Pile::Column(7)), // a King fills the new vacancy
    ];
    for action in moves {
        for candidate in candidates(&native) {
            assert_eq!(
                native.can_apply(candidate),
                generic.can_apply(to_action(&generic, candidate))
            );
        }
        if native.columns()[7].is_empty() {
            for source in [Pile::Column(0), Pile::Cell(4)] {
                let non_king = mv(source, Pile::Column(7));
                assert!(!native.can_apply(non_king));
                assert!(!generic.can_apply(to_action(&generic, non_king)));
            }
        }
        generic.apply(to_action(&generic, action)).unwrap();
        native.apply(action).unwrap();
        assert_same_board(&generic, &native);
        let view = generic.view();
        let unique: HashSet<_> = view
            .zones
            .iter()
            .flat_map(|zone| zone.cards)
            .map(|card| card.instance)
            .collect();
        assert_eq!(unique.len(), 52);
    }
    assert_eq!(
        native.columns()[7].last().unwrap().rank,
        solgame_core::Rank::King
    );
    while native.undo() {
        assert!(generic.undo());
        assert_same_board(&generic, &native);
    }
    assert_eq!((native, generic), initial);
}

#[test]
fn seahaven_canonical_deal_winning_replay_and_full_undo_match() {
    let mut native = Game::with_profile(3, Profile::Seahaven);
    let mut generic = RuleGame::new(seahaven(), 3).unwrap();
    let initial = (native.clone(), generic.clone());
    let board_opening: Vec<Vec<usize>> = generic
        .spec()
        .zones_of(ZoneRole::Tableau)
        .into_iter()
        .chain(generic.spec().zones_of(ZoneRole::Cell).into_iter().take(2))
        .map(|z| generic.zone(z).iter().map(|card| card.instance.0).collect())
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
    assert_eq!(
        native
            .cells()
            .iter()
            .map(Option::is_some)
            .collect::<Vec<_>>(),
        [true, true, false, false]
    );
    let pile = |n: usize| match n {
        0..=9 => Pile::Column(n),
        10..=13 => Pile::Cell(n - 10),
        14..=17 => Pile::Foundation(Suit::ALL[n - 14]),
        _ => panic!("bad fixture pile"),
    };
    let mut king_vacancy = false;
    let mut rejects_other_rank = false;
    let mut rejects_wrong_suit = false;
    let mut rejects_ordered_run = false;
    for step in include_str!("fixtures/seahaven-seed-3.moves").split_whitespace() {
        assert_same_board(&generic, &native);
        assert_eq!(
            native.columns().iter().map(Vec::len).sum::<usize>()
                + native.cells().iter().flatten().count()
                + Suit::ALL
                    .map(|s| native.foundation(s).len())
                    .into_iter()
                    .sum::<usize>(),
            52
        );
        for mv in candidates(&native) {
            let legal = native.can_apply(mv);
            assert_eq!(generic.can_apply(to_action(&generic, mv)), legal, "{mv:?}");
            let (Pile::Column(from), Pile::Column(to)) = (mv.from, mv.to) else {
                continue;
            };
            if from == to {
                continue;
            }
            let source = &native.columns()[from];
            let head = source[source.len() - mv.count];
            let destination = native.columns()[to].last().copied();
            if mv.count == 1 && destination.is_none() {
                if head.rank == solgame_core::Rank::King {
                    king_vacancy |= legal;
                } else {
                    rejects_other_rank |= !legal;
                }
            }
            if mv.count == 1
                && destination
                    .is_some_and(|d| d.suit != head.suit && d.rank.value() == head.rank.value() + 1)
            {
                rejects_wrong_suit |= !legal;
            }
            if mv.count > 1
                && native.is_ordered_run(&source[source.len() - mv.count..])
                && destination
                    .is_some_and(|d| d.suit == head.suit && d.rank.value() == head.rank.value() + 1)
            {
                rejects_ordered_run |= !legal;
            }
        }
        let (from, to) = step.split_once(':').unwrap();
        let mv = Move {
            from: pile(from.parse().unwrap()),
            to: pile(to.parse().unwrap()),
            count: 1,
        };
        native.apply(mv).unwrap();
        generic.apply(to_action(&generic, mv)).unwrap();
    }
    assert!(native.is_won());
    assert_eq!(generic.outcome(), Outcome::Won);
    assert!(king_vacancy && rejects_other_rank && rejects_wrong_suit && rejects_ordered_run);
    while native.undo() {
        assert!(generic.undo());
        assert_same_board(&generic, &native);
    }
    assert_eq!((native, generic), initial);
}

#[test]
fn safe_home_matches_legacy_in_every_profile() {
    use solgame_core::engine::assist::safe_foundation_action;
    use solgame_core::engine::freecell::{bakers, eight_off, seahaven};
    for (profile, spec) in [
        (Profile::Classic, freecell()),
        (Profile::Bakers, bakers()),
        (Profile::EightOff, eight_off()),
        (Profile::Seahaven, seahaven()),
    ] {
        let mut seen = 0;
        for seed in 1u64..=20 {
            let mut legacy = Game::with_profile(seed, profile);
            let mut g = RuleGame::new(spec.clone(), seed).unwrap();
            let mut rng = Lcg(seed);
            for _ in 0..150 {
                let safe = legacy.safe_foundation_move().map(|m| to_action(&g, m));
                assert_eq!(safe_foundation_action(&g), safe, "{profile:?} {seed}");
                seen += usize::from(safe.is_some());
                let legal: Vec<_> = candidates(&legacy)
                    .into_iter()
                    .filter(|m| legacy.can_apply(*m))
                    .filter(|m| !matches!((m.from, m.to), (Pile::Cell(_), Pile::Cell(_))))
                    .collect();
                if legal.is_empty() {
                    break;
                }
                let home: Vec<_> = legal
                    .iter()
                    .copied()
                    .filter(|m| matches!(m.to, Pile::Foundation(_)))
                    .collect();
                let pool = if !home.is_empty() && rng.below(3) > 0 {
                    &home
                } else {
                    &legal
                };
                let mv = pool[rng.below(pool.len())];
                legacy.apply(mv).unwrap();
                let action = to_action(&g, mv);
                g.apply(action).unwrap();
            }
        }
        assert!(seen > 0, "{profile:?}");
    }
}
