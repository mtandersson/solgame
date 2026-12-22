//! Action records in the local checkpoint format.

use super::{invalid, Action, Profile};
use solgame_core::{freecell, golf, pyramid, spider, Destination, Move, Source, Suit};
use std::io;

// Fixed four-byte opcodes. Piles have explicit codes independent of the Rust
// enum layout, usize size, or machine endianness.
pub(super) fn encode_action(action: Action) -> io::Result<[u8; 4]> {
    fn bounded(n: usize, limit: u8) -> io::Result<u8> {
        u8::try_from(n)
            .ok()
            .filter(|x| *x < limit)
            .ok_or_else(|| invalid("Resume action index out of bounds"))
    }
    fn freecell_pile(pile: freecell::Pile) -> io::Result<u8> {
        match pile {
            freecell::Pile::Column(n @ 0..=7) => bounded(n, 8),
            freecell::Pile::Column(n) => Ok(20 + bounded(n - 8, 2)?),
            freecell::Pile::Cell(n @ 0..=3) => Ok(8 + bounded(n, 4)?),
            freecell::Pile::Cell(n) => Ok(16 + bounded(n - 4, 4)?),
            freecell::Pile::Foundation(suit) => Ok(12 + suit_code(suit)),
        }
    }
    fn pyramid_source(source: pyramid::Source) -> u8 {
        match source {
            pyramid::Source::Pyramid(pos) => pos.index() as u8,
            pyramid::Source::Waste => 28,
        }
    }
    Ok(match action {
        Action::Klondike(Move::Draw) | Action::Spider(spider::Action::DealRow) => [0, 0, 0, 0],
        Action::Klondike(Move::Transfer { from, to }) => {
            let (src, index) = match from {
                Source::Tableau { column, index } => (bounded(column, 7)?, bounded(index, 52)?),
                Source::Waste => (7, 0),
                Source::Foundation(suit) => (8 + suit_code(suit), 0),
            };
            let dst = match to {
                Destination::Tableau(n) => bounded(n, 7)?,
                Destination::Foundation(suit) => 8 + suit_code(suit),
            };
            [1, src, index, dst]
        }
        Action::FreeCell(mv) => [
            1,
            freecell_pile(mv.from)?,
            bounded(mv.count, 53)?,
            freecell_pile(mv.to)?,
        ],
        Action::Pyramid(pyramid::Action::Draw) => [0, 0, 0, 0],
        Action::Pyramid(pyramid::Action::RemoveKing(source)) => [1, pyramid_source(source), 0, 0],
        Action::Pyramid(pyramid::Action::RemovePair(first, second)) => {
            [2, pyramid_source(first), pyramid_source(second), 0]
        }
        Action::Golf(golf::Action::Draw) => [0, 0, 0, 0],
        Action::Golf(golf::Action::Play { column }) => {
            [1, bounded(column, golf::COLUMNS as u8)?, 0, 0]
        }
        Action::Spider(spider::Action::Move { from, index, to }) => [
            1,
            bounded(from, 10)?,
            bounded(index, 104)?,
            bounded(to, 10)?,
        ],
        Action::SpiderCompound { from, index, to } => [
            2,
            bounded(from, 10)?,
            bounded(index, 104)?,
            bounded(to, 10)?,
        ],
    })
}

