use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    ColourRule, DealRowRule, DealRowWidth, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link,
    MaxRun, MoveRule, PairMatch, PairReach, PairRule, RankStep, SingleRemoval, SuitRule, WinRule,
    ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("aces-up", "Aces Up", None);
pub const ACES_UP: &str = IDENTITY.key;

pub fn aces_up() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("discard", ZoneRole::Discard, Layout::Pile, (1, 0)),
    ];
    zones.extend((0..4).map(|column| {
        ZoneSpec::new(
            format!("tableau{}", column + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (column, 1),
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
            run: Link {
                rank: RankStep::Any,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            onto: Link {
                rank: RankStep::Never,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            empty: EmptyAccepts::Any,
        }],
        stock: None,
        deal_row: Some(DealRowRule {
            to: ZoneRole::Tableau,
            require_no_empty: false,
            width: DealRowWidth::Full,
            per_pile: 1,
            redeals: 0,
        }),
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::Never,
            reach: PairReach::Any,
            single: SingleRemoval::Dominated { ace_high: true },
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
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
        win: WinRule::CountIn {
            role: ZoneRole::Discard,
            count: 48,
        },
    };
    spec.validate().expect("built-in Aces Up rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, aces_up, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::FourDiscard),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Thin the columns by discarding lower cards of suits already showing.",
        layout: "Four open cards start the columns. The stock holds twelve four-card rows.",
        tip: "A lower card can be worth moving to an empty column instead of discarding it immediately.",
        objective: "Discard 48 cards so only the four Aces remain.",
        moves: &[
            "A top card may go to the discard pile if another exposed top of its suit ranks higher. Ace ranks above King.",
            "Select a card and then the discard pile, or drag it there. No card is discarded automatically.",
            "Move a single top card to an empty column if you want to free the card below it. You cannot build onto an occupied column.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["same suit", "discard", "ace high", "stock rows"],
    navigation: Navigation::Piles,
}).also_called(&["Aces High", "Idiot’s Delight", "Firing Squad", "Drivel"]);
