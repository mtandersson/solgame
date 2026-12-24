use super::builders::{home, link, one, stock_game};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("anno-domini", "Anno Domini", None);

pub fn anno_domini() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau, Waste};
    let mut spec = stock_game(IDENTITY, 1, 2);
    let up = link(RankStep::AscendingWrap, SuitRule::Same);
    // One rank above each digit of 2026, with a Ten for the zero.
    let first = [Rank::Three, Rank::Jack, Rank::Three, Rank::Seven];
    spec.zones.extend((0..).zip(first).map(|(i, rank)| {
        home(i, rank, up, 13, (2 + i as u8, 0)).empty_override(EmptyAccepts::RankInNewSuit(rank))
    }));
    spec.zones.extend((0..4).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            Tableau,
            Layout::FanDown,
            (2 + i, 1),
        )
    }));
    spec.deal = vec![
        DealStep::OneEach {
            role: Tableau,
            face_up: true,
        },
        DealStep::OneEach {
            role: Waste,
            face_up: true,
        },
        DealStep::REST,
    ];
    let down = Link {
        colour: ColourRule::Alternating,
        ..link(RankStep::DescendingWrap, SuitRule::Any)
    };
    spec.rules = vec![
        MoveRule {
            max_run: MaxRun::Unlimited,
            run: down,
            ..one(Tableau, Tableau, down)
        },
        one(Waste, Tableau, down),
        one(Tableau, Foundation, up),
        one(Waste, Foundation, up),
    ];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, anno_domini, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "When all cards are home, the foundations show the year 2026.",
        layout: "Four columns start with one open card each. One open card lies on the waste, the other 47 are the stock, and four foundations start empty.",
        objective: "Build four foundations up in suit, round the corner from King to Ace. From left to right they start with a Three, a Jack, a Three and a Seven, in any four suits, and end with a Two, a Ten, a Two and a Six: 2026 with a Ten for the zero.",
        tip: "Two foundations start with a Three. Choose which suits take them by where the Jacks and the Sevens lie.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["a year", "alternating colours", "two redeals"],
    navigation: Navigation::Piles,
});
