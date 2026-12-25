use super::trusty_twelve::trusty;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sweet-sixteen", "Sweet Sixteen", None);

pub fn sweet_sixteen() -> Arc<GameSpec> {
    let down = Link {
        colour: ColourRule::Alternating,
        ..Link::ANY.step(RankStep::Descending)
    };
    let mut spec = trusty(IDENTITY, 16, down);
    for (zone, i) in spec.zones.iter_mut().zip(0..17) {
        zone.grid = if i < 16 { (i % 8, i / 8 * 2) } else { (8, 0) };
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    sweet_sixteen,
    CatalogDetails {
        desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 200 }),
        family: Family::ShortPiles,
        rules: RuleText {
            summary: "Trusty Twelve with sixteen piles in alternating colours.",
            layout: "Sixteen open cards start the piles. The other 36 cards are the stock.",
            tip: "Two cards fit on each card. Choose the one whose pile becomes empty.",
        objective: "Win as soon as the last stock card is on the table. There are no foundations.",
        stock: "The stock cannot be drawn from. It fills each emptied pile at once with its next card.",
        moves: &[
            "Build the sixteen piles down by rank in alternating colours.",
            "Only the top card of a pile can move, one at a time.",
            "An emptied pile gets the next card of the stock at once.",
        ],
        },
        difficulty: Difficulty::Hard,
        tags: &[
            "automatic refills",
            "sixteen piles",
            "alternating colours",
            "no foundation",
        ],
    },
);
