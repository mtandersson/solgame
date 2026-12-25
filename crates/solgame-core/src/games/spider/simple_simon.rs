use crate::games::prelude::*;
const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("simple-simon", "Simple Simon", None);
pub const SIMPLE_SIMON: &str = IDENTITY.key;

pub fn simple_simon() -> Arc<GameSpec> {
    let mut zones = ZoneSpec::columns(10).collect::<Vec<_>>();
    zones.extend(
        ZoneSpec::row("completed", Foundation, Layout::Pile, 4, (0, 0))
            .map(|pile| pile.capacity(13)),
    );

    let same_suit_down = Link::DOWN_IN_SUIT;
    let spec = GameSpec {
        zones,
        deal: vec![DealStep::open(Tableau, vec![8, 8, 8, 7, 6, 5, 4, 3, 2, 1])],
        rules: vec![MoveRule {
            from: Tableau,
            to: Tableau,
            max_run: MaxRun::UnlimitedWithEmptyBuffers,
            run: same_suit_down,
            onto: same_suit_down.suits(SuitRule::Any),
            empty: EmptyAccepts::Any,
        }],
        collect: Some(CollectRule {
            from: Tableau,
            to: Foundation,
            len: 13,
            link: same_suit_down,
            across: false,
        }),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, simple_simon, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Spider,
    rules: RuleText {
        summary: "Build down by rank, then assemble four full runs in suit.",
        layout: "All 52 cards start face up in ten columns, with heights 8, 8, 8, 7, 6, 5, 4, 3, 2 and 1.",
        tip: "When a run changes suit, each extra suited group needs a spare empty column. The destination does not count as spare.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one deck", "suited runs", "open tableau", "no stock"],
});
