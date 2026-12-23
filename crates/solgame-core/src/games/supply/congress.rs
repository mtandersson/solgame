use std::sync::Arc;

use super::builders::{builds, checked, game, homes, piles, stock_rest, suited, supply, up, ANY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Link, RankStep, RefillRule, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("congress", "Congress", None);
pub const CONGRESS: &str = IDENTITY.key;

pub fn congress() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Tableau, Waste};
    let mut spec = game(IDENTITY, 2);
    spec.zones = supply((0, 0), (1, 0));
    spec.zones.extend(homes(
        [
            (4, 0),
            (4, 1),
            (4, 2),
            (4, 3),
            (5, 0),
            (5, 1),
            (5, 2),
            (5, 3),
        ],
        true,
    ));
    spec.zones.extend(piles(
        Tableau,
        "tableau",
        [
            (3, 0),
            (6, 0),
            (3, 1),
            (6, 1),
            (3, 2),
            (6, 2),
            (3, 3),
            (6, 3),
        ],
        None,
    ));
    spec.deal = vec![up(Tableau), up(Waste), stock_rest()];
    spec.rules = builds(
        [Tableau, Waste],
        Tableau,
        Link {
            rank: RankStep::Descending,
            ..ANY
        },
        EmptyAccepts::None,
    );
    spec.rules.extend(builds(
        [Tableau, Waste],
        Foundation,
        suited(RankStep::Ascending),
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.refill = Some(RefillRule {
        from: Waste,
        to: Tableau,
        fallback: Some(Stock),
    });
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, congress, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 120 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Keep eight single-card starts moving as the supply repairs gaps.",
        layout: "Two decks deal one card to each tableau pile and one to the waste. Eight suited foundations start empty.",
        stock: "Draw one card to the waste. There is no redeal.",
        tip: "The next refill takes the waste top before touching the stock.",
        objective: "Build all 104 cards home in eight suited Ace-to-King piles.",
        moves: &[
            "Move one card at a time down by rank in any suit.",
            "When a tableau pile empties, fill it automatically from waste, or from the stock if the waste is empty.",
            "You cannot use a gap to park a card; a card placed in a foundation stays there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "priority refill", "single moves"],
    navigation: Navigation::Piles,
}).also_called(&["President’s Cabinet"]);
