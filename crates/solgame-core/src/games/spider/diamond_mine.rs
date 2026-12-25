use super::table::{Finish, Table, ANY_SUIT, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("diamond-mine", "Diamond Mine", None);

pub fn diamond_mine() -> Arc<GameSpec> {
    let mut spec = Table {
        run: ANY_SUIT,
        finish: Finish::Columns(SAME_SUIT),
        ..Table::spider(1, vec![(4, 1); 13])
    }
    .spec(IDENTITY);
    let home = ZoneSpec::new("foundation1", Foundation, Layout::Pile, (6, 0));
    spec.zones
        .push(home.capacity(13).fixed_suit(Suit::Diamonds));
    let up = Link::ANY
        .step(RankStep::AscendingWrap)
        .suits(SuitRule::Same);
    spec.rules
        .push(MoveRule::single(Tableau, Foundation, up, EmptyAccepts::Any));
    spec.course = Some(Course::DiamondsHome);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, diamond_mine, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Spider,
    rules: RuleText {
        summary: "Dig the diamonds out of thirteen columns and sort the other three suits.",
        layout: "Thirteen columns of four cards, each with only its last card open. The foundation for the diamonds starts empty.",
        objective: "Build the thirteen diamonds on the foundation, up from whichever comes first; an Ace goes on a King. Sort the other suits into three columns, each from King down to Ace.",
        stock: "All cards are dealt. There is no stock and no redeal.",
        moves: &[
            "Build the columns down by rank, whatever the suits. Runs that go down by rank move together.",
            "Diamonds can only go to the foundation. They never move to a column, and nothing is built on them.",
            "An empty column takes any card or run without diamonds.",
        ],
        tip: "The first diamond decides the order for all. Start with one whose followers you can reach.",
    },
    difficulty: Difficulty::Hard,
    tags: &["one foundation", "any suit", "no stock"],
});
