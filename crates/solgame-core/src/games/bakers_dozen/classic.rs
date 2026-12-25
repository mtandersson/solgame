use crate::games::prelude::*;
const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bakers-dozen", "Baker's Dozen", None);
pub const BAKERS_DOZEN: &str = IDENTITY.key;

pub fn bakers_dozen() -> Arc<GameSpec> {
    let mut zones = ZoneSpec::columns(13).collect::<Vec<_>>();
    zones.extend(Suit::ALL.into_iter().enumerate().map(|(pile, suit)| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            Foundation,
            Layout::Pile,
            (pile as u8, 0),
        )
        .capacity(13)
        .fixed_suit(suit)
    }));

    let run = Link::ANY;
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::open(Tableau, vec![4; 13]),
            DealStep::StableRankFirst {
                role: Tableau,
                rank: Rank::King,
            },
        ],
        rules: vec![
            MoveRule {
                from: Tableau,
                to: Tableau,
                max_run: MaxRun::One,
                run,
                onto: run.step(RankStep::Descending),
                empty: EmptyAccepts::None,
            },
            MoveRule {
                from: Tableau,
                to: Foundation,
                max_run: MaxRun::One,
                run,
                onto: run.step(RankStep::Ascending).suits(SuitRule::Same),
                empty: EmptyAccepts::Rank(Rank::Ace),
            },
        ],
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bakers_dozen, CatalogDetails {
    desktop: DesktopProfile::columns(Strip::ThirteenHomes),
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Build four suited foundations from thirteen columns with no spare cells.",
        layout: "Each column begins with four open cards. Kings sit at the bottom of their own column.",
        tip: "Look at the cards already visible under a column before covering its top card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["thirteen columns", "open tableau", "singles", "no stock"],
});
