//! Calculation with two decks: eight foundations, each with a step of its own.

use super::builders::{home, link};
use super::calculation::calculation;
use crate::games::prelude::*;

const STEPS: [RankAdvance; 8] = [
    RankAdvance::One,
    RankAdvance::Two,
    RankAdvance::Three,
    RankAdvance::Four,
    RankAdvance::Five,
    RankAdvance::Six,
    RankAdvance::Seven,
    RankAdvance::Eight,
];

pub(super) fn calculation_with_eight(identity: BuiltinIdentity) -> GameSpec {
    let mut spec = Arc::unwrap_or_clone(calculation());
    spec.rename(identity);
    spec.decks = 2;
    for (n, step) in STEPS.into_iter().enumerate().skip(4) {
        let onto = link(RankStep::Advance(step), SuitRule::Any);
        spec.zones
            .push(home(n, Rank::ALL[n], onto, 13, (n as u8 + 3, 0)));
    }
    for step in &mut spec.deal {
        if let DealStep::RanksToPiles { ranks, .. } = step {
            *ranks = Rank::ALL[..8].to_vec();
        }
    }
    spec
}
