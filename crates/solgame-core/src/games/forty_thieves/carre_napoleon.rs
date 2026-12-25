use crate::games::klondike::table::{Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("carre-napoleon", "Carre Napoleon", None);

pub fn carre_napoleon() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    Table {
        opening: vec![
            DealStep::RanksToPiles {
                role: Foundation,
                ranks: vec![Rank::Ace; 8],
            },
            DealStep::RowsSendingHome {
                role: Tableau,
                rows: 4,
                sent: SentHome::AfterRow,
            },
        ],
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
        ..Table::new(
            2,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, carre_napoleon, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Forty Thieves with a good start: cards go home while you deal.",
        layout: "The eight Aces start the foundations. Four rows are dealt open to twelve columns, and after each row every card at the end of a column that fits a foundation goes there. The other 48 cards are the stock.",
        tip: "Only Kings fill empty columns, so do not hurry to clear one before you have a King for it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "build in suit", "kings only", "open"],
    navigation: Navigation::Piles,
});
