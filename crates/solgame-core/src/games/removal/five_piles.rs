use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealRowRule, DealRowWidth, DealStep, GameSpec, Layout, PairMatch, PairReach, PairRule,
    SingleRemoval, WinRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("five-piles", "Five Piles", None);
pub const FIVE_PILES: &str = IDENTITY.key;

pub fn five_piles() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("discard", ZoneRole::Discard, Layout::Pile, (1, 0)),
        ZoneSpec::new("grace1", ZoneRole::Reserve, Layout::Pile, (3, 0)).capacity(1),
        ZoneSpec::new("grace2", ZoneRole::Reserve, Layout::Pile, (4, 0)).capacity(1),
    ];
    zones.extend(ZoneSpec::columns(5));
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: vec![],
        deal_row: Some(DealRowRule {
            per_pile: 1,
            redeals: 0,
            to: ZoneRole::Tableau,
            require_no_empty: false,
            width: DealRowWidth::DivertFinalPartial {
                to: ZoneRole::Reserve,
            },
        }),
        pair: Some(PairRule {
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![ZoneRole::Tableau, ZoneRole::Reserve],
            to: ZoneRole::Discard,
        }),
        win: WinRule::AllCardsIn(ZoneRole::Discard),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, five_piles, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::FiveAcross),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Discard matching pairs from five columns, with two reserve cards at the end.",
        layout: "Each column starts with one open card. Two reserve spaces are set aside for the last cards.",
        stock: "Deal a five-card row whenever you like, including onto vacant columns. The final two cards go to the two reserve spaces. There is no redeal.",
        tip: "When two pairings are possible, prefer the one that uncovers a card in a deeper column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["baroness", "sum 13", "grace cards", "stock rows"],
    navigation: Navigation::Piles,
});
