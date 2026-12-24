use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    RefillRule, SuitRule, WinRule, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("trusty-twelve", "Trusty Twelve", None);
pub const TRUSTY_TWELVE: &str = IDENTITY.key;

pub fn trusty_twelve() -> Arc<GameSpec> {
    let mut zones = (0..12)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    let any = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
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
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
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
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: Some(RefillRule {
            count: 1,
            from: ZoneRole::Stock,
            to: ZoneRole::Tableau,
            fallback: None,
        }),
        reach: None,
        clock: None,
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        flip_exposed: false,
        win: WinRule::ZonesEmpty(ZoneRole::Stock),
    };
    spec.validate()
        .expect("built-in Trusty Twelve rules are valid");
    Arc::new(spec)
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
