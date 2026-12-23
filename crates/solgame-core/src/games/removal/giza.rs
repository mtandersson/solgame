use std::sync::Arc;

use super::builders::add_pyramid;
use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, FocusPolicy, Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, GameId, GameSpec, Layout, PairMatch, PairReach, PairRule, SingleRemoval, WinRule,
    ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("giza", "Giza", None);
pub const GIZA: &str = IDENTITY.key;

pub fn giza() -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (0, 0),
    )];
    add_pyramid(&mut zones);
    zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i % 4, i / 4),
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
            DealStep::OneEach {
                role: ZoneRole::Pyramid,
                face_up: true,
            },
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![3; 8],
                face_up_tail: 3,
            },
        ],
        rules: vec![],
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![ZoneRole::Pyramid, ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        flip_exposed: false,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    };
    spec.validate().expect("built-in Giza rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, giza, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::PyramidWithSides),
        activation: Activation::Pair,
        focus: FocusPolicy::PairParticipants,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Find pairs totaling 13 in a pyramid and eight open side piles.",
        layout: "Twenty-eight cards form the overlapped pyramid, and eight piles of three sit at its side. All cards start face up.",
        stock: "The entire deck is on the table; there is no stock or refill.",
        tip: "Removing a covering card from the pyramid or a top card from a side pile can expose several new matches.",
        objective: "Discard all 52 cards, not just the pyramid.",
        moves: &[
            "Use an uncovered pyramid card or the top card of a side pile.",
            "Match ranks totaling 13 across either area. An exposed King is discarded by itself.",
            "Empty spaces stay empty.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum 13", "open tableau", "pyramid", "no stock"],
    navigation: Navigation::Piles,
});
