use super::fours::{same_rank, send_fours};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("perpetual-motion", "Perpetual Motion", None);

pub fn perpetual_motion() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let mut spec = GameSpec::named(IDENTITY);
    spec.zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("foundation1", Foundation, Layout::Pile, (3, 0)).capacity(52),
    ];
    spec.zones.extend(ZoneSpec::columns(4));
    spec.deal = vec![
        DealStep::OneEach {
            role: Tableau,
            face_up: true,
        },
        DealStep::REST,
    ];
    spec.rules = vec![same_rank(Tableau, MaxRun::Unlimited, EmptyAccepts::None)];
    spec.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::Full,
        per_pile: 1,
        redeals: 0,
    });
    spec.collect = Some(send_fours(Tableau));
    spec.gather = Some(GatherRule {
        redeals: GatherRule::NO_LIMIT,
        heights: vec![1; 4],
        order: GatherOrder::Rows,
        cells: false,
        shuffled: false,
        with_stock: false,
        faces: GatherFaces::Open,
        first: None,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, perpetual_motion, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Deal four cards at a time, again and again, until four alike come together.",
        layout: "Four open cards start the columns. The other 48 are the stock.",
        stock: "Deal one card to every column at a time. When the stock is empty, Redeal (D) picks up the columns from left to right, without a shuffle, and starts again. You may do so as often as you like.",
        tip: "Move cards of the same rank together before each deal. It can take many rounds, but patience usually pays.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["same rank", "four columns", "endless redeals"],
    navigation: Navigation::Piles,
});
