use super::escalator::escalator;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("elevator", "Elevator", None);

pub fn elevator() -> Arc<GameSpec> {
    let mut game = escalator();
    let spec = Arc::make_mut(&mut game);
    spec.rename(IDENTITY);
    spec.deal[0] = DealStep::OpenTails {
        role: ZoneRole::Pyramid,
        columns: (0..28).map(|card| (1, u8::from(card >= 21))).collect(),
    };
    spec.flip_exposed = true;
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, elevator, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Pyramids),
        activation: Activation::PlayOnClick,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Escalator where only the bottom row is open.",
        layout: "Twenty-eight cards form a pyramid of seven rows, with only the bottom row open. One card starts the waste and the other 23 are the stock.",
        tip: "Of two cards that fit, take the one that turns up a hidden card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["pyramid", "wrapping", "hidden cards"],
    navigation: Navigation::ExposedCards,
});
