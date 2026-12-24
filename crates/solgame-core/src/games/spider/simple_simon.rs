use std::sync::Arc;

use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    CollectRule, DealStep, EmptyAccepts, GameSpec, Layout, Link, MaxRun, MoveRule, SuitRule,
    ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("simple-simon", "Simple Simon", None);
pub const SIMPLE_SIMON: &str = IDENTITY.key;

pub fn simple_simon() -> Arc<GameSpec> {
    let mut zones = ZoneSpec::columns(10).collect::<Vec<_>>();
    zones.extend((0..4).map(|pile| {
        ZoneSpec::new(
            format!("completed{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile, 0),
        )
        .capacity(13)
    }));

    let same_suit_down = Link::DOWN_IN_SUIT;
    let spec = GameSpec {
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
        collect: Some(CollectRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            len: 13,
            link: same_suit_down,
        }),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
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
