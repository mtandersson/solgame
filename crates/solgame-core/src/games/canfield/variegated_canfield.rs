use std::sync::Arc;

use super::builders::{finish, with_decks};
use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, Redeals, StockPolicy, ZoneRole};
use crate::games::large::start_with_aces;
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("variegated-canfield", "Variegated Canfield", None);

pub fn variegated_canfield() -> Arc<GameSpec> {
    let mut spec = with_decks(canfield(), IDENTITY, 2, 5, 13);
    // The Aces take the place of the card that sets the base rank.
    spec.deal.remove(1);
    start_with_aces(&mut spec);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.empty = EmptyAccepts::Rank(Rank::Ace);
            rule.onto.rank = RankStep::Ascending;
        } else {
            rule.onto.rank = RankStep::Descending;
            rule.run.rank = RankStep::Descending;
        }
    }
    spec.stock = Some(StockPolicy {
        draw: 3,
        redeals: Redeals::Limited(2),
    });
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    variegated_canfield,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Two-deck Canfield that starts from the eight Aces and allows three passes.",
            layout: "The eight Aces start the foundations. Thirteen cards form the reserve with only the top one open, and five columns start with one card each. The other 78 cards are the stock.",
            tip: "Only three passes: before you turn the waste over, look for a card in the columns that opens another in the waste.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["two decks", "reserve", "dealt aces", "two redeals"],
        navigation: Navigation::Piles,
    },
);
