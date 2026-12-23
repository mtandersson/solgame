use std::sync::Arc;

use super::builders::{finish, link, one, stock_game};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealRowRule, DealRowWidth, DealStep, GameSpec, Layout, RankStep, SuitRule, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("interregnum", "Interregnum", None);
pub const INTERREGNUM: &str = IDENTITY.key;

pub fn interregnum() -> Arc<GameSpec> {
    let mut spec = stock_game(IDENTITY, 2, 0);
    spec.stock = None;
    spec.zones.truncate(1);
    spec.zones[0].grid = (0, 2);
    spec.zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("indicator{}", i + 1),
            ZoneRole::Reserve,
            Layout::Pile,
            (i + 1, 0),
        )
        .capacity(1)
    }));
    for (i, indicator) in spec.zones_of(ZoneRole::Reserve).into_iter().enumerate() {
        spec.zones.push(
            ZoneSpec::new(
                format!("foundation{}", i + 1),
                ZoneRole::Foundation,
                Layout::Pile,
                (i as u8 + 1, 1),
            )
            .capacity(13)
            .foundation_indicator(indicator),
        );
    }
    spec.zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i + 1, 2),
        )
    }));
    spec.deal = vec![
        DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        },
        DealStep::OneEach {
            role: ZoneRole::Reserve,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    spec.deal_row = Some(DealRowRule {
        to: ZoneRole::Tableau,
        require_no_empty: false,
        width: DealRowWidth::Full,
        per_pile: 1,
    });
    let wrap = link(RankStep::AscendingWrap, SuitRule::Any);
    spec.rules = [ZoneRole::Tableau, ZoneRole::Reserve]
        .into_iter()
        .map(|from| one(from, ZoneRole::Foundation, wrap))
        .collect();
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, interregnum, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 280 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Each foundation follows the rank of the indicator above it.",
        layout: "Eight open indicators sit above eight empty foundations. Eight tableau columns each start with one open card.",
        stock: "Deal one open card to each tableau column, including gaps. There are eleven rows, no waste and no redeal.",
        tip: "Several foundations can need the same rank, but only their own indicators can complete them.",
        objective: "Complete each thirteen-card foundation with its paired indicator.",
        moves: &[
            "Start with the rank above the indicator: a King indicator starts at Ace. Build upward by rank without regard to suit, wrapping through Ace.",
            "Only tableau tops can supply the first twelve cards. The exact indicator above that foundation is the only legal thirteenth card.",
            "Never move cards between tableau columns. A gap stays open until the next stock row.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "paired foundations", "stock rows"],
    navigation: Navigation::Piles,
}).also_called(&["Constitution"]);
