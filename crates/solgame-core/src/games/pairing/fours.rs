//! Games that bring the four cards of a rank together.

use crate::games::prelude::*;

pub(super) const SAME_RANK: Link = Link::ANY.step(RankStep::Equal);

/// Cards go to the columns on others of their rank.
pub(super) fn same_rank(from: ZoneRole, max_run: MaxRun, empty: EmptyAccepts) -> MoveRule {
    MoveRule {
        from,
        to: Tableau,
        max_run,
        run: SAME_RANK,
        onto: SAME_RANK,
        empty,
    }
}

/// Four of a rank on one of these piles go to a foundation at once.
pub(super) fn send_fours(from: ZoneRole) -> CollectRule {
    CollectRule {
        from,
        to: Foundation,
        len: 4,
        link: SAME_RANK,
        across: false,
    }
}

/// Four cells that send their cards home once they are of one rank, above columns
/// that build up or down in alternating colours.
pub(super) fn cells_for_fours(identity: BuiltinIdentity, columns: u8) -> GameSpec {
    let mut spec = GameSpec::named(identity);
    spec.zones = ZoneSpec::row("cell", Cell, Layout::Pile, 4, (1, 0))
        .map(|cell| cell.capacity(1))
        .collect();
    let home = ZoneSpec::new("foundation1", Foundation, Layout::Pile, (columns - 1, 0));
    spec.zones.push(home.capacity(52));
    spec.zones.extend(ZoneSpec::columns(columns));
    let near = Link {
        rank: RankStep::AdjacentWrap,
        colour: ColourRule::Alternating,
        ..Link::ANY
    };
    let single = |from, to| MoveRule {
        from,
        to,
        max_run: MaxRun::One,
        run: near,
        onto: near,
        empty: EmptyAccepts::Any,
    };
    // Not `FreeCells`: four of a rank in the cells leave in the middle of a move.
    spec.rules = vec![
        MoveRule {
            max_run: MaxRun::OneWithEmptyBuffers,
            ..single(Tableau, Tableau)
        },
        single(Tableau, Cell),
        single(Cell, Tableau),
    ];
    spec.collect = Some(CollectRule {
        across: true,
        ..send_fours(Cell)
    });
    spec
}
