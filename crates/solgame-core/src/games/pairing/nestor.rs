use crate::games::prelude::*;
const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("nestor", "Nestor", None);
pub const NESTOR: &str = IDENTITY.key;

pub fn nestor() -> Arc<GameSpec> {
    let mut zones = ZoneSpec::columns(8).collect::<Vec<_>>();
    zones.extend(
        ZoneSpec::row("reserve", Reserve, Layout::Pile, 4, (0, 0))
            .map(|reserve| reserve.capacity(1)),
    );
    zones.push(ZoneSpec::new("discard", Discard, Layout::Pile, (0, 0)));
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::RankDistinctEightBySix { role: Tableau },
            DealStep::one_each(Reserve),
        ],
        rules: vec![],
        pair: Some(PairRule {
            matching: PairMatch::EqualRank,
            reach: PairReach::Any,
            single: SingleRemoval::Never,
            from: vec![Tableau, Reserve],
            to: Discard,
        }),
        win: WinRule::AllCardsIn(Discard),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, nestor, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::ReserveStrip),
    family: Family::Pairs,
    rules: RuleText {
        summary: "Find equal ranks among eight columns and four independent reserve cards.",
        layout: "Each column has six open cards with no repeated rank. Four other cards start individually available in the reserve.",
        tip: "Removing a pair of column tops exposes two cards. Reserve cards can be useful when the columns stop offering matches.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["equal ranks", "open tableau", "reserves", "no stock"],
});
