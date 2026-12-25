use super::dolphin::with_cells;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("beacon", "Beacon", None);

pub fn beacon() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(with_cells(IDENTITY, 1, 0, vec![4; 8]));
    spec.zones.push(ZoneSpec::stock((0, 0)));
    spec.deal.push(DealStep::REST);
    let down = Link::ANY.step(RankStep::DescendingWrap);
    spec.rules
        .retain(|rule| rule.from == Tableau && rule.to == Foundation);
    spec.rules.push(MoveRule {
        run: down,
        max_run: MaxRun::Unlimited,
        ..MoveRule::single(Tableau, Tableau, down, EmptyAccepts::Any)
    });
    spec.refill = Some(RefillRule::one(Stock, Tableau));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, beacon, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Golf,
    rules: RuleText {
        summary: "One foundation up through all 52 cards, from columns that you build on.",
        layout: "Eight open columns of four cards. The other 20 cards are the stock, and the only foundation starts empty.",
        objective: "Bring all 52 cards onto one foundation, up by one rank at a time, whatever the suits. Any card can start it, and an Ace goes on a King.",
        tip: "Each emptied column brings one card from the stock, so empty short columns early.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one foundation", "wrapping", "automatic refills"],
});
