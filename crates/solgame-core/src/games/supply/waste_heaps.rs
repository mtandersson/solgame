//! Sir Tommy and its relatives: every card of the stock goes home or on a heap of
//! the player's choice, and leaves the heap only for a foundation.

use super::builders::{aces_home, builds, game, homes, piles, stock_rest, suited, supply, up, ANY};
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
    spec.finish()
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

/// Four Aces at home, one of each suit.
pub(super) fn aces_first(spec: &mut GameSpec) {
    spec.deal.insert(0, aces_home(false));
}

/// Aces at home, and foundations in suit that open once the last card of the
/// stock lies on a heap.
pub(super) fn homes_last(identity: BuiltinIdentity, count: u8) -> std::sync::Arc<GameSpec> {
    let mut spec = heaps(identity, 1, count, suited(RankStep::Ascending));
    aces_first(&mut spec);
    spec.rules
        .retain(|rule| (rule.from, rule.to) != (Waste, Foundation));
    let waste = spec.first_of(Waste);
    for home in spec.zones.iter_mut().filter(|zone| zone.role == Foundation) {
        home.opens_after = waste;
    }
    spec.finish()
}

/// One foundation for the whole deck, up round the corner from any card.
pub(super) fn one_home(spec: &mut GameSpec) {
    let mut kept = false;
    spec.zones
        .retain(|zone| zone.role != Foundation || !std::mem::replace(&mut kept, true));
    for home in spec.zones.iter_mut().filter(|zone| zone.role == Foundation) {
        home.capacity = Some(52);
    }
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Foundation) {
        rule.onto.rank = RankStep::AscendingWrap;
        rule.empty = EmptyAccepts::Any;
    }
    // The heaps start with a card each.
    spec.deal.insert(0, up(Tableau));
}

/// Heaps and foundations in suit with the Aces, and six open cards that wait for
/// their turn to go home.
pub(super) fn six_beside(identity: BuiltinIdentity, count: u8) -> std::sync::Arc<GameSpec> {
    let home = suited(RankStep::Ascending);
    let mut spec = heaps(identity, 1, count, home);
    aces_first(&mut spec);
    spec.deal.insert(1, up(Reserve));
    spec.zones.extend(piles(
        Reserve,
        "reserve",
        (0..6).map(|i| (count + 1 + i % 2, 1 + i / 2)),
        Some(1),
    ));
    spec.rules.extend(builds(
        [Reserve],
        Foundation,
        home,
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.finish()
}

/// The whole deck lies open in a few piles, whose last cards go home or on a heap.
pub(super) fn from_piles(
    identity: BuiltinIdentity,
    open: Vec<u8>,
    heaps: u8,
    home: Link,
) -> std::sync::Arc<GameSpec> {
    let count = open.len() as u8;
    let mut spec = game(identity, 1);
    spec.stock = None;
    spec.zones.extend(homes((0..4).map(|i| (2 + i, 0)), false));
    spec.zones.extend((0..count).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            Reserve,
            Layout::FanDown,
            (i, 1),
        )
    }));
    let columns = (0..heaps).map(|i| (count + 1 + i, 1));
    spec.zones.extend(piles(Tableau, "tableau", columns, None));
    spec.deal = vec![DealStep::Heights {
        role: Reserve,
        face_up_tail: open.iter().copied().max().unwrap_or(0),
        heights: open,
    }];
    spec.rules = builds([Reserve], Tableau, ANY, EmptyAccepts::Any);
    spec.rules.extend(builds(
        [Reserve, Tableau],
        Foundation,
        home,
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.finish()
}
