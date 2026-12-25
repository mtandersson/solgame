use super::builders::{link, one, stock_game};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("interregnum", "Interregnum", None);
pub const INTERREGNUM: &str = IDENTITY.key;

pub fn interregnum() -> Arc<GameSpec> {
    let mut spec = stock_game(IDENTITY, 2, 0);
    spec.stock = None;
    spec.zones.truncate(1);
    spec.zones[0].grid = (0, 2);
    spec.zones.extend(
        ZoneSpec::row("indicator", Reserve, Layout::Pile, 8, (1, 0)).map(|pile| pile.capacity(1)),
    );
    for (i, indicator) in spec.zones_of(Reserve).into_iter().enumerate() {
        spec.zones.push(
            ZoneSpec::new(
                format!("foundation{}", i + 1),
                Foundation,
                Layout::Pile,
                (i as u8 + 1, 1),
            )
            .capacity(13)
            .foundation_indicator(indicator),
        );
    }
    spec.zones.extend(ZoneSpec::row(
        "tableau",
        Tableau,
        Layout::FanDown,
        8,
        (1, 2),
    ));
    spec.deal = vec![
        DealStep::one_each(Tableau),
        DealStep::one_each(Reserve),
        DealStep::REST,
    ];
    spec.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::Full,
        per_pile: 1,
        redeals: 0,
    });
    let wrap = link(RankStep::AscendingWrap, SuitRule::Any);
    spec.rules = [Tableau, Reserve]
        .into_iter()
        .map(|from| one(from, Foundation, wrap))
        .collect();
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, interregnum, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 280 }),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Each foundation follows the rank of the indicator above it.",
        layout: "Eight open indicators sit above eight empty foundations. Eight tableau columns each start with one open card.",
        tip: "Several foundations can need the same rank, but only their own indicators can complete them.",
        objective: "Complete each thirteen-card foundation with its paired indicator.",
        moves: &[
            "Start with the rank above the indicator: a King indicator starts at Ace. Build upward by rank without regard to suit, wrapping through Ace.",
            "Only tableau tops can supply the first twelve cards. The exact indicator above that foundation is the only legal thirteenth card.",
            "Never move cards between tableau columns. A gap stays open until the next stock row.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "paired foundations", "stock rows"],
}).also_called(&["Constitution"]);
