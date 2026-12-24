use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    RefillRule, SuitRule, WinRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sir-tommy", "Sir Tommy", None);
pub const SIR_TOMMY: &str = IDENTITY.key;

pub fn sir_tommy() -> Arc<GameSpec> {
    let mut zones = (0..4)
        .map(|column| {
            ZoneSpec::new(
                format!("parking{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.extend((0..4).map(|pile| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile, 0),
        )
        .capacity(13)
    }));
    zones.push(ZoneSpec::new("feed", ZoneRole::Reserve, Layout::Pile, (0, 0)).capacity(1));
    zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));

    let unrestricted = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let mut rules = vec![MoveRule {
        from: ZoneRole::Reserve,
        to: ZoneRole::Tableau,
        max_run: MaxRun::One,
        run: unrestricted,
        onto: unrestricted,
        empty: EmptyAccepts::Any,
    }];
    rules.extend([ZoneRole::Reserve, ZoneRole::Tableau].map(|from| MoveRule {
        from,
        to: ZoneRole::Foundation,
        max_run: MaxRun::One,
        run: unrestricted,
        onto: Link {
            rank: RankStep::Ascending,
            ..unrestricted
        },
        empty: EmptyAccepts::Rank(Rank::Ace),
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
                role: ZoneRole::Reserve,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules,
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: Some(RefillRule {
            count: 1,
            from: ZoneRole::Stock,
            to: ZoneRole::Reserve,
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
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in Sir Tommy rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sir_tommy, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::ReserveAndHomes),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Place the next card in one of four parking piles or send it straight home.",
        layout: "One card is visible in the feed. Four parking piles and four foundations start empty.",
        stock: "The next card is revealed when the feed card moves. There is no manual draw, skip or redeal.",
        tip: "When parking cards, leave the lower ranks accessible so they can get to the foundations first.",
        moves: &[
            "Put the feed card on any parking pile or a foundation that accepts its rank.",
            "Only the top card of a parking pile can go to a foundation; cards never move between parking piles.",
            "Each foundation starts with an Ace and grows one rank at a time, even across different suits.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["parking", "mixed foundations", "one-pass feed"],
    navigation: Navigation::Piles,
}).also_called(&["Old Patience", "Try Again", "Numerica"]);
