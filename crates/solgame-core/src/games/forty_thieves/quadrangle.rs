use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, RankStep, Redeals, ZoneRole};
use crate::games::klondike::table::{equal, validated, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("quadrangle", "Quadrangle", None);

pub fn quadrangle() -> Arc<GameSpec> {
    use ZoneRole::Foundation;
    // Only the first home gets a card.
    let mut homes = vec![(0, 0); 8];
    homes[0] = (1, 1);
    let base = DealStep::OpenTails {
        role: Foundation,
        columns: homes,
    };
    let opening = std::iter::once(base).chain(equal(12, 3, 3)).collect();
    let table = Table {
        opening,
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        refill: true,
        ..Table::new(
            2,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    };
    let mut spec = table.spec(IDENTITY);
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Foundation) {
        rule.onto.rank = RankStep::AscendingWrap;
        rule.empty = EmptyAccepts::FoundationBase;
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quadrangle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Corona where the first card dealt decides how the foundations begin.",
        layout: "One card starts the first foundation, and its rank starts them all. Twelve columns hold three open cards each. The other 67 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "Find the seven other starting cards before you plan anything else.",
        objective: "Build eight suited foundations up from the starting rank, two in each suit. The Ace follows the King.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Move single cards only, never a run.",
            "An empty column takes the top of the waste at once, or of the stock if there is no waste. When both have run out, any single card fits.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "shared base rank", "automatic refill"],
    navigation: Navigation::Piles,
});
