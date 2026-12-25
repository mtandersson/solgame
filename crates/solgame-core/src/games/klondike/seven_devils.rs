use crate::games::klondike::table::{Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("seven-devils", "Seven Devils", None);

pub fn seven_devils() -> Arc<GameSpec> {
    let mut spec = Table {
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        takeback: true,
        ..Table::new(
            2,
            7,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(IDENTITY);
    use ZoneRole::{Foundation, Reserve};
    spec.zones.extend((0..7).map(|i| {
        let name = format!("reserve{}", i + 1);
        ZoneSpec::new(name, Reserve, Layout::Pile, (i, 2))
    }));
    spec.deal.insert(
        1,
        DealStep::OneEach {
            role: Reserve,
            face_up: true,
        },
    );
    spec.rules.push(MoveRule {
        from: Reserve,
        to: Foundation,
        max_run: MaxRun::One,
        run: SAME_SUIT,
        onto: Link {
            rank: RankStep::Ascending,
            ..SAME_SUIT
        },
        empty: EmptyAccepts::Rank(Rank::Ace),
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, seven_devils, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Seven cards lie aside until their foundation is ready for them.",
        layout: "Seven columns hold one to seven cards, each with only its last card open. Seven open cards, the devils, lie beside them. The other 69 cards are the stock.",
        moves: &[
            "Build the columns down in alternating colours, one card at a time. Any card can fill an empty column.",
            "A devil can only go to a foundation. Nothing can be put in its place.",
            "The top card of a foundation can go back to a column where it fits.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "The devils decide the game. Find the lowest one of each suit and dig for the cards that come before it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "single cards", "reserves", "no redeal"],
    navigation: Navigation::Piles,
});
