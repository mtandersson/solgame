use std::sync::Arc;

use super::builders::link;
use super::two_way::{columns, finished, kind, onto_columns, table, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    EmptyAccepts, GameSpec, GatherOrder, GatherRule, Layout, RankStep, SuitRule, ZoneRole, ZoneSpec,
};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("alternative", "Alternative", None);

pub fn alternative() -> Arc<GameSpec> {
    let mut spec = table(
        IDENTITY,
        1,
        Supply::None,
        [
            kind(1, Rank::Ace, RankStep::Ascending, 13).only([Suit::Diamonds, Suit::Hearts]),
            kind(1, Rank::King, RankStep::Descending, 13).only([Suit::Clubs, Suit::Spades]),
        ],
    );
    columns(&mut spec, 16, 8, 3, 3);
    spec.rules.push(onto_columns(
        ZoneRole::Tableau,
        link(RankStep::Adjacent, SuitRule::Same),
        EmptyAccepts::None,
    ));
    // Always empty: it only holds the redeal.
    spec.zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    spec.gather = Some(GatherRule {
        redeals: 1,
        heights: vec![3; 16],
        order: GatherOrder::Columns,
        cells: false,
        shuffled: true,
        with_stock: false,
        hidden: false,
        first: None,
    });
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, alternative, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Clover Leaf where empty fans stay empty, but with one redeal.",
        layout: "The red Aces and the black Kings start the foundations. Two rows of eight fans of three open cards hold the rest.",
        tip: "A fan built the wrong way is hard to turn, so plan before you build. Save the redeal until nothing else helps.",
        objective: "Build the two red foundations up from Ace to King and the two black ones down from King to Ace, all in suit.",
stock: "There is no stock. Once, whenever you like, you may gather the cards of all fans, shuffle them and deal them again in fans of three.",
..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one deck", "up or down", "one redeal"],
    navigation: Navigation::Piles,
});
