use std::sync::Arc;

use super::builders::{builds, checked, game, piles, suited, ANY};
use super::waste_heaps::both_ways;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, GatherOrder, GatherRule, Layout, RankStep, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("little-billie", "Little Billie", None);

pub fn little_billie() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau};
    let mut spec = game(IDENTITY, 2);
    both_ways(&mut spec);
    spec.zones.extend(
        (0..8).map(|i| {
            ZoneSpec::new(format!("cell{}", i + 1), Cell, Layout::Pile, (i, 0)).capacity(1)
        }),
    );
    spec.zones.extend(piles(
        Tableau,
        "tableau",
        (0..24).map(|i| (i % 12, 1 + i / 12)),
        None,
    ));
    spec.deal = vec![
        super::builders::up(Cell),
        DealStep::BatchEach {
            role: Tableau,
            count: 4,
            face_up: true,
        },
    ];
    spec.rules = builds([Tableau], Cell, ANY, EmptyAccepts::Any);
    spec.rules.extend(builds(
        [Tableau, Cell],
        Foundation,
        suited(RankStep::Ascending),
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.stock = None;
    // Always empty: it only holds the redeals.
    spec.zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (12, 0),
    ));
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![4; 24],
        order: GatherOrder::Columns,
        cells: false,
        shuffled: true,
        with_stock: false,
        hidden: false,
        first: None,
    });
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, little_billie, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Twenty-four fans, eight cells that start full, and two redeals.",
        layout: "Two rows of twelve fans of four open cards. One more card starts in each of the eight cells.",
        tip: "Bring home all you can before a redeal. The fewer cards are left, the more a shuffle can help.",
        stock: "There is no stock. Twice, whenever you like, you may gather the cards of all fans, shuffle them and deal them again in fans of four. Cards in the cells stay there.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "eight cells", "two redeals"],
    navigation: Navigation::Piles,
}).also_called(&["Little Billee"]);
