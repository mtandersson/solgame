//! The FreeCell spec on the generic engine must match the legacy engine: same
//! deals, same legality for every candidate move (including the free-cell run
//! capacity formula), same boards and undo. Cell-to-cell moves are the one
//! deliberate difference and are excluded from candidates.
use solgame_core::engine::{
    freecell::freecell, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::freecell::{Game, Move, Pile};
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
    for c in 0..8 {
        for count in 1..=legacy.columns()[c].len() {
            sources.push((Pile::Column(c), count));
        }
    }
    for c in 0..4 {
        sources.push((Pile::Cell(c), 1));
    }
    let mut dests: Vec<_> = (0..8).map(Pile::Column).collect();
    dests.extend((0..4).map(Pile::Cell));
    dests.extend(Suit::ALL.map(Pile::Foundation));
    let mut out = vec![];
    for &(from, count) in &sources {
        for &to in &dests {
            if matches!((from, to), (Pile::Cell(_), Pile::Cell(_))) {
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
    for (c, &zone) in tab[..8].iter().enumerate() {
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
