use super::builders::with_decks;
use super::classic::canfield;
use crate::games::klondike::table::ANY_SUIT;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("the-plot", "The Plot", None);

pub fn the_plot() -> Arc<GameSpec> {
    let mut spec = with_decks(canfield(), IDENTITY, 2, 12, 13);
    spec.stock = Some(StockPolicy::new(1, Redeals::Limited(0)));
    spec.refill = None;
    spec.rules
        .retain(|rule| (rule.from, rule.to) != (Reserve, Tableau));
    for rule in &mut spec.rules {
        rule.max_run = MaxRun::One;
        if rule.to == Foundation {
            rule.onto.suit = SuitRule::Any;
            continue;
        }
        rule.onto = ANY_SUIT.step(RankStep::DescendingWrap);
        rule.run = rule.onto;
        rule.empty = match rule.from {
            Waste => EmptyAccepts::BaseUntilFull,
            _ => EmptyAccepts::None,
        };
    }
    let homes = spec.zones_of(Foundation);
    for home in &homes[1..] {
        spec.zones[home.index()].opens_after = Some(homes[0]);
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, the_plot, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Canfield,
    rules: RuleText {
        summary: "Nothing else gets going until the first foundation holds all its thirteen cards.",
        layout: "Thirteen cards form the reserve with only the top one open. One card starts the first foundation and sets the rank for all eight. Twelve columns hold one open card each. The other 78 cards are the stock.",
        objective: "Build eight foundations up from the rank of the first one, whatever the suits. The Ace comes after the King.",
        moves: &[
            "Until the first foundation is full, no other foundation can be started.",
            "Build the columns down whatever the suit, one card at a time. A King goes on an Ace.",
            "An empty column takes a card from the waste only. Until the first foundation is full, it has to be of the rank that the foundations start on.",
            "The top card of the reserve can only go to a foundation.",
        ],
        tip: "Everything hangs on the first foundation. Build its next ranks on the columns so that they come off in order.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "any suit", "reserve", "one foundation first"],
});
