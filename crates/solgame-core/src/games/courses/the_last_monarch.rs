use super::builders::line;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("the-last-monarch", "The Last Monarch", None);

pub fn the_last_monarch() -> Arc<GameSpec> {
    monarch(IDENTITY, 1).finish()
}

/// Four rows of thirteen cards, and two decks' worth of homes if there are two.
pub(super) fn monarch(identity: BuiltinIdentity, decks: u8) -> GameSpec {
    let row = |role, name: &str, count: u8, x: u8, y: u8| -> Vec<ZoneSpec> {
        let zone = |i| {
            let name = format!("{name}{}", i + 1);
            ZoneSpec::new(name, role, Layout::Pile, (x + i % 13, y + i / 13))
        };
        (0..count).map(zone).collect()
    };
    let mut zones = row(Tableau, "tableau", 52, 0, 1);
    zones.extend(row(Reserve, "reserve", 4, 1, 0));
    for zone in &mut zones {
        zone.capacity = Some(1);
    }
    let homes = row(Foundation, "foundation", 4 * decks, 11 - 3 * decks, 0);
    let homes = homes.into_iter().zip(Suit::ALL.into_iter().cycle());
    zones.extend(homes.map(|(home, suit)| home.fixed_suit(suit).capacity(13)));
    let up = Link::ANY.step(RankStep::Ascending).suits(SuitRule::Same);
    GameSpec {
        decks,
        zones,
        deal: vec![DealStep::one_each(Tableau)],
        rules: vec![
            line(Tableau, Tableau, RankStep::Any, EmptyAccepts::None),
            MoveRule {
                onto: up,
                ..line(
                    Reserve,
                    Foundation,
                    RankStep::Any,
                    EmptyAccepts::Rank(Rank::Ace),
                )
            },
        ],
        course: Some(Course::Captures),
        win: WinRule::CountIn {
            role: Foundation,
            count: 52 * u16::from(decks) - 1,
        },
        ..GameSpec::named(identity)
    }
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, the_last_monarch, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::FourByThirteen),
        activation: Activation::SelectThenPlace,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Every card on the table can capture a neighbour, until one King is left.",
        layout: "All 52 cards lie open in four rows of thirteen. Four reserve places and the four foundations are empty.",
        objective: "Bring 51 cards to the foundations, up in suit from the Ace. One King stays on the table.",
        stock: "All cards are dealt. There is no stock and no redeal.",
        moves: &[
            "A card can capture the card to its left or right, above or below. It moves to the place of the captured card and leaves a gap behind.",
            "A captured card goes to its foundation if it fits there, and otherwise to an empty reserve place. If it fits neither, you cannot capture it.",
            "A card in the reserve goes to its foundation when its turn comes.",
        ],
        tip: "No gap is ever filled again, so never cut the table into two islands. A capture that sends a card straight home costs no reserve place.",
    },
    difficulty: Difficulty::Hard,
    tags: &["capture", "grid", "all cards open"],
})
.also_called(&["Der letzte Monarch"]);
