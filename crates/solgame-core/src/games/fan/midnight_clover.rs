use std::sync::Arc;

use super::box_fan::box_fan;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameId, GameSpec, ZoneRole};
use crate::games::klondike::table::SAME_SUIT;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("midnight-clover", "Midnight Clover", None);

pub fn midnight_clover() -> Arc<GameSpec> {
    let mut game = box_fan();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    // Two rows of eight leave room to pick a covered card.
    let (mut column, mut home) = (0, 2);
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Tableau {
            zone.grid = (column % 8, 1 + column / 8);
            column += 1;
        } else {
            zone.grid = (home, 0);
            home += 1;
        }
    }
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.onto = SAME_SUIT;
            rule.run = SAME_SUIT;
        }
    }
    spec.rules.retain(|rule| rule.from != ZoneRole::Foundation);
    spec.raise_buried = true;
    spec.validate().expect("valid Midnight Clover");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, midnight_clover, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Box Fan in suit, where one covered card may come to the top.",
        layout: "The four Aces start the foundations. The other 48 cards form sixteen open fans of three.",
        tip: "Save the one raise for a low card under a King, or for the last card that blocks a suit.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["fans", "in suit", "one raise"],
    navigation: Navigation::Piles,
});
