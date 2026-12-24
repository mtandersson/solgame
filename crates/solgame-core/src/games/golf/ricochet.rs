use super::table::{Table, Target};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("ricochet", "Ricochet", None);

pub fn ricochet() -> Arc<GameSpec> {
    use ZoneRole::Pyramid;
    // Half cards from the left and the top edge: two bottom cards of each side,
    // then the three that lie on them, then the ring of twelve on top.
    const PLACES: [(u8, u8); 32] = [
        (4, 0),
        (6, 0),
        (10, 4),
        (10, 6),
        (6, 10),
        (4, 10),
        (0, 6),
        (0, 4),
        (3, 1),
        (5, 1),
        (7, 1),
        (9, 3),
        (9, 5),
        (9, 7),
        (7, 9),
        (5, 9),
        (3, 9),
        (1, 7),
        (1, 5),
        (1, 3),
        (2, 2),
        (4, 2),
        (6, 2),
        (8, 2),
        (8, 4),
        (8, 6),
        (8, 8),
        (6, 8),
        (4, 8),
        (2, 8),
        (2, 6),
        (2, 4),
    ];
    let mut spec = Table {
        decks: 1,
        columns: 0,
        height: 0,
        target: Target::Waste,
        wraps: true,
    }
    .spec(IDENTITY);
    let first = spec.zones.len();
    let zone = |card: usize| ZoneId((first + card) as u16);
    // The last card of the ring lies next to its first.
    let ring = |card: usize| 20 + card % 12;
    for (card, &(column, row)) in PLACES.iter().enumerate() {
        let (side, place) = (card / 2, card % 2);
        let covers = match card {
            0..8 => vec![zone(8 + 3 * side + place), zone(9 + 3 * side + place)],
            8..20 => vec![zone(ring(card - 8)), zone(ring(card - 7))],
            _ => vec![],
        };
        spec.zones.push(
            ZoneSpec::new(
                format!("wall{}", card + 1),
                Pyramid,
                Layout::Pile,
                (column, row + 1),
            )
            .capacity(1)
            .blocked_by(covers),
        );
    }
    spec.sides = (0..4)
        .map(|side| {
            let cards = [2 * side, 2 * side + 1].into_iter();
            cards
                .chain(8 + 3 * side..11 + 3 * side)
                .chain((3 * side..=3 * side + 3).map(ring))
                .map(zone)
                .collect()
        })
        .collect();
    spec.deal[0] = DealStep::OpenTails {
        role: Pyramid,
        columns: (0..32).map(|card| (1, u8::from(card >= 20))).collect(),
    };
    spec.flip_exposed = true;
    for rule in &mut spec.rules {
        rule.from = Pyramid;
    }
    spec.win = WinRule::ZonesEmpty(Pyramid);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ricochet, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Pyramids),
        activation: Activation::PlayOnClick,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Take down four walls, never two cards in a row from the same one.",
        layout: "Thirty-two cards form four walls around the table: two hidden cards at the back of each, three hidden ones before them, and a ring of twelve open cards that share the corners. One card starts the waste and the other 19 are the stock.",
        objective: "Clear all four walls.",
        moves: &[
            "Play an uncovered card on the waste if it is one rank higher or lower, whatever the suit. King and Ace are neighbours.",
            "The next card must come from another wall than the last one did, also after you turn a card from the stock. A corner card belongs to both of its walls.",
            "A card is uncovered when no other card lies on it. A hidden card turns up as soon as it is uncovered.",
        ],
        tip: "A corner card belongs to two walls, so after it only the other two are open to you. Take corners when both of those have a card that fits.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four walls", "wrapping", "hidden cards"],
    navigation: Navigation::ExposedCards,
});
