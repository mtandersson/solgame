use std::sync::Arc;

use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    CollectRule, ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun,
    MoveRule, RankStep, SuitRule, WinRule, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("simple-simon", "Simple Simon", None);
pub const SIMPLE_SIMON: &str = IDENTITY.key;

pub fn simple_simon() -> Arc<GameSpec> {
    let mut zones = (0..10)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.extend((0..4).map(|pile| {
        ZoneSpec::new(
            format!("completed{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile, 0),
        )
        .capacity(13)
    }));

    let same_suit_down = Link {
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
        deal: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![8, 8, 8, 7, 6, 5, 4, 3, 2, 1],
            face_up_tail: 8,
        }],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: MaxRun::UnlimitedWithEmptyBuffers,
            run: same_suit_down,
            onto: Link {
                suit: SuitRule::Any,
                ..same_suit_down
            },
            empty: EmptyAccepts::Any,
        }],
        stock: None,
        deal_row: None,
        collect: Some(CollectRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            len: 13,
            link: same_suit_down,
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
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, simple_simon, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Spider,
    rules: RuleText {
        summary: "Build down by rank, then assemble four full runs in suit.",
        layout: "All 52 cards start face up in ten columns, with heights 8, 8, 8, 7, 6, 5, 4, 3, 2 and 1.",
        tip: "When a run changes suit, each extra suited group needs a spare empty column. The destination does not count as spare.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one deck", "suited runs", "open tableau", "no stock"],
    navigation: Navigation::Piles,
});
