use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::games::klondike::table::{Feed, Table};
use crate::Rank;

use ZoneRole::{Cell, Foundation, Reserve, Tableau};

/// Up or down in suit, and round from King to Ace.
const BOTH_WAYS: Link = Link {
    rank: RankStep::AdjacentWrap,
    colour: ColourRule::Any,
    suit: SuitRule::Same,
};
const ALONE: Link = Link {
    rank: RankStep::Never,
    ..BOTH_WAYS
};

pub(super) const HOME: &str = "The top card of a column, a cell or a side pile can go to a foundation. Cards do not come back from there.";
pub(super) const BUILD: &str = "Build the columns up or down in suit, one card at a time. You can turn around whenever you like, and Ace and King are neighbours.";
pub(super) const SIDE: &str =
    "The top card of a side pile can go to a column or a cell. Nothing can be put on a side pile.";
pub(super) const VACANT: &str = "Any card can go to an empty column.";
pub(super) const NO_STOCK: &str = "All cards are dealt. There is no stock and no redeal.";

/// The first card left when the table is dealt goes home with the others of its rank.
pub(super) fn dealt_homes() -> [DealStep; 2] {
    let role = Foundation;
    [
        DealStep::MatesOfNextCardToSuitPiles { role },
        DealStep::FirstCardToSuitPile { role },
    ]
}

/// Columns of these heights that are built both ways in suit, after `homes`.
pub(super) fn table(identity: BuiltinIdentity, heights: Vec<u8>, homes: &[DealStep]) -> GameSpec {
    let columns = heights.len() as u8;
    let mut opening = homes.to_vec();
    opening.push(DealStep::Heights {
        role: Tableau,
        face_up_tail: heights.iter().copied().max().unwrap_or(1),
        heights,
    });
    let table = Table {
        opening,
        onto: BOTH_WAYS,
        run: BOTH_WAYS,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(1, columns, Feed::Nothing)
    };
    table.spec(identity)
}

/// The foundations take their first cards from the deal and all go one way.
pub(super) fn homes_go_one_way(spec: &mut GameSpec) {
    spec.home_order = Some(HomeOrder::OneWay);
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Foundation) {
        rule.onto = BOTH_WAYS;
        rule.empty = EmptyAccepts::None;
    }
}

/// One pile that takes any card from a column. Its top card goes home or to an
/// empty column.
pub(super) fn with_heap(spec: &mut GameSpec) {
    let any = Link {
        rank: RankStep::Any,
        ..Link::ANY
    };
    let heap = ZoneSpec::new("cell1", Cell, Layout::Pile, (0, 0));
    spec.zones.push(heap);
    let home = *spec
        .rules
        .iter()
        .find(|rule| rule.to == Foundation)
        .unwrap();
    let rule = |from, to, onto| MoveRule {
        from,
        to,
        max_run: MaxRun::One,
        run: ALONE,
        onto,
        empty: EmptyAccepts::Any,
    };
    spec.rules.extend([
        rule(Tableau, Cell, any),
        rule(Cell, Tableau, ALONE),
        MoveRule { from: Cell, ..home },
    ]);
}

/// Eight columns of five, two side piles of four and `cells` cells. A cell gives
/// its card back once a side pile is empty: its own, or either of them.
pub(super) fn with_locked_cells(
    identity: BuiltinIdentity,
    homes: &[DealStep],
    cells: u8,
    own_pile: bool,
) -> GameSpec {
    let mut spec = table(identity, vec![5; 8], homes);
    spec.deal.push(DealStep::BatchEach {
        role: Reserve,
        count: 4,
        face_up: true,
    });
    let first = spec.zones.len() as u16;
    let sides = [ZoneId(first), ZoneId(first + 1)];
    spec.zones.extend((0..2).map(|i| {
        let name = format!("reserve{}", i + 1);
        ZoneSpec::new(name, Reserve, Layout::FanDown, (8 + i, 1))
    }));
    spec.zones.extend((0..cells).map(|i| {
        let cell = ZoneSpec::new(format!("cell{}", i + 1), Cell, Layout::Pile, (8 + i, 0));
        let locks = if own_pile {
            vec![sides[usize::from(i)]]
        } else {
            sides.to_vec()
        };
        cell.capacity(1).locked_by(locks)
    }));
    let from_columns: Vec<_> = spec.rules.clone();
    for from in [Reserve, Cell] {
        let same = from_columns.iter().map(|rule| MoveRule { from, ..*rule });
        spec.rules.extend(same);
    }
    spec.rules.extend([Tableau, Reserve].map(|from| MoveRule {
        from,
        to: Cell,
        max_run: MaxRun::One,
        run: ALONE,
        onto: ALONE,
        empty: EmptyAccepts::Any,
    }));
    spec
}

pub(super) fn aces_home() -> [DealStep; 1] {
    [DealStep::RankToSuitPiles {
        role: Foundation,
        rank: Rank::Ace,
    }]
}
