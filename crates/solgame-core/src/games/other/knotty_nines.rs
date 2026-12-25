use super::trusty_twelve::trusty;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("knotty-nines", "Knotty Nines", None);

pub fn knotty_nines() -> Arc<GameSpec> {
    trusty(IDENTITY, 9, Link::ANY.step(RankStep::Descending)).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, knotty_nines, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Trusty Twelve with only nine piles.",
        layout: "Nine open cards start the piles. The other 43 cards are the stock.",
        tip: "Look for a pile of one card that fits somewhere: only an emptied pile brings the next card.",
        objective: "Win as soon as the last stock card is on the table. There are no foundations.",
        stock: "The stock cannot be drawn from. It fills each emptied pile at once with its next card.",
        moves: &[
            "Build the nine piles down by rank, whatever the suits.",
            "Only the top card of a pile can move, one at a time.",
            "An emptied pile gets the next card of the stock at once.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["automatic refills", "nine piles", "single cards", "no foundation"],
});
