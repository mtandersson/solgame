use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    CollectRule, ColourRule, DealRowRule, DealRowWidth, DealStep, EmptyAccepts, GameId, GameSpec,
    Layout, Link, MaxRun, MoveRule, RankStep, SuitRule, WinRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("scorpion", "Scorpion", None);
pub const SCORPION: &str = IDENTITY.key;

pub fn scorpion() -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    )];
    zones.extend((0..4).map(|pile| {
        ZoneSpec::new(
            format!("completed{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile + 1, 0),
        )
        .capacity(13)
    }));
    zones.extend((0..7).map(|column| {
        ZoneSpec::new(
            format!("tableau{}", column + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (column, 1),
        )
    }));
    let suited_down = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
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
                heights: vec![3, 3, 3, 3, 0, 0, 0],
                face_up_tail: 0,
            },
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![4, 4, 4, 4, 7, 7, 7],
                face_up_tail: 7,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: MaxRun::Unlimited,
            run: Link {
                rank: RankStep::Any,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            onto: suited_down,
            empty: EmptyAccepts::Rank(Rank::King),
        }],
        stock: None,
        deal_row: Some(DealRowRule {
            to: ZoneRole::Tableau,
            require_no_empty: false,
            width: DealRowWidth::AllowFinalPartial,
            per_pile: 1,
        }),
        collect: Some(CollectRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            len: 13,
            link: suited_down,
        }),
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        flip_exposed: true,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in Scorpion rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, scorpion, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenNumbered),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Carry any exposed tail, even when the cards in it are out of order.",
        layout: "Seven columns hold seven cards each. Only the first four columns hide their bottom three cards.",
        stock: "The three stock cards are dealt together onto the three leftmost columns. There is only one stock deal.",
        tip: "Uncover a hidden card when you can; a misplaced card can pin a whole column.",
        objective: "Clear all four suits by building a descending King-to-Ace run in each suit.",
        moves: &[
            "Move any exposed card with every card covering it. The two joining cards must be consecutive and of the same suit.",
            "Only a King, alone or heading an exposed tail, can start an empty column.",
            "Newly uncovered cards turn face up, and a completed suited run is set aside automatically.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "same suit", "single stock row", "auto collection"],
    navigation: Navigation::Piles,
});
