//! Accordion: all fifty-two cards in a row; a pile moves onto a neighbour one or
//! three places to its left when rank or suit matches, and the row closes up.

use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    Reach, SuitRule, WinRule, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("accordion", "Accordion", None);
pub const ACCORDION: &str = IDENTITY.key;

pub fn accordion() -> Arc<GameSpec> {
    let zones = (0..52u8)
        .map(|i| {
            ZoneSpec::new(
                format!("pile{}", i + 1),
                ZoneRole::Tableau,
                Layout::Pile,
                (i, 0),
            )
        })
        .collect();
    let matches = Link {
        rank: RankStep::SameRankOrSuit,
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
        deal: vec![DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        }],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: MaxRun::WholePile,
            run: matches,
            onto: matches,
            empty: EmptyAccepts::None,
        }],
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        flip_exposed: false,
        compaction: None,
        refill: None,
        reach: Some(Reach {
            role: ZoneRole::Tableau,
            offsets: vec![1, 3],
        }),
        clock: None,
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        win: WinRule::OnePile(ZoneRole::Tableau),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    accordion,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::PackedRows),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Other,
        rules: RuleText {
            summary: "Fold a row of 52 cards into a single pile by matching rank or suit.",
            layout: "All 52 cards lie face up in a row, one per pile. There is no stock.",
            tip:
                "Prefer moves that keep several matches available instead of the first one you see.",
            objective: "Combine every card into one pile.",
            moves: &[
                "Move a pile onto the pile immediately to its left or three piles to its left.",
                "The top cards must match in rank or suit.",
                "Gaps close up, so the next pile along becomes the neighbour.",
            ],
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["matching", "single pile", "no stock"],
        navigation: Navigation::Piles,
    },
).also_called(&["The Idle Year", "Tower of Babel", "Methuselah"]);
