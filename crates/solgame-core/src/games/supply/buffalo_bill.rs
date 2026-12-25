use super::builders::{builds, game, piles, suited, ANY};
use super::waste_heaps::both_ways;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("buffalo-bill", "Buffalo Bill", None);

pub fn buffalo_bill() -> Arc<GameSpec> {
    let mut spec = game(IDENTITY, 2);
    both_ways(&mut spec);
    spec.zones
        .extend(ZoneSpec::row("cell", Cell, Layout::Pile, 8, (0, 0)).map(|cell| cell.capacity(1)));
    spec.zones.extend(piles(
        Tableau,
        "tableau",
        (0..26).map(|i| (i % 13, 1 + i / 13)),
        None,
    ));
    spec.deal = vec![DealStep::BatchEach {
        role: Tableau,
        count: 4,
        face_up: true,
    }];
    spec.rules = builds([Tableau], Cell, ANY, EmptyAccepts::Any);
    spec.rules.extend(builds(
        [Tableau, Cell],
        Foundation,
        suited(RankStep::Ascending),
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.stock = None;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, buffalo_bill, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Fans,
    rules: RuleText {
        summary: "Twenty-six fans of four, eight cells and foundations that go both ways.",
        layout: "Two rows of thirteen fans of four open cards hold both decks. Eight cells and eight foundations start empty.",
        tip: "Nothing can be built on the fans, so fill a cell only when it lets you play a card home soon.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "eight cells", "up and down"],
});
