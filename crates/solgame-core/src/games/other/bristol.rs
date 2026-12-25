use crate::games::prelude::*;
const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bristol", "Bristol", None);
pub const BRISTOL: &str = IDENTITY.key;

pub fn bristol() -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::stock((0, 0))];
    zones.extend(ZoneSpec::row("waste", Waste, Layout::Pile, 3, (1, 0)));
    zones.extend(
        ZoneSpec::row("foundation", Foundation, Layout::Pile, 4, (4, 0))
            .map(|home| home.capacity(13)),
    );
    zones.extend(ZoneSpec::columns(8));
    let any = Link::ANY;
    let rules = [Tableau, Waste]
        .into_iter()
        .flat_map(|from| {
            [
                MoveRule::single(
                    from,
                    Tableau,
                    any.step(RankStep::Descending),
                    EmptyAccepts::None,
                ),
                MoveRule::single(
                    from,
                    Foundation,
                    any.step(RankStep::Ascending),
                    EmptyAccepts::Rank(Rank::Ace),
                ),
            ]
        })
        .collect();
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::open(Tableau, vec![3; 8]),
            DealStep::StableRankFirst {
                role: Tableau,
                rank: Rank::King,
            },
            DealStep::REST,
        ],
        rules,
        deal_row: Some(DealRowRule::to(Waste)),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bristol, CatalogDetails {
    desktop: DesktopProfile::columns(Strip::EightMultiWaste),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Build four mixed-suit foundations using the tops of three separate waste piles.",
        layout: "Eight columns start with three open cards each. Kings sit at the bottom of their own column.",
        tip: "Each waste has its own playable top. Check all three before covering useful cards with another draw.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three wastes", "any suit", "single cards", "no redeal"],
});
