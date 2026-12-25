//! Games without a stock that are won when the columns are sorted.

use super::table::{Finish, Table, SAME_SUIT};
use crate::games::prelude::*;
use ZoneRole::{Reserve, Tableau};

/// In suit or with equal cards. Only cards that all go one of these ways move together.
pub(super) const SUITED_OR_EQUAL: Link = Link {
    rank: RankStep::SuitedOrEqual,
    ..Link::ANY
};

/// Open columns that build in suit or with equal cards.
pub(super) fn matching(
    identity: BuiltinIdentity,
    columns: Vec<(u8, u8)>,
    empty: EmptyAccepts,
) -> Arc<GameSpec> {
    Table {
        onto: SUITED_OR_EQUAL,
        run: SUITED_OR_EQUAL,
        empty,
        finish: Finish::Columns(SAME_SUIT),
        ..Table::spider(1, columns)
    }
    .build(identity)
}

/// What may be put on the reserves, and what leaves them.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Reserves {
    /// Nothing goes there, and single cards leave.
    Closed,
    /// They are built on like the columns, and single cards leave.
    Singles,
    /// They are built on like the columns, and runs leave too.
    Runs,
}

/// All cards in eight open reserves above empty columns.
pub(super) fn from_reserves(
    identity: BuiltinIdentity,
    columns: u8,
    build: Link,
    reserves: Reserves,
) -> Arc<GameSpec> {
    let mut spec = Table {
        onto: build,
        run: build,
        finish: Finish::Columns(build),
        ..Table::spider(1, vec![(0, 0); columns.into()])
    }
    .spec(identity);
    spec.zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            Reserve,
            Layout::FanDown,
            (i, 0),
        )
    }));
    spec.deal = vec![DealStep::RoundRobin {
        role: Reserve,
        face_up: true,
    }];
    let between = spec.rules[0];
    let mut rule = |from, to, max_run| {
        spec.rules.push(MoveRule {
            from,
            to,
            max_run,
            ..between
        });
    };
    let (out, across) = match reserves {
        Reserves::Runs => (MaxRun::Unlimited, MaxRun::OneToEmpty),
        _ => (MaxRun::One, MaxRun::One),
    };
    rule(Reserve, Tableau, out);
    if reserves != Reserves::Closed {
        rule(Tableau, Reserve, MaxRun::OneToEmpty);
        rule(Reserve, Reserve, across);
    }
    spec.finish()
}
