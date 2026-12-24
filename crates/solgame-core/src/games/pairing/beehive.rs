use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("beehive", "Beehive", None);

pub fn beehive() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};
    let equal = Link {
        rank: RankStep::Equal,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let to_columns = |from, max_run| MoveRule {
        from,
        to: Tableau,
        max_run,
        run: equal,
        onto: equal,
        empty: EmptyAccepts::Any,
    };
    let mut zones = vec![
        ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)),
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
        id: GameId::new(IDENTITY.key),
        title: IDENTITY.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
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
            DealStep::Rest {
                role: Stock,
                face_up: false,
            },
        ],
        rules: vec![
            to_columns(Tableau, MaxRun::Unlimited),
            to_columns(Waste, MaxRun::One),
            to_columns(Reserve, MaxRun::One),
        ],
        stock: Some(StockPolicy {
            draw: 3,
            redeals: Redeals::Unlimited,
        }),
        deal_row: None,
        collect: Some(CollectRule {
            from: Tableau,
            to: Foundation,
            len: 4,
            link: equal,
        }),
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        flip_exposed: true,
        win: WinRule::AllCardsIn(Foundation),
    };
    spec.validate().expect("built-in Beehive rules are valid");
    Arc::new(spec)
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
