//! A damaged or edited save can ask for any move at any time.
use solgame_core::engine::{registry, Action, Game as _, GroupSlots, ZoneId};

#[test]
fn a_wrong_move_is_refused_and_never_ends_the_program() {
    let mut random = 0x5eed_u64;
    let mut below = |most: usize| {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        (random >> 8) as usize % most
    };
    for entry in registry::entries() {
        let mut game = entry.start(1).unwrap();
        // One more than there are.
        let zones = entry.spec().zones.len() + 1;
        for _ in 0..12 {
            for kind in 0..12 {
                let mut zone = || ZoneId(below(zones) as u16);
                let (from, to, third) = (zone(), zone(), zone());
                let number = below(9) as u8;
                let action = match kind {
                    0 | 1 => Action::Move {
                        from,
                        count: number,
                        to,
                    },
                    2 => Action::CompoundMove {
                        from,
                        count: number,
                        to,
                    },
                    3 => Action::ExtractBuried {
                        from,
                        index: number.into(),
                        to,
                    },
                    4 => Action::TurnLastReserve(from),
                    5 => Action::TurnUp(from),
                    6 => Action::Remove(from),
                    7 => Action::Pair(from, to),
                    8 => GroupSlots::new(&[from, to, third])
                        .map_or(Action::Draw, Action::RemoveGroup),
                    9 => Action::DealRow,
                    10 => Action::Fill,
                    _ => Action::Redeal,
                };
                let before = game.clone();
                if game.apply(action).is_err() {
                    assert!(game == before, "{}: {action:?}", entry.id());
                }
            }
            let legal = game.legal_actions();
            if legal.is_empty() {
                break;
            }
            game.apply(legal[below(legal.len())]).unwrap();
        }
    }
}
