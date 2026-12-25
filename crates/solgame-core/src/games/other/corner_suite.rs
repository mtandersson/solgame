use crate::games::prelude::*;
const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("corner-suite", "Corner Suite", None);
pub const CORNER_SUITE: &str = IDENTITY.key;

pub fn corner_suite() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("waste", Waste, Layout::Pile, (1, 0)),
    ];
    zones.extend(
        ZoneSpec::row("foundation", Foundation, Layout::Pile, 4, (2, 0))
            .map(|home| home.capacity(13)),
    );
    zones.extend(ZoneSpec::columns(9));
    let down = Link::ANY.step(RankStep::Descending);
    let up_suited = Link::UP_IN_SUIT;
    let rules = [(Tableau, EmptyAccepts::None), (Waste, EmptyAccepts::Any)]
        .into_iter()
        .flat_map(|(from, empty)| {
            [
                MoveRule {
                    from,
                    to: Tableau,
                    max_run: MaxRun::One,
                    run: down,
                    onto: down,
                    empty,
                },
                MoveRule {
                    from,
                    to: Foundation,
                    max_run: MaxRun::One,
                    run: up_suited,
                    onto: up_suited,
                    empty: EmptyAccepts::Rank(Rank::Ace),
                },
            ]
        })
        .collect();
    let spec = GameSpec {
        zones,
        deal: vec![DealStep::REST],
        rules,
        stock: Some(StockPolicy::new(1, Redeals::Limited(0))),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, corner_suite, CatalogDetails {
    desktop: DesktopProfile::columns(Strip::NineNumbered),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Build nine columns from an entirely undealt deck.",
        layout: "Nine columns and four foundations start empty. All 52 cards begin face down in the stock.",
        tip: "A gap gives the waste a new home, but you cannot move a tableau card into it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["empty tableau", "single cards", "draw one", "no redeal"],
});
