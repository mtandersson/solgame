use super::fours::{same_rank, send_fours};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("beehive", "Beehive", None);

pub fn beehive() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau, Waste};
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("waste", Waste, Layout::FanRight, (1, 0)),
        ZoneSpec::new("reserve", Reserve, Layout::FanDown, (0, 1)),
    ];
    zones.extend((0..13).map(|i| {
        ZoneSpec::new(
            format!("foundation{}", i + 1),
            Foundation,
            Layout::Pile,
            (i + 2, 0),
        )
        .capacity(4)
    }));
    zones.extend((0..6).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            Tableau,
            Layout::FanDown,
            (i + 1, 1),
        )
    }));
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::Heights {
                role: Reserve,
                heights: vec![10],
                face_up_tail: 1,
            },
            DealStep::OneEach {
                role: Tableau,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: vec![
            same_rank(Tableau, MaxRun::Unlimited, EmptyAccepts::Any),
            same_rank(Waste, MaxRun::One, EmptyAccepts::Any),
            same_rank(Reserve, MaxRun::One, EmptyAccepts::Any),
        ],
        stock: Some(StockPolicy {
            draw: 3,
            redeals: Redeals::Unlimited,
        }),
        collect: Some(send_fours(Tableau)),
        flip_exposed: true,
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, beehive, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Other,
    rules: RuleText {
        summary: "Gather the four cards of each rank on six columns and send them home together.",
        layout: "Ten cards form the reserve with only the top one open. Six open cards start the columns, and the other 36 are the stock.",
        tip: "Play from the reserve before the waste when you can. An empty column is worth more than a card that waits alone.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["same rank", "draw three", "reserve"],
    navigation: Navigation::Piles,
});
