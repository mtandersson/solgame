use std::sync::Arc;

use super::classic::bakers_dozen;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::{EmptyAccepts, GameId, GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("portuguese-solitaire", "Portuguese Solitaire", None);
pub const PORTUGUESE_SOLITAIRE: &str = IDENTITY.key;

pub fn portuguese_solitaire() -> Arc<GameSpec> {
    let mut game = bakers_dozen();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.deal.truncate(1);
    for rule in spec
        .rules
        .iter_mut()
        .filter(|rule| rule.to == ZoneRole::Tableau)
    {
        rule.empty = EmptyAccepts::Rank(Rank::King);
    }
    let mut return_to_tableau = spec.rules[0];
    return_to_tableau.from = ZoneRole::Foundation;
    spec.rules.push(return_to_tableau);
    spec.validate().expect("valid Portuguese Solitaire");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    portuguese_solitaire,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::ThirteenHomes),
            ..DesktopProfile::DEFAULT
        },
        family: Family::BakersDozen,
        rules: RuleText {
            summary: "Build down by rank and reserve vacancies for Kings.",
            layout: "Thirteen open columns of four cards, dealt without rearranging Kings.",
            stock: "All cards start on the table; there is no stock.",
            tip: "An empty column gives an exposed King somewhere to go.",
            objective: FOUNDATIONS,
            moves: &[
                "Move one card onto a card exactly one rank higher, regardless of suit or colour.",
                "Only a King fills an empty column.",
                "Build up in suit from Ace. A foundation top can return to a legal column.",
            ],
        },
        difficulty: Difficulty::Moderate,
        tags: &["open tableau", "one card at a time"],
        navigation: Navigation::Piles,
    },
);
