use super::builders::{link, one};
use super::two_way::{columns, finished, onto_columns, table, up_and_down, Supply, GAPS_ONLY};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("busy-cards", "Busy Cards", None);

pub fn busy_cards() -> Arc<GameSpec> {
    let mut spec = table(IDENTITY, 2, Supply::None, up_and_down());
    columns(&mut spec, 12, 12, 8, 8);
    let in_suit = link(RankStep::Adjacent, SuitRule::Same);
    spec.rules.extend([
        onto_columns(ZoneRole::Tableau, in_suit, EmptyAccepts::Any),
        onto_columns(ZoneRole::Cell, in_suit, EmptyAccepts::Any),
        one(ZoneRole::Tableau, ZoneRole::Cell, GAPS_ONLY),
        one(ZoneRole::Cell, ZoneRole::Foundation, GAPS_ONLY),
    ]);
    let pairs = spec.zones_of(ZoneRole::Tableau);
    for (i, pair) in pairs.chunks(2).enumerate() {
        let name = format!("cell{}", i + 1);
        let cell = ZoneSpec::new(name, ZoneRole::Cell, Layout::Pile, (0, 0));
        spec.zones.push(cell.capacity(1).blocked_by(pair.to_vec()));
    }
    lay_out(&mut spec, ZoneRole::Foundation, row(8, (2., 0.)));
    let above = (0..6_u8).map(|i| (0.5 + 2. * f32::from(i), 1.));
    lay_out(&mut spec, ZoneRole::Cell, above);
    lay_out(&mut spec, ZoneRole::Tableau, row(12, (0., 2.)));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, busy_cards, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Six cells take a card at once, but keep it until both columns below are gone.",
        layout: "One Ace and one King of each suit start the foundations. The other 96 cards form twelve open columns of eight. An empty cell stands above each pair of columns.",
        moves: &[
            "Build the columns up or down in suit, one card at a time.",
            "Any card can fill an empty column.",
            "A cell takes any one card from a column. The card stays there until both columns below the cell are empty.",
        ],
        tip: "Use the cells above the pair you can clear first. A card in any other cell is out of play for a long time.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up or down", "locked cells", "all cards open"],
    navigation: Navigation::Piles,
});
