use std::sync::Arc;

use super::builders::{builds, checked, game, homes, piles, stock_rest, suited, supply, up};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, Layout, RankStep, Redeals, RefillRule, StockPolicy, ZoneRole,
    ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eagle-wing", "Eagle Wing", None);
pub const EAGLE_WING: &str = IDENTITY.key;

pub fn eagle_wing() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau, Waste};
    let mut spec = game(IDENTITY, 1);
    spec.zones = supply((0, 0), (1, 0));
    spec.zones
        .extend(homes([(3, 0), (4, 0), (5, 0), (6, 0)], true));
    spec.zones
        .push(ZoneSpec::new("reserve", Reserve, Layout::Pile, (4, 1)).manual_last_reveal());
    spec.zones.extend(piles(
        Tableau,
        "wing",
        [
            (0, 2),
            (1, 2),
            (2, 1),
            (3, 1),
            (5, 1),
            (6, 1),
            (7, 2),
            (8, 2),
        ],
        Some(3),
    ));
    spec.deal = vec![
        DealStep::FirstCardToSuitPile { role: Foundation },
        DealStep::BatchEach {
            role: Reserve,
            count: 13,
            face_up: false,
        },
        up(Tableau),
        up(Waste),
        stock_rest(),
    ];
    spec.rules = builds(
        [Tableau, Waste, Reserve],
        Tableau,
        suited(RankStep::DescendingWrap),
        EmptyAccepts::Any,
    );
    spec.rules.extend(builds(
        [Tableau, Waste, Reserve],
        Foundation,
        suited(RankStep::AscendingWrap),
        EmptyAccepts::SharedFoundationBase,
    ));
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(2),
    });
    spec.refill = Some(RefillRule {
        count: 1,
        from: Reserve,
        to: Tableau,
        fallback: None,
    });
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eagle_wing, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 160 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Refill the wings from a hidden reserve while you build home around a dealt rank.",
        layout: "One card sets the shared foundation rank. Eight wing piles have one open card each, the waste starts with one, and thirteen reserve cards start face down.",
        stock: "Draw one card to the waste. Up to two recycles are allowed.",
        tip: "You can turn the reserve only when its last card remains.",
        objective: "Build all 52 cards home in four suited rank cycles.",
        moves: &[
            "Move one card at a time down in the same suit, wrapping from Ace to King. A wing holds at most three cards.",
            "A gap is filled immediately from the reserve if possible. Refill turns only the card it moves, not the next reserve card.",
            "Select the reserve at one card remaining to turn it face up. It can then play to a wing or a suited home.",
            "Foundations start at the shared base rank, build up in suit and wrap from King to Ace.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["hidden reserve", "three-card capacity", "two recycles"],
    navigation: Navigation::Piles,
});
