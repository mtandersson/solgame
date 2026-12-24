use super::builders::{builds, game, homes, piles, stock_rest, suited, supply, up, ANY};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("phalanx", "Phalanx", None);

pub fn phalanx() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Waste};
    let mut spec = game(IDENTITY, 1);
    spec.zones = supply((0, 0), (0, 1));
    spec.zones.extend(homes((0..4).map(|row| (8, row)), true));
    let places = (0..3).flat_map(|row| (2..7).map(move |column| (column, row)));
    spec.zones
        .extend(piles(Reserve, "reserve", places, Some(1)));
    spec.deal = vec![up(Reserve), up(Waste), stock_rest()];
    spec.rules = builds(
        [Reserve, Waste],
        Foundation,
        suited(RankStep::Ascending),
        EmptyAccepts::Rank(Rank::Ace),
    );
    let never = Link {
        rank: RankStep::Never,
        ..ANY
    };
    spec.rules
        .extend(builds([Waste], Reserve, never, EmptyAccepts::Any));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, phalanx, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Fifteen open cards, whose places take new ones from the waste.",
        layout: "Fifteen open cards lie in three rows of five. One open card lies on the waste, the other 36 are the stock, and four foundations start empty.",
        tip: "Every place you fill with a high card stays filled for long. Let the waste carry the cards you will not need soon.",
        moves: &[
            "Put a card from the reserve or the top card of the waste on its foundation.",
            "The top card of the waste can also take any empty place in the reserve. Cards never move from place to place.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["fifteen places", "same suit", "one pass"],
    navigation: Navigation::Piles,
});
