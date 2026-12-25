use crate::games::prelude::*;
use crate::games::shapes::builders::Shape;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("three-fir-trees", "Three Fir-trees", None);

pub fn three_fir_trees() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(0, (0., 3.75), (1., 3.75));
    for tree in 0..3_u8 {
        // Single cards take turns with pairs, and each lies on the ones of the row before.
        let place = |row: u8| {
            let left = 2.5 * f32::from(tree) + if row.is_multiple_of(2) { 0.5 } else { 0. };
            (0..=row % 2).map(move |i| (left + f32::from(i), f32::from(row) / 4.))
        };
        let name = format!("tree{}-", tree + 1);
        let cards = shape.piles(&name, Tableau, Layout::Pile, (0..11).flat_map(place));
        for (at, card) in cards.iter().enumerate() {
            let above = match at % 3 {
                0 => at + 1..at + 3,
                1 => at + 2..at + 3,
                _ => at + 1..at + 2,
            };
            let zone = &mut shape.0.zones[card.index()];
            zone.capacity = Some(1);
            zone.blocked_by = cards.get(above).unwrap_or_default().to_vec();
        }
    }
    shape.0.deal = vec![DealStep::one_each(Tableau), DealStep::one_each(Waste)];
    let beside = Link::ANY.step(RankStep::Adjacent);
    shape.singles(&[Tableau], Waste, beside, EmptyAccepts::None);
    shape.0.win = WinRule::ZonesEmpty(Tableau);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, three_fir_trees, CatalogDetails {
    desktop: DesktopProfile {
        activation: Activation::PlayOnClick,
        ..DesktopProfile::grid(Grid::Placed)
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Golf with three trees to fell, card by card from the foot.",
        layout: "Three trees of sixteen open cards each, in rows of one and two cards that overlap. One open card lies beside the stock of 55.",
        objective: "Clear the three trees.",
        moves: &[
            "Play a free card on the waste if it is one rank higher or lower than the top card there, whatever the suits. King and Ace are not neighbours.",
            "A card is free when no other card lies on it. At first only the lowest card of each tree is.",
        ],
        tip: "The single cards hold up everything above them. Try to end each run on one of those.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "adjacent ranks", "overlapping cards"],
});
