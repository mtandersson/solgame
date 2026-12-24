use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("hurricane", "Hurricane", None);

pub fn hurricane() -> Arc<GameSpec> {
    use ZoneRole::{Discard, Reserve, Stock, Tableau};
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("discard", Discard, Layout::Pile, (4, 0)),
    ];
    zones.extend((0..3).map(|i| {
        let name = format!("tableau{}", i + 1);
        ZoneSpec::new(name, Tableau, Layout::FanDown, (i, 0)).capacity(1)
    }));
    zones.extend((0..10).map(|i| {
        let name = format!("reserve{}", i + 1);
        ZoneSpec::new(name, Reserve, Layout::FanDown, (i % 5, i / 5))
    }));
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::BatchEach {
                role: Reserve,
                count: 3,
                face_up: true,
            },
            DealStep::OneEach {
                role: Tableau,
                face_up: true,
            },
            DealStep::REST,
        ],
        pair: Some(PairRule {
            matching: PairMatch::Sum(14),
            reach: PairReach::Any,
            single: SingleRemoval::Never,
            from: vec![Reserve, Tableau],
            to: Discard,
        }),
        refill: Some(RefillRule {
            count: 1,
            from: Stock,
            to: Tableau,
            fallback: None,
        }),
        win: WinRule::AllCardsIn(Discard),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, hurricane, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(5)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Pair cards that add up to 14 from ten small piles and three single cards.",
        layout: "Ten piles hold three open cards each. Three more cards lie alone, and the other 19 are the stock.",
        objective: "Pair off all 52 cards.",
        stock: "A new card from the stock takes the place of each single card that leaves. The piles are not filled again.",
        moves: &[
            "Remove two open cards that add up to 14, such as an Ace and a King or two Sevens. The suits do not matter.",
            "Only the top card of a pile can be paired.",
        ],
        tip: "Two cards of a pair that lie in the same pile block each other. Look for such piles first and find other partners for their cards.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum 14", "pairs", "piles"],
    navigation: Navigation::Piles,
});
