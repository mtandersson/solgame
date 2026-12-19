//! The Pyramid spec on the generic engine must match the legacy engine: deals,
//! legality of every candidate action, exposure, undo and the win condition.
use solgame_core::engine::{
    pyramid::pyramid, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::pyramid::{Action as Legacy, Game, Position, Profile, Source, CELLS};

fn zone(g: &RuleGame, s: Source) -> ZoneId {
    match s {
        Source::Waste => g.spec().first_of(ZoneRole::Waste).unwrap(),
        Source::Pyramid(p) => g.spec().zones_of(ZoneRole::Pyramid)[p.index()],
    }
}

fn to_action(g: &RuleGame, a: Legacy) -> Action {
    match a {
        Legacy::Draw => Action::Draw,
        Legacy::RemoveKing(s) => Action::Remove(zone(g, s)),
        Legacy::RemovePair(a, b) => Action::Pair(zone(g, a), zone(g, b)),
    }
}

fn sources() -> Vec<Source> {
    (0..CELLS)
        .map(|i| Source::Pyramid(Position::from_index(i).unwrap()))
        .chain([Source::Waste])
        .collect()
}

fn candidates() -> Vec<Legacy> {
    let mut out = vec![Legacy::Draw];
    for a in sources() {
        out.push(Legacy::RemoveKing(a));
        for b in sources() {
            out.push(Legacy::RemovePair(a, b));
        }
    }
    out
}

fn assert_same_board(g: &RuleGame, legacy: &Game) {
    let view = legacy.view();
    for (i, id) in g.spec().zones_of(ZoneRole::Pyramid).into_iter().enumerate() {
        let pos = Position::from_index(i).unwrap();
        assert_eq!(
            g.zone(id).last().map(|c| c.card),
            view.card(pos),
            "cell {i}"
        );
    }
    let stock = g.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = g.spec().first_of(ZoneRole::Waste).unwrap();
    let removed = g.spec().first_of(ZoneRole::Discard).unwrap();
    assert_eq!(g.zone(stock).len(), view.stock_count);
    assert_eq!(g.zone(waste).len(), view.waste_count);
    assert_eq!(g.zone(waste).last().map(|c| c.card), view.waste_top);
    assert_eq!(g.zone(removed).len(), view.removed_count);
    assert_eq!(g.move_count(), legacy.move_count());
    let want = match legacy.outcome() {
        solgame_core::pyramid::Outcome::Won => Outcome::Won,
        solgame_core::pyramid::Outcome::Stuck => Outcome::Stuck,
        solgame_core::pyramid::Outcome::InProgress => Outcome::Playing,
    };
    assert_eq!(g.outcome(), want);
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
    for seed in [0, 1, 5, 42, u64::MAX] {
        let g = RuleGame::new(pyramid(), seed).unwrap();
        assert_same_board(&g, &Game::new(seed, Profile::SinglePass));
    }
}

#[test]
fn random_playouts_have_identical_legality_state_and_undo() {
    let (mut wins, mut removals) = (0, 0);
    for seed in 1..=12u64 {
        let mut legacy = Game::new(seed, Profile::SinglePass);
        let mut g = RuleGame::new(pyramid(), seed).unwrap();
        let mut rng = Lcg(seed);
        for _ in 0..200 {
            let legacy_legal = legacy.legal_actions();
            for a in candidates() {
                let l = legacy.clone().apply(a).is_ok();
                assert_eq!(l, g.can_apply(to_action(&g, a)), "seed {seed} {a:?}");
                if let Legacy::RemovePair(x, y) = a {
                    // Pair legality does not depend on the order of its two cards.
                    assert_eq!(l, g.can_apply(Action::Pair(zone(&g, y), zone(&g, x))));
                }
            }
            assert_eq!(g.legal_actions().len(), legacy_legal.len(), "seed {seed}");
            if legacy_legal.is_empty() {
                break;
            }
            let removals_only: Vec<_> = legacy_legal
                .iter()
                .filter(|a| **a != Legacy::Draw)
                .collect();
            let a = if !removals_only.is_empty() && rng.below(5) > 0 {
                *removals_only[rng.below(removals_only.len())]
            } else {
                legacy_legal[rng.below(legacy_legal.len())]
            };
            removals += (a != Legacy::Draw) as usize;
            g.apply(to_action(&g, a)).unwrap();
            legacy.apply(a).unwrap();
            assert_same_board(&g, &legacy);
            if rng.below(8) == 0 {
                assert_eq!(g.undo(), legacy.undo());
                assert_same_board(&g, &legacy);
            }
        }
        wins += (g.outcome() == Outcome::Won) as usize;
        while g.undo() {
            assert!(legacy.undo());
        }
        assert_same_board(&g, &legacy);
    }
    assert!(removals > 60, "only {removals} removals");
    let _ = wins;
}
