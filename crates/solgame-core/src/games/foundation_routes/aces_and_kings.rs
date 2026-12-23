use std::sync::Arc;

use super::builders::{finish, home, link, one, stock_game};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, GameSpec, Layout, RankStep, RefillRule, SuitRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("aces-and-kings", "Aces and Kings", None);
pub const ACES_AND_KINGS: &str = IDENTITY.key;

pub fn aces_and_kings() -> Arc<GameSpec> {
    let mut spec = stock_game(IDENTITY, 2, 0);
    spec.zones[0].grid = (2, 2);
    spec.zones[1].grid = (3, 2);
    spec.zones.extend((0..8).map(|i| {
        let (base, rank) = if i < 4 {
            (Rank::Ace, RankStep::Ascending)
        } else {
            (Rank::King, RankStep::Descending)
        };
        home(i, base, link(rank, SuitRule::Any), 13, (i as u8, 0))
    }));
    spec.zones.extend((0..2).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            ZoneRole::Reserve,
            Layout::FanDown,
            (7 * i, 1),
        )
        .capacity(13)
    }));
    spec.zones.extend((0..4).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i + 2, 1),
        )
        .capacity(1)
    }));
    spec.deal = vec![
        DealStep::Heights {
            role: ZoneRole::Reserve,
            heights: vec![13; 2],
            face_up_tail: 13,
        },
        DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        },
        DealStep::OneEach {
            role: ZoneRole::Waste,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    for from in [
        ZoneRole::Waste,
        ZoneRole::Reserve,
        ZoneRole::Tableau,
        ZoneRole::Foundation,
    ] {
        spec.rules.push(one(
            from,
            ZoneRole::Foundation,
            link(RankStep::Never, SuitRule::Any),
        ));
        // Until the stock is empty every single-card slot is occupied. No rule
        // places anything on an occupied slot; when open, any top card may fill it.
        spec.rules.push(one(
            from,
            ZoneRole::Tableau,
            link(RankStep::Never, SuitRule::Any),
        ));
    }
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Stock,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, aces_and_kings, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 362 }), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Move compatible top cards between foundations that grow in opposite directions.",
        layout: "Eight foundations start empty. The two open reserves hold thirteen cards each, and four temporary slots start with a single card each.",
        stock: "Turn one card at a time onto the waste. The stock also fills empty temporary slots immediately while it lasts. There is no redeal.",
        tip: "When two progressions meet, shifting a top card from one foundation to another can open a needed rank.",
        objective: "Move all 104 cards to the eight foundations.",
        moves: &[
            "The four left foundations build up from Ace; the four right foundations build down from King. Suit does not matter.",
            "Play one top card from the reserves, slots, waste or another foundation. A temporary slot never stacks and can take any available card after the stock empties.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "bidirectional homes", "foundation transfers"],
    navigation: Navigation::Piles,
});
