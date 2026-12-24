use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    SuitRule, WinRule, ZoneRole, ZoneSpec,
};
use crate::{Card, Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("black-hole", "Black Hole", None);
pub const BLACK_HOLE: &str = IDENTITY.key;

pub fn black_hole() -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new(
        "target",
        ZoneRole::Foundation,
        Layout::Pile,
        (0, 0),
    )];
    zones.extend((0..17).map(|fan| {
        ZoneSpec::new(
            format!("fan{}", fan + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (fan % 9, 1 + fan / 9),
        )
    }));
    let adjacent = Link {
        rank: RankStep::AdjacentWrap,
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
            DealStep::SpecificCard {
                role: ZoneRole::Foundation,
                card: Card {
                    rank: Rank::Ace,
                    suit: Suit::Spades,
                },
                face_up: true,
            },
            DealStep::RoundRobin {
                role: ZoneRole::Tableau,
                face_up: true,
            },
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            max_run: MaxRun::One,
            run: adjacent,
            onto: adjacent,
            empty: EmptyAccepts::None,
        }],
        stock: None,
        deal_row: None,
        collect: None,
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
    spec.validate()
        .expect("built-in Black Hole rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, black_hole, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::CentralTarget),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Send each fan's exposed card into a single target pile.",
        layout: "The Ace of Spades begins in the middle. Seventeen fans of three open cards surround it.",
        tip: "When two exposed cards have the same rank, consider what each one reveals before choosing.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["adjacent ranks", "wrapping", "all visible", "no stock"],
    navigation: Navigation::Piles,
});
