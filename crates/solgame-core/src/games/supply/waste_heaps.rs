//! Sir Tommy and its relatives: every card of the stock goes home or on a heap of
//! the player's choice, and leaves the heap only for a foundation.

use super::builders::{builds, checked, game, homes, piles, stock_rest, supply, ANY};
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Rank;

use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};

pub(super) const UP: Link = Link {
    rank: RankStep::Ascending,
    ..ANY
};

/// Empty heaps, and foundations from the Ace that build up by `home`. The next
/// card of the stock turns up as soon as the last one is played.
pub(super) fn heaps(identity: BuiltinIdentity, decks: u8, heaps: u8, home: Link) -> GameSpec {
    let mut spec = game(identity, decks);
    spec.zones = supply((0, 0), (1, 0));
    spec.zones
        .extend(homes((0..4 * decks).map(|i| (3 + i, 0)), false));
    spec.zones
        .extend(piles(Tableau, "tableau", (0..heaps).map(|i| (i, 1)), None));
    spec.zones[1].capacity = Some(1);
    spec.deal = vec![
        DealStep::OneEach {
            role: Waste,
            face_up: true,
        },
        stock_rest(),
    ];
    spec.rules = builds([Waste], Tableau, ANY, EmptyAccepts::Any);
    spec.rules.extend(builds(
        [Tableau, Waste],
        Foundation,
        home,
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.stock = None;
    spec.refill = Some(RefillRule {
        count: 1,
        from: Stock,
        to: Waste,
        fallback: None,
    });
    spec
}

/// Thirteen open cards of which only the top one can be played, and only home.
pub(super) fn with_reserve(mut spec: GameSpec, opening: Vec<DealStep>) -> std::sync::Arc<GameSpec> {
    spec.zones
        .push(ZoneSpec::new("reserve", Reserve, Layout::FanDown, (6, 1)));
    spec.rules.extend(builds(
        [Reserve],
        Foundation,
        UP,
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.deal.splice(0..0, opening);
    checked(spec)
}

/// Four foundations up from the Ace and four down from the King, in suit.
pub(super) fn both_ways(spec: &mut GameSpec) {
    spec.zones.retain(|zone| zone.role != Foundation);
    spec.zones.extend(
        homes((0..8).map(|i| (3 + i, 0)), true)
            .enumerate()
            .map(|(i, mut home)| {
                let (first, rank) = if i < 4 {
                    (Rank::Ace, RankStep::Ascending)
                } else {
                    (Rank::King, RankStep::Descending)
                };
                home.empty_override = Some(EmptyAccepts::Rank(first));
                home.onto_override = Some(super::builders::suited(rank));
                home
            }),
    );
}
