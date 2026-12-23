use std::sync::Arc;

use super::builders::{finish, home, link, one, stock_game};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, GameSpec, Layout, RankAdvance, RankStep, RefillRule, SuitRule, ZoneRole, ZoneSpec,
};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("odd-and-even", "Odd and Even", None);
pub const ODD_AND_EVEN: &str = IDENTITY.key;

pub fn odd_and_even() -> Arc<GameSpec> {
    let mut spec = stock_game(IDENTITY, 2, 1);
    spec.zones[0].grid = (0, 1);
    spec.zones[1].grid = (1, 1);
    for (n, suit) in Suit::ALL.into_iter().cycle().take(8).enumerate() {
        let base = if n < 4 { Rank::Ace } else { Rank::Two };
        spec.zones.push(
            home(
                n,
                base,
                link(RankStep::Advance(RankAdvance::Two), SuitRule::Same),
                13,
                (n as u8 + 1, 0),
            )
            .fixed_suit(suit),
        );
    }
    spec.zones.extend((0..9).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            ZoneRole::Reserve,
            Layout::Pile,
            (3 + i % 3, i / 3 + 1),
        )
        .capacity(1)
    }));
    spec.deal = vec![
        DealStep::OneEach {
            role: ZoneRole::Reserve,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    spec.rules.extend([
        one(
            ZoneRole::Reserve,
            ZoneRole::Foundation,
            link(RankStep::Never, SuitRule::Any),
        ),
        one(
            ZoneRole::Waste,
            ZoneRole::Foundation,
            link(RankStep::Never, SuitRule::Any),
        ),
        one(
            ZoneRole::Waste,
            ZoneRole::Reserve,
            link(RankStep::Never, SuitRule::Any),
        ),
    ]);
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Waste,
        to: ZoneRole::Reserve,
        fallback: Some(ZoneRole::Stock),
    });
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, odd_and_even, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 120 }), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Build suited foundations in two-rank jumps, feeding them from nine open reserves.",
        layout: "Nine reserve slots each start with one open card. Each suit has an Ace-start and a Two-start foundation.",
        stock: "Turn one card at a time to the waste, with one recycle. A vacated reserve slot takes a card from the waste first, otherwise it takes from stock.",
        tip: "Moving a reserve card can pull the current waste card into its place.",
        objective: "Move all 104 cards to their suited foundations.",
        moves: &[
            "Advance by two ranks in suit: King goes to Two and Queen goes to Ace. Ace-start homes end at Queen; Two-start homes end at King.",
            "Play top cards from the reserve or waste. Reserve slots do not stack.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "rank steps", "reserve refill"],
    navigation: Navigation::Piles,
});
