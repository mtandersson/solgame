use super::builders::{home, link, one, stock_game};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("aces-and-kings", "Aces and Kings", None);
pub const ACES_AND_KINGS: &str = IDENTITY.key;

pub fn aces_and_kings() -> Arc<GameSpec> {
    let mut spec = stock_game(IDENTITY, 2, 0);
    spec.zones[0].grid = (2, 2);
    spec.zones[1].grid = (3, 2);
    spec.zones.extend((0..8).map(|i| {
        let (base, rank) = if i < 4 {
            (Rank::Ace, RankStep::Ascending)
        } else {
            (Rank::King, RankStep::Descending)
        };
        home(i, base, link(rank, SuitRule::Any), 13, (i as u8, 0))
    }));
    spec.zones.extend((0..2).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            Reserve,
            Layout::FanDown,
            (7 * i, 1),
        )
        .capacity(13)
    }));
    spec.zones.extend(
        ZoneSpec::row("tableau", Tableau, Layout::FanDown, 4, (2, 1)).map(|pile| pile.capacity(1)),
    );
    spec.deal = vec![
        DealStep::open(Reserve, vec![13; 2]),
        DealStep::one_each(Tableau),
        DealStep::one_each(Waste),
        DealStep::REST,
    ];
    for from in [Waste, Reserve, Tableau, Foundation] {
        spec.rules
            .push(one(from, Foundation, link(RankStep::Never, SuitRule::Any)));
        // Until the stock is empty every single-card slot is occupied. No rule
        // places anything on an occupied slot; when open, any top card may fill it.
        spec.rules
            .push(one(from, Tableau, link(RankStep::Never, SuitRule::Any)));
    }
    spec.refill = Some(RefillRule::one(Stock, Tableau));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, aces_and_kings, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 362 }),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Move compatible top cards between foundations that grow in opposite directions.",
        layout: "Eight foundations start empty. The two open reserves hold thirteen cards each, and four temporary slots start with a single card each.",
        stock: "Turn one card at a time onto the waste. The stock also fills empty temporary slots immediately while it lasts. There is no redeal.",
        tip: "When two progressions meet, shifting a top card from one foundation to another can open a needed rank.",
        objective: "Move all 104 cards to the eight foundations.",
        moves: &[
            "The four left foundations build up from Ace; the four right foundations build down from King. Suit does not matter.",
            "Play one top card from the reserves, slots, waste or another foundation. A temporary slot never stacks and can take any available card after the stock empties.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "bidirectional homes", "foundation transfers"],
});
