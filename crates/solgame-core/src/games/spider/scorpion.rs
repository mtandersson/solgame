use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    CollectRule, DealRowRule, DealRowWidth, DealStep, EmptyAccepts, GameSpec, Layout, Link, MaxRun,
    MoveRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("scorpion", "Scorpion", None);
pub const SCORPION: &str = IDENTITY.key;

pub fn scorpion() -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::stock((0, 0))];
    zones.extend((0..4).map(|pile| {
        ZoneSpec::new(
            format!("completed{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile + 1, 0),
        )
        .capacity(13)
    }));
    zones.extend(ZoneSpec::columns(7));
    let suited_down = Link::DOWN_IN_SUIT;
    let spec = GameSpec {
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
            DealStep::REST,
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: MaxRun::Unlimited,
            run: Link::ANY,
            onto: suited_down,
            empty: EmptyAccepts::Rank(Rank::King),
        }],
        deal_row: Some(DealRowRule {
            to: ZoneRole::Tableau,
            require_no_empty: false,
            width: DealRowWidth::AllowFinalPartial,
            per_pile: 1,
            redeals: 0,
        }),
        collect: Some(CollectRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            len: 13,
            link: suited_down,
        }),
        flip_exposed: true,
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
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
        tip: "Uncover a hidden card when you can; a misplaced card can pin a whole column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "same suit", "single stock row", "auto collection"],
    navigation: Navigation::Piles,
});
