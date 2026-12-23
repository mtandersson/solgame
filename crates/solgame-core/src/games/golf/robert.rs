use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    Redeals, StockPolicy, SuitRule, WinRule, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("robert", "Robert", None);
pub const ROBERT: &str = IDENTITY.key;

pub fn robert() -> Arc<GameSpec> {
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
        zones: vec![
            ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
            ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (1, 0)),
            ZoneSpec::new("target", ZoneRole::Foundation, Layout::Pile, (2, 0)),
        ],
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Foundation,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Waste,
            to: ZoneRole::Foundation,
            max_run: MaxRun::One,
            run: adjacent,
            onto: adjacent,
            empty: EmptyAccepts::None,
        }],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(2),
        }),
        deal_row: None,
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
    spec.validate().expect("built-in Robert rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, robert, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SingleTarget),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Build a single pile up or down from the top of the waste.",
        layout: "One random card begins the target. There are no tableau columns; the other 51 cards start face down.",
        stock: "Draw one to the waste each time. You can turn the waste back into the stock twice.",
        tip: "The next rank can reverse direction at any time. Watch the cards waiting below the waste's top.",
        objective: "Move the entire deck to the target.",
        moves: &[
            "Only the top waste card can move to the target, one rank higher or lower in any suit.",
            "Ace and King are neighbours in both directions.",
            "The target is one-way; cards cannot move out of it.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["adjacent ranks", "wrapping", "two redeals", "no tableau"],
    navigation: Navigation::Piles,
});
