use super::builders::link;
use super::two_way::{columns, filled_from, finished, kind, onto_columns, table, Supply, BY_TWO};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("mount-olympus", "Mount Olympus", None);

pub fn mount_olympus() -> Arc<GameSpec> {
    olympus(IDENTITY, 1, EmptyAccepts::Any)
}

/// Nine columns of this height, with evens and odds at home.
pub(super) fn olympus(identity: BuiltinIdentity, height: u8, empty: EmptyAccepts) -> Arc<GameSpec> {
    use ZoneRole::{Stock, Tableau};
    let down = link(RankStep::DescendingByTwo, SuitRule::Same);
    let mut spec = table(
        identity,
        2,
        Supply::Rows,
        [kind(2, Rank::Ace, BY_TWO, 7), kind(2, Rank::Two, BY_TWO, 6)],
    );
    columns(&mut spec, 9, 9, height, height);
    spec.rules.push(MoveRule {
        max_run: MaxRun::Unlimited,
        run: down,
        ..onto_columns(Tableau, down, empty)
    });
    spec.refill = filled_from(Stock, None);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, mount_olympus, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Everything goes by twos, until Kings and Queens rule the sixteen foundations.",
        layout: "All Aces and Twos start the foundations. Nine columns hold one open card each, and the other 79 cards are the stock.",
        tip: "Each empty column brings a new card. Join runs to empty as many as you can before you deal the next row.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "rank steps", "stock rows"],
    navigation: Navigation::Piles,
}).also_called(&["Olympus"]);
