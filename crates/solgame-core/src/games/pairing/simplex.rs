use super::fours::{same_rank, send_fours};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("simplex", "Simplex", None);

pub fn simplex() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau, Waste};
    let mut spec = GameSpec::named(IDENTITY);
    spec.zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("waste", Waste, Layout::Pile, (1, 0)),
        ZoneSpec::new("foundation1", Foundation, Layout::Pile, (8, 0)).capacity(52),
    ];
    spec.zones.extend(ZoneSpec::columns(9));
    spec.deal = vec![
        DealStep::OneEach {
            role: Tableau,
            face_up: true,
        },
        DealStep::REST,
    ];
    spec.rules = vec![
        same_rank(Tableau, MaxRun::Unlimited, EmptyAccepts::Any),
        same_rank(Waste, MaxRun::One, EmptyAccepts::Any),
    ];
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(0),
    });
    spec.collect = Some(send_fours(Tableau));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, simplex, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Gather the four cards of each rank on nine columns and send them home together.",
        layout: "Nine open cards start the columns. The other 43 are the stock.",
        tip: "A card you leave in the waste is buried. Keep a column free for a rank of which most cards are still to come.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["same rank", "one pass"],
    navigation: Navigation::Piles,
});
