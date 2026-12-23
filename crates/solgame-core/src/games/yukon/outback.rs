use std::sync::Arc;

use super::australian_patience::australian_patience;
use super::builders::{checked, opening, renamed};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Layout, ZoneRole, ZoneSpec};
use crate::Suit;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("outback", "Outback", None);

pub fn outback() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Tableau, Waste};
    let mut spec = renamed(australian_patience(), IDENTITY);
    spec.decks = 2;
    spec.zones = [(Stock, "stock"), (Waste, "waste")]
        .into_iter()
        .enumerate()
        .map(|(i, (role, name))| ZoneSpec::new(name, role, Layout::Pile, (i as u8, 0)))
        .collect();
    spec.zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("foundation{}", i + 1),
            Foundation,
            Layout::Pile,
            (2 + i, 0),
        )
        .fixed_suit(Suit::ALL[usize::from(i) % 4])
        .capacity(13)
    }));
    spec.zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            Tableau,
            Layout::FanDown,
            (i, 1),
        )
    }));
    spec.deal[0] = opening([(7, 7); 8]);
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, outback, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Australian Patience with two decks.",
        layout: "Eight columns of seven open cards. The other 48 cards are the stock.",
        tip: "The waste holds nearly half the cards. Play from it whenever the table does not suffer.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "unordered groups", "single pass"],
    navigation: Navigation::Piles,
});
