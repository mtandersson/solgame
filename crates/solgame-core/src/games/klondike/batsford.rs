use super::double_klondike::double_klondike;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("batsford", "Batsford", None);
pub const BATSFORD: &str = IDENTITY.key;

pub fn batsford() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(double_klondike());
    spec.rename(IDENTITY);
    spec.stock = Some(StockPolicy::new(1, Redeals::Limited(0)));
    spec.zones
        .push(ZoneSpec::new("tableau10", Tableau, Layout::FanDown, (9, 1)));
    spec.zones
        .push(ZoneSpec::new("reserve", Reserve, Layout::Pile, (10, 0)).capacity(3));
    let same_rank = Link::ANY.step(RankStep::Equal);
    // Empty reserve takes a king, and the same-rank link preserves that
    // invariant until the last king has been removed.
    for from in [Tableau, Waste] {
        spec.rules.push(MoveRule {
            from,
            to: Reserve,
            max_run: MaxRun::One,
            run: same_rank,
            onto: same_rank,
            empty: EmptyAccepts::Rank(Rank::King),
        });
    }
    let exits: Vec<_> = spec
        .rules
        .iter()
        .filter(|rule| rule.from == Waste && matches!(rule.to, Tableau | Foundation))
        .map(|rule| MoveRule {
            from: Reserve,
            ..*rule
        })
        .collect();
    spec.rules.extend(exits);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, batsford, CatalogDetails {
    desktop: DesktopProfile::columns(Strip::TenReserve),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build with two decks and park extra Kings in a three-card reserve.",
        layout: "Ten columns start with one to ten cards, only their tips exposed. There are eight empty foundations, a King's reserve, and 49 stock cards.",
        tip: "The last King stored is the first one you can take out. Keep that in mind when choosing which King to park.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "alternating colors", "king reserve", "no redeal"],
});
