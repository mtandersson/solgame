use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    ColourRule, DealRowRule, DealRowWidth, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link,
    MaxRun, MoveRule, RankStep, SuitRule, WinRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bristol", "Bristol", None);
pub const BRISTOL: &str = IDENTITY.key;

pub fn bristol() -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    )];
    zones.extend((0..3).map(|i| {
        ZoneSpec::new(
            format!("waste{}", i + 1),
            ZoneRole::Waste,
            Layout::Pile,
            (i + 1, 0),
        )
    }));
    zones.extend((0..4).map(|i| {
        ZoneSpec::new(
            format!("foundation{}", i + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (i + 4, 0),
        )
        .capacity(13)
    }));
    zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i, 1),
        )
    }));
    let any = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let rules = [ZoneRole::Tableau, ZoneRole::Waste]
        .into_iter()
        .flat_map(|from| {
            [
                MoveRule {
                    from,
                    to: ZoneRole::Tableau,
                    max_run: MaxRun::One,
                    run: any,
                    onto: Link {
                        rank: RankStep::Descending,
                        ..any
                    },
                    empty: EmptyAccepts::None,
                },
                MoveRule {
                    from,
                    to: ZoneRole::Foundation,
                    max_run: MaxRun::One,
                    run: any,
                    onto: Link {
                        rank: RankStep::Ascending,
                        ..any
                    },
                    empty: EmptyAccepts::Rank(Rank::Ace),
                },
            ]
        })
        .collect();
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
                role: ZoneRole::Tableau,
                heights: vec![3; 8],
                face_up_tail: 3,
            },
            DealStep::StableRankFirst {
                role: ZoneRole::Tableau,
                rank: Rank::King,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules,
        stock: None,
        deal_row: Some(DealRowRule {
            to: ZoneRole::Waste,
            require_no_empty: false,
            width: DealRowWidth::AllowFinalPartial,
        }),
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in Bristol rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bristol, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::EightMultiWaste),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Build four mixed-suit foundations using the tops of three separate waste piles.",
        layout: "Eight columns start with three open cards each. Kings sit at the bottom of their own column.",
        stock: "Deal one card onto each waste pile from left to right, even before playing other moves. The final card goes to the first pile; no redeal.",
        tip: "Each waste has its own playable top. Check all three before covering useful cards with another draw.",
        objective: "Move all 52 cards to four Ace-to-King foundations. Suits need not match.",
        moves: &[
            "Move one exposed card from a column or a waste pile.",
            "Columns build down by one rank, and foundations build up by one; ignore suits in both cases.",
            "Cleared columns are closed permanently. Stock is the only way to add to a waste pile.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["three wastes", "any suit", "single cards", "no redeal"],
    navigation: Navigation::Piles,
});
