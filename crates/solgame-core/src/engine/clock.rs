//! Clock Solitaire: thirteen piles of four, face down. Turn the top card of the
//! active pile and slip it under the pile of its rank; the pile that took it is
//! active next. You win when every card is face up before the fourth king.

use std::sync::Arc;

use super::spec::*;

pub const CLOCK: &str = "clock";

pub fn clock() -> Arc<GameSpec> {
    // Zone `rank - 1` takes that rank: twelve hours, then the kings in the middle.
    let names = [
        "ace", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "jack",
        "queen", "kings",
    ];
    let zones = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let (x, y) = if i == 12 {
                (3, 1)
            } else {
                (i as u8 % 6, (i as u8 / 6) * 2)
            };
            ZoneSpec::new(*name, ZoneRole::Tableau, Layout::Pile, (x, y))
        })
        .collect();
    let spec = GameSpec {
        id: GameId::new(CLOCK),
        title: "Clock".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![DealStep::BatchEach {
            role: ZoneRole::Tableau,
            count: 4,
            face_up: false,
        }],
        rules: Vec::new(),
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        flip_exposed: false,
        compaction: None,
        refill: None,
        reach: None,
        clock: Some(ClockRule {
            role: ZoneRole::Tableau,
        }),
        win: WinRule::AllFaceUp,
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
