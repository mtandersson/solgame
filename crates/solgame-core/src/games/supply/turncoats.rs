use crate::games::klondike::table::{Feed, Table, ALTERNATING};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("turncoats", "Turncoats", None);

pub fn turncoats() -> Arc<GameSpec> {
    let either_way = Link {
        rank: RankStep::Adjacent,
        ..ALTERNATING
    };
    let mut spec = Table {
        opening: vec![DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        }],
        onto: either_way,
        run: either_way,
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        ..Table::new(1, 12, Feed::Nothing)
    }
    .spec(IDENTITY);
    // The stock only fills gaps.
    spec.zones.push(ZoneSpec::stock((0, 0)));
    spec.deal.push(DealStep::REST);
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Stock,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, turncoats, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Twelve columns that build both ways, and a stock that only fills gaps.",
        layout: "Twelve columns start with one open card each, and the other 40 cards are the stock.",
        tip: "New cards come only through empty columns. Clear the short ones first and let a few columns grow long.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["up or down", "automatic refill", "single cards"],
    navigation: Navigation::Piles,
});
