use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Rank;

/// Thirteen foundations on a clock face, one for each rank, that take red and black
/// cards by turns from a waste that can be turned over once.
pub(super) fn hours(identity: BuiltinIdentity) -> GameSpec {
    use ZoneRole::{Foundation, Waste};
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("waste", Waste, Layout::Pile, (1, 0)),
    ];
    zones.extend(Rank::ALL.into_iter().zip(1_u8..).map(|(rank, hour)| {
        ZoneSpec::new(
            format!("foundation{hour}"),
            Foundation,
            Layout::Pile,
            (hour, 1),
        )
        .capacity(4)
        .empty_override(EmptyAccepts::Rank(rank))
    }));
    let link = Link {
        rank: RankStep::Equal,
        ..Link::DOWN_ALTERNATING
    };
    GameSpec {
        zones,
        deal: vec![DealStep::REST],
        rules: vec![MoveRule {
            from: Waste,
            to: Foundation,
            max_run: MaxRun::One,
            run: link,
            onto: link,
            empty: EmptyAccepts::None,
        }],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(1),
        }),
        ..GameSpec::named(identity)
    }
}
