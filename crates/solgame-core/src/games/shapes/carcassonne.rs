use super::builders::{row, tree};
use crate::games::prelude::*;
use ZoneRole::{Foundation, Reserve, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("carcassonne", "Carcassonne", None);

pub fn carcassonne() -> Arc<GameSpec> {
    let mut shape = tree(IDENTITY);
    let up = shape.homes(Rank::Ace, RankStep::Ascending, 13, row(4, (1., 0.)));
    let down = shape.homes(Rank::King, RankStep::Descending, 13, row(4, (5., 0.)));
    shape.start_homes(&up, Rank::Ace);
    shape.start_homes(&down, Rank::King);
    shape.0.deal.push(DealStep::RanksToPiles {
        role: Tableau,
        ranks: [[Rank::Ace; 4], [Rank::King; 4]].concat(),
    });
    shape.deal(Reserve, vec![1; 16], 1);
    shape.0.deal.push(DealStep::RowsSendingHome {
        role: Tableau,
        rows: 9,
        sent: SentHome::AfterRow,
    });
    let beside = Link {
        rank: RankStep::Adjacent,
        ..Link::ANY
    };
    shape.singles(&[Tableau, Reserve], Tableau, beside, EmptyAccepts::None);
    shape.play_home(&[Tableau, Reserve, Foundation]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, carcassonne, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "All cards are in sight, and an empty column stays empty.",
        layout: "An Ace and a King of each suit start the foundations. The other Aces and Kings lie at the bottom of eight columns, and sixteen open cards lie across each other in the middle. The rest is dealt to the columns in nine rows, and after each row every card that fits a foundation goes there.",
        objective: "Build four foundations up in suit from Ace to King and four down in suit from King to Ace.",
        moves: &[
            "Build the columns up or down, whatever the suits, one card at a time. Empty columns stay empty.",
            "A card in the middle can be played once no other card lies across it. Nothing is put on it.",
            "The top card of a foundation can go to the other one of its suit that takes it.",
        ],
        tip: "Two foundations of a suit can meet anywhere. Move cards between them to let the next one in.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "open", "both ways", "foundation transfers", "no stock"],
    navigation: Navigation::Piles,
});
