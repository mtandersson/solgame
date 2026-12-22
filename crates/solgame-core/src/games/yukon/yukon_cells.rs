use std::sync::Arc;

use super::builders::{checked, renamed, single_card_feed, ANY};
use crate::engine::klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::{EmptyAccepts, GameSpec, Layout, MaxRun, MoveRule, ZoneRole, ZoneSpec};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("yukon-cells", "Yukon Cells", None);
pub const YUKON_CELLS: &str = IDENTITY.key;

pub fn yukon_cells() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::yukon(), IDENTITY);
    spec.zones.extend((0..2).map(|i| {
        ZoneSpec::new(
            format!("cell{}", i + 1),
            ZoneRole::Cell,
            Layout::Pile,
            (i, 0),
        )
        .capacity(1)
    }));
    let feed = single_card_feed(&spec, ZoneRole::Cell, EmptyAccepts::Rank(Rank::King));
    spec.rules.extend(feed);
    spec.rules
        .extend([ZoneRole::Tableau, ZoneRole::Cell].map(|from| MoveRule {
            from,
            to: ZoneRole::Cell,
            max_run: MaxRun::One,
            run: ANY,
            onto: ANY,
            empty: EmptyAccepts::Any,
        }));
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, yukon_cells, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::TwoCellsSeven),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Give a trapped top card a temporary home in one of two cells.",
        layout: "The seven columns use the regular Yukon deal. The two cells and four foundations start empty.",
        stock: "There is no stock or redeal.",
        tip: "Keep a cell free when you need to lift the top card to expose a useful tail.",
        objective: FOUNDATIONS,
        moves: &[
            "Each cell holds one card. A card from a cell can go to a column, an empty cell or a foundation.",
            "A face-up tail can move between columns even if unsorted. Match down a rank in the opposite colour or lead a gap with a King.",
            "A free cell does not limit the size of a face-up tail. Home cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["Yukon", "two cells", "open suffix"],
    navigation: Navigation::Piles,
});
