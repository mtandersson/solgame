use super::builders::{deal_rows, renamed};
use crate::engine::klondike;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("ace-of-hearts", "Ace of Hearts", None);

pub fn ace_of_hearts() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::russian(), IDENTITY);
    deal_rows(&mut spec, DealStep::OpenStaircase(ZoneRole::Tableau));
    spec.zones.retain(|zone| zone.role != ZoneRole::Foundation);
    spec.zones.push(
        ZoneSpec::new("foundation1", ZoneRole::Foundation, Layout::Pile, (3, 0)).capacity(52),
    );
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto = Link {
                rank: RankStep::AscendingWrap,
                ..Link::ANY
            };
            rule.empty = EmptyAccepts::Card(Card {
                suit: Suit::Hearts,
                rank: Rank::Ace,
            });
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ace_of_hearts, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "All 52 cards go on a single foundation.",
        layout: "The seven columns hold one to seven open cards. The other 24 cards are the stock.",
        objective: "Build one foundation of all 52 cards. It starts with the Ace of hearts and goes up, whatever the suits, with an Ace on every King.",
        tip: "Sort the suits in the columns before you send much home. The cards you leave behind need something to lie on.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["yukon family", "one foundation", "stock rows"],
    navigation: Navigation::Piles,
});
