use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Layout, Link, MaxRun, RankStep, SuitRule, ZoneRole,
    ZoneSpec,
};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("floradora", "Floradora", None);
pub const FLORADORA: &str = IDENTITY.key;

pub fn floradora() -> Arc<GameSpec> {
    let mut game = classic_stock_game(
        IDENTITY,
        (6, 6),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        },
        MaxRun::One,
        false,
    );
    let spec = Arc::make_mut(&mut game);
    for (i, zone) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == ZoneRole::Foundation)
        .enumerate()
    {
        zone.fixed_suit = Some(Suit::ALL[i % 4]);
        zone.capacity = Some(12);
    }
    for column in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == ZoneRole::Tableau)
    {
        column.grid.0 += 3;
    }
    spec.zones.push(
        ZoneSpec::new("kings", ZoneRole::Foundation, Layout::Pile, (0, 1))
            .capacity(8)
            .empty_override(EmptyAccepts::Rank(Rank::King))
            .onto_override(Link {
                rank: RankStep::Equal,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            }),
    );
    spec.validate().expect("valid Floradora rules");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    floradora,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Build down with single cards and send the Kings to their own home.",
            layout: "Six columns of six open cards; 68 cards in the stock.",
            stock: "Draw one card at a time; the waste cannot be turned over.",
            tip: "Clear a column to make space for a difficult top card.",
            objective:
                "Build eight suited Ace-to-Queen foundations and place all eight Kings together.",
            moves: &[
                "Move one card onto the next higher rank in any suit, or into an empty column.",
                "Only the top waste card can be played. Foundation cards stay where they are.",
            ],
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "draw one", "foundation building"],
        navigation: Navigation::Piles,
    },
);
