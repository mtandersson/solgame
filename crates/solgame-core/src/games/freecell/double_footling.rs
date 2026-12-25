use super::cell_builders::cell;
use super::footling::footling;
use crate::games::prelude::*;
use std::num::NonZeroU8;
use ZoneRole::Foundation;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-footling", "Double Footling", None);

pub fn double_footling() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(footling());
    spec.rename(IDENTITY);
    spec.decks = 2;
    let of = |role| move |zone: &ZoneSpec| zone.role == role;
    let mut home = spec.zones.iter().find(|zone| of(Foundation)(zone)).cloned();
    let home = home.as_mut().expect("Footling has a foundation");
    home.capacity = Some(104);
    home.rank_groups = NonZeroU8::new(8);
    home.grid.0 += 1;
    spec.zones = ZoneSpec::columns(10).collect();
    spec.zones.extend((0..5).map(|i| cell(i, false)));
    spec.zones.push(home.clone());
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_footling, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Eight cards of each rank go home before the next rank can start.",
        layout: "The deck is dealt to ten open columns of ten or eleven cards. Five cells and one foundation are empty.",
        objective: "Move all 104 cards to one foundation, eight of each rank from Ace through King. Suits do not matter.",
        tip: "Look for where the eight Aces and Twos lie before the first move. The deepest one sets the pace.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "eight of each rank", "one foundation", "five cells"],
    navigation: Navigation::Piles,
});
