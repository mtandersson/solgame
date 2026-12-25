use super::the_last_monarch::monarch;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("the-last-monarch-ii", "The Last Monarch II", None);

pub fn the_last_monarch_ii() -> Arc<GameSpec> {
    let mut spec = monarch(IDENTITY, 2);
    spec.zones.push(ZoneSpec::stock((0, 0)));
    spec.deal.push(DealStep::REST);
    spec.refill = Some(RefillRule::one(Stock, Tableau));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, the_last_monarch_ii, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::FourByThirteen),
    family: Family::Reserves,
    rules: RuleText {
        summary: "The Last Monarch with two decks, and gaps that fill again.",
        layout: "Four rows of thirteen open cards. The other 52 cards are the stock. Four reserve places and the eight foundations are empty.",
        objective: "Bring 103 cards to the foundations, up in suit from the Ace. One King stays on the table.",
        stock: "The stock fills every gap on the table at once. It cannot be drawn from, and there is no redeal.",
        moves: &[
            "A card can capture the card to its left or right, above or below. It moves to the place of the captured card.",
            "A captured card goes to its foundation if it fits there, and otherwise to an empty reserve place. If it fits neither, you cannot capture it.",
            "A card in the reserve goes to its foundation when its turn comes.",
        ],
        tip: "While the stock lasts no capture leaves a gap. Use that time to bring the low cards home.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "capture", "grid", "automatic refills"],
});
