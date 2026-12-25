use super::fourteen_out::fourteen_out;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("friday", "Friday", None);

pub fn friday() -> Arc<GameSpec> {
    let mut game = fourteen_out();
    let spec = Arc::make_mut(&mut game);
    spec.rename(IDENTITY);
    let discard = spec.zones.pop().expect("a discard pile");
    spec.zones.truncate(10);
    spec.zones.push(ZoneSpec::stock((0, 0)));
    spec.zones.extend(
        ZoneSpec::row("reserve", Reserve, Layout::Pile, 3, (1, 0))
            .map(|reserve| reserve.capacity(1)),
    );
    spec.zones.push(discard);
    spec.deal = vec![
        DealStep::one_each(Reserve),
        DealStep::open(Tableau, vec![3; 10]),
        DealStep::REST,
    ];
    let pair = spec.pair.as_mut().expect("pairs of fourteen");
    pair.matching = PairMatch::Sum(13);
    pair.single = SingleRemoval::Rank(Rank::King);
    pair.from.push(Reserve);
    spec.refill = Some(RefillRule::one(Stock, Reserve));
    spec.validate().expect("built-in Friday rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, friday, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Clear ten short columns and three cards beside the stock in pairs that add up to 13.",
        layout: "Ten columns hold three open cards each. Three more cards lie beside the stock as a reserve, and the other 19 are the stock.",
        tip: "Only the three reserve cards are replaced from the stock, so use them often to see more of it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum 13", "pairs", "automatic refill"],
});
