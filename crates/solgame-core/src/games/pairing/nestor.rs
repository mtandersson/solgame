use crate::games::prelude::*;
const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("nestor", "Nestor", None);
pub const NESTOR: &str = IDENTITY.key;

pub fn nestor() -> Arc<GameSpec> {
    distinct_columns(IDENTITY, 1, 8, 6).finish()
}

/// Columns without equal ranks, and four open cards beside them.
pub(super) fn distinct_columns(
    identity: BuiltinIdentity,
    decks: u8,
    columns: u8,
    height: u8,
) -> GameSpec {
    let mut zones = ZoneSpec::columns(columns).collect::<Vec<_>>();
    zones.extend(
        ZoneSpec::row("reserve", Reserve, Layout::Pile, 4, (0, 0))
            .map(|reserve| reserve.capacity(1)),
    );
    zones.push(ZoneSpec::new("discard", Discard, Layout::Pile, (0, 0)));
    GameSpec {
        decks,
        zones,
        deal: vec![
            DealStep::RankDistinctColumns {
                role: Tableau,
                height,
            },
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
        ..GameSpec::named(identity)
    }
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
