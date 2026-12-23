//! Turns a one- or two-deck recipe into its three- or four-deck version.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::{Rank, Suit};

/// The rules of `source` with more decks: one home per suit and deck, and this
/// many columns. The caller still chooses the deal, since that never carries over.
///
/// A home takes any Ace and then follows its suit, and cards at home stay there.
pub(crate) fn enlarge(
    source: Arc<GameSpec>,
    identity: BuiltinIdentity,
    decks: u8,
    columns: u8,
) -> GameSpec {
    use ZoneRole::{Foundation, Tableau};
    let mut spec = Arc::unwrap_or_clone(source);
    spec.id = GameId::new(identity.key);
    spec.title = identity.title.into();
    spec.rules_revision = 1;
    spec.shuffle_revision = 1;
    spec.decks = decks;
    spec.run_suits = None;
    spec.zones
        .retain(|zone| !matches!(zone.role, Foundation | Tableau));
    spec.zones.extend(homes(4 * decks));
    spec.zones.extend((0..columns).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            Tableau,
            Layout::FanDown,
            (i, 1),
        )
    }));
    spec.rules.retain(|rule| rule.from != Foundation);
    spec
}

pub(crate) fn homes(count: u8) -> impl Iterator<Item = ZoneSpec> {
    (0..count).map(|i| {
        ZoneSpec::new(
            format!("foundation{}", i + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (i, 0),
        )
        .capacity(13)
    })
}

/// Give every home a suit and start it with that suit's Ace.
pub(crate) fn start_with_aces(spec: &mut GameSpec) {
    for (home, suit) in spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == ZoneRole::Foundation)
        .zip(Suit::ALL.into_iter().cycle())
    {
        home.fixed_suit = Some(suit);
    }
    spec.deal.insert(
        0,
        DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Ace,
        },
    );
}

/// Columns of these heights with this many open cards at the end of each.
pub(crate) fn columns(heights: Vec<u8>, face_up_tail: u8) -> DealStep {
    DealStep::Heights {
        role: ZoneRole::Tableau,
        heights,
        face_up_tail,
    }
}

pub(crate) const REST: DealStep = DealStep::Rest {
    role: ZoneRole::Stock,
    face_up: false,
};

/// Apply one rule for what an empty column takes to every route into the tableau.
pub(crate) fn empty_columns_take(spec: &mut GameSpec, empty: EmptyAccepts) {
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.empty = empty;
        }
    }
}

pub(crate) fn finish(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in large game is valid");
    Arc::new(spec)
}
