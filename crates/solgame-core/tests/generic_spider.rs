//! The Spider specs on the generic engine must match the legacy engine: deals,
//! legality of every candidate action, boards (including collected runs) and undo.
use solgame_core::engine::{spider::spider, Action, Game as _, Outcome, RuleGame, ZoneRole};
use solgame_core::spider::{Action as Legacy, Game, Profile};

fn to_action(g: &RuleGame, legacy: &Game, a: Legacy) -> Action {
    let tab = g.spec().zones_of(ZoneRole::Tableau);
    match a {
        Legacy::DealRow => Action::DealRow,
        Legacy::Move { from, index, to } => Action::Move {
            from: tab[from],
            count: legacy.columns()[from].len().saturating_sub(index) as u8,
            to: tab[to],
        },
    }
}

fn candidates(legacy: &Game) -> Vec<Legacy> {
    let mut out = vec![Legacy::DealRow];
    for from in 0..10 {
        for index in 0..legacy.columns()[from].len() {
            for to in 0..10 {
                out.push(Legacy::Move { from, index, to });
            }
        }
    }
    out
}

fn assert_same_board(g: &RuleGame, legacy: &Game) {
    let s = g.spec();
    let tab = s.zones_of(ZoneRole::Tableau);
    for (c, &zone) in tab[..10].iter().enumerate() {
        let got: Vec<_> = g
            .zone(zone)
            .iter()
            .map(|x| (x.card.rank, x.card.suit, x.face_up))
            .collect();
        let want: Vec<_> = legacy.columns()[c]
            .iter()
            .map(|x| (x.rank, x.suit, x.face_up))
            .collect();
        assert_eq!(got, want, "column {c}");
    }
    let stock = g.zone(s.first_of(ZoneRole::Stock).unwrap());
    assert_eq!(stock.len(), legacy.stock_len());
    let done = s
        .zones_of(ZoneRole::Foundation)
        .into_iter()
        .filter(|&f| !g.zone(f).is_empty())
        .count();
    assert_eq!(done, legacy.completed_runs() as usize);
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

fn profiles() -> [(Profile, bool); 2] {
    [(Profile::OneSuit, false), (Profile::TwoSuit, true)]
}

#[test]
fn deals_match_legacy() {
    for (profile, two) in profiles() {
        for seed in [0, 1, 5, 42, u64::MAX] {
            let g = RuleGame::new(spider(two), seed).unwrap();
            assert_same_board(&g, &Game::with_profile(seed, profile));
        }
    }
}

#[test]
fn random_playouts_have_identical_legality_state_and_undo() {
    let mut total_collected = 0;
    for (profile, two) in profiles() {
        for seed in [1u64, 2, 3] {
            let mut legacy = Game::with_profile(seed, profile);
            let mut g = RuleGame::new(spider(two), seed).unwrap();
            let mut rng = Lcg(seed * 13 + two as u64);
            let (mut played, mut dealt, mut collected) = (0, 0, 0);
            for _ in 0..600 {
                let legacy_legal: Vec<_> = legacy.legal_actions().collect();
                let mut legal = vec![];
                for a in candidates(&legacy) {
                    let l = legacy_legal.contains(&a);
                    assert_eq!(
                        l,
                        g.can_apply(to_action(&g, &legacy, a)),
                        "seed {seed} {a:?}"
                    );
                    if l {
                        legal.push(a);
                    }
                }
                assert_eq!(g.legal_actions().len(), legal.len(), "seed {seed}");
                if legal.is_empty() {
                    break;
                }
                // Favour moves that keep a run of one suit growing; otherwise random.
                let suited = |a: &Legacy| match *a {
                    Legacy::Move { from, index, to } => {
                        let base = legacy.columns()[from][index];
                        legacy.columns()[to]
                            .last()
                            .is_some_and(|t| t.suit == base.suit)
                    }
                    Legacy::DealRow => false,
                };
                let good: Vec<_> = legal.iter().copied().filter(suited).collect();
                let a = if !good.is_empty() && rng.below(5) > 0 {
                    good[rng.below(good.len())]
                } else {
                    legal[rng.below(legal.len())]
                };
                if a == Legacy::DealRow {
                    dealt += 1;
                }
                let before = legacy.completed_runs();
                g.apply(to_action(&g, &legacy, a)).unwrap();
                legacy.apply(a).unwrap();
                collected += (legacy.completed_runs() > before) as usize;
                played += 1;
                assert_same_board(&g, &legacy);
                if rng.below(10) == 0 {
                    assert_eq!(g.undo(), legacy.undo());
                    assert_same_board(&g, &legacy);
                }
            }
            assert!(
                played > 100 && dealt > 0,
                "seed {seed}: {played} played, {dealt} deals"
            );
            total_collected += collected;
            while g.undo() {
                assert!(legacy.undo());
            }
            assert_same_board(&g, &legacy);
        }
    }
    assert!(total_collected > 0, "playouts never collected a run");
}