pub(super) fn decode_action(profile: Profile, record: [u8; 4]) -> io::Result<Action> {
    fn freecell_pile(code: u8, profile: Profile) -> io::Result<freecell::Pile> {
        Ok(match code {
            0..=7 => freecell::Pile::Column(usize::from(code)),
            8..=11 => freecell::Pile::Cell(usize::from(code - 8)),
            12..=15 => freecell::Pile::Foundation(Suit::ALL[usize::from(code - 12)]),
            16..=19 if profile == Profile::EightOff => {
                freecell::Pile::Cell(usize::from(code - 16) + 4)
            }
            20..=21 if profile == Profile::Seahaven => {
                freecell::Pile::Column(usize::from(code - 20) + 8)
            }
            _ => return Err(invalid("Invalid resume FreeCell pile")),
        })
    }
    fn pyramid_source(code: u8) -> io::Result<pyramid::Source> {
        if code == 28 {
            return Ok(pyramid::Source::Waste);
        }
        pyramid::Position::from_index(code.into())
            .map(pyramid::Source::Pyramid)
            .ok_or_else(|| invalid("Invalid resume Pyramid source"))
    }
    let [op, src, index, dst] = record;
    let action = match (profile, record) {
        (
            Profile::Klondike(_) | Profile::Thoughtful | Profile::Whitehead | Profile::Easthaven,
            [0, 0, 0, 0],
        ) => Action::Klondike(Move::Draw),
        (
            Profile::SpiderOne | Profile::SpiderTwo | Profile::SpiderFour | Profile::Spiderette,
            [0, 0, 0, 0],
        ) => Action::Spider(spider::Action::DealRow),
        (
            Profile::Klondike(_)
            | Profile::Thoughtful
            | Profile::Whitehead
            | Profile::Easthaven
            | Profile::Yukon
            | Profile::Russian,
            _,
        ) if op == 1 => {
            let from = match src {
                0..=6 => Source::Tableau {
                    column: src.into(),
                    index: index.into(),
                },
                7 if index == 0 => Source::Waste,
                8..=11 if index == 0 => Source::Foundation(Suit::ALL[usize::from(src - 8)]),
                _ => return Err(invalid("Invalid resume Klondike source")),
            };
            let to = match dst {
                0..=6 => Destination::Tableau(dst.into()),
                8..=11 => Destination::Foundation(Suit::ALL[usize::from(dst - 8)]),
                _ => return Err(invalid("Invalid resume Klondike destination")),
            };
            Action::Klondike(Move::Transfer { from, to })
        }
        (Profile::FreeCell | Profile::Bakers | Profile::EightOff | Profile::Seahaven, _)
            if op == 1 =>
        {
            Action::FreeCell(freecell::Move {
                from: freecell_pile(src, profile)?,
                to: freecell_pile(dst, profile)?,
                count: index.into(),
            })
        }
        (
            Profile::SpiderOne | Profile::SpiderTwo | Profile::SpiderFour | Profile::Spiderette,
            _,
        ) if op == 1 => Action::Spider(spider::Action::Move {
            from: src.into(),
            index: index.into(),
            to: dst.into(),
        }),
        (Profile::SpiderTwo | Profile::SpiderFour | Profile::Spiderette, [2, from, index, to])
            if from != to
                && (profile != Profile::Spiderette || (from < 7 && to < 7 && index < 52)) =>
        {
            Action::SpiderCompound {
                from: from.into(),
                index: index.into(),
                to: to.into(),
            }
        }
        (Profile::PyramidSinglePass, [0, 0, 0, 0]) => Action::Pyramid(pyramid::Action::Draw),
        (Profile::PyramidSinglePass, [1, source, 0, 0]) => {
            Action::Pyramid(pyramid::Action::RemoveKing(pyramid_source(source)?))
        }
        (Profile::PyramidSinglePass, [2, first, second, 0]) if first != second => Action::Pyramid(
            pyramid::Action::RemovePair(pyramid_source(first)?, pyramid_source(second)?),
        ),
        (Profile::GolfNonWrapping, [0, 0, 0, 0]) => Action::Golf(golf::Action::Draw),
        (Profile::GolfNonWrapping, [1, column, 0, 0]) => Action::Golf(golf::Action::Play {
            column: column.into(),
        }),
        _ => return Err(invalid("Unknown resume action")),
    };
    (encode_action(action)? == record)
        .then_some(action)
        .ok_or_else(|| invalid("Noncanonical resume action"))
}

const fn suit_code(suit: Suit) -> u8 {
    match suit {
        Suit::Clubs => 0,
        Suit::Diamonds => 1,
        Suit::Hearts => 2,
        Suit::Spades => 3,
    }
}
