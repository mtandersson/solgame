use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, Link, MaxRun, MoveRule, RankStep, RefillRule, WinRule,
    ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("trusty-twelve", "Trusty Twelve", None);
pub const TRUSTY_TWELVE: &str = IDENTITY.key;

pub fn trusty_twelve() -> Arc<GameSpec> {
    let mut zones = ZoneSpec::columns(12).collect::<Vec<_>>();
    zones.push(ZoneSpec::stock((0, 0)));
    let any = Link::ANY;
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: MaxRun::One,
            run: any,
            onto: Link {
                rank: RankStep::Descending,
                ..any
            },
            empty: EmptyAccepts::None,
        }],
        refill: Some(RefillRule {
            count: 1,
            from: ZoneRole::Stock,
            to: ZoneRole::Tableau,
            fallback: None,
        }),
        win: WinRule::ZonesEmpty(ZoneRole::Stock),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, trusty_twelve, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::TwelveStock),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Build down among twelve piles until the last stock card is on the table.",
        layout: "A single open card starts each pile. The other forty are face down in stock.",
        stock: "The stock cannot be drawn manually. It automatically replaces the card in a pile that has just emptied.",
        tip: "When a move empties a pile, it brings the next stock card into play. Prefer building longer descending sequences.",
        objective: "Win as soon as the last stock card is placed onto the tableau. There are no foundations.",
        moves: &[
            "Move only the exposed top card of a pile.",
            "Place it on a card one rank higher, regardless of suit.",
            "Vacancies fill as part of the same move, so Undo also returns that replacement to stock.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["automatic refills", "twelve piles", "single cards", "no foundation"],
    navigation: Navigation::Piles,
});
