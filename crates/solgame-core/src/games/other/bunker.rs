use super::trusty_twelve::trusty;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bunker", "Bunker", None);

pub fn bunker() -> Arc<GameSpec> {
    let up = Link::ANY.step(RankStep::Ascending);
    let mut spec = trusty(IDENTITY, 8, up);
    spec.zones
        .push(ZoneSpec::new("waste", Waste, Layout::Pile, (1, 0)));
    let rule = |from| MoveRule {
        run: up,
        max_run: MaxRun::Unlimited,
        ..MoveRule::single(from, Tableau, up, EmptyAccepts::Any)
    };
    spec.rules = vec![
        rule(Tableau),
        MoveRule::single(Waste, Tableau, up, EmptyAccepts::Any),
    ];
    spec.refill = None;
    spec.stock = Some(StockPolicy::new(1, Redeals::Limited(0)));
    spec.win = WinRule::AllCardsIn(Tableau);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bunker, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Bring the whole deck to eight piles that are built up.",
        layout: "Eight open cards start the piles. The other 44 cards are the stock.",
        objective: "Bring all 52 cards to the eight piles. There are no foundations.",
        tip: "Nothing goes on a King, so give Kings the end of a long run. Join runs to empty a pile for the waste.",
        moves: &[
            "Build the eight piles up by rank, whatever the suits. Runs that go up by rank move together.",
            "The top card of the waste can go on a pile.",
            "An empty pile takes any card or run.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["eight piles", "runs move", "one pass", "no foundation"],
});
