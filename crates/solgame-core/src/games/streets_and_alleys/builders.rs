//! Shared open-tableau and suited-foundation castle recipes.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::{Rank, Suit};

pub(super) fn suited_castle(identity: BuiltinIdentity) -> GameSpec {
    let mut spec = with_suited_homes(open_castle(
        identity,
        &[6; 8],
        RankStep::Descending,
        SuitRule::Any,
    ));
    spec.deal.insert(
        0,
        DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Ace,
        },
    );
    spec
}

/// One cell that takes any card.
pub(super) fn with_cell(spec: &mut GameSpec) {
    spec.zones
        .push(ZoneSpec::new("cell1", ZoneRole::Cell, Layout::Pile, (0, 0)).capacity(1));
    let tableau = spec.rules[0];
    let home = spec.rules[1];
    spec.rules.extend([
        MoveRule {
            to: ZoneRole::Cell,
            max_run: MaxRun::One,
            empty: EmptyAccepts::Any,
            onto: Link {
                rank: RankStep::Never,
                ..tableau.onto
            },
            ..tableau
        },
        MoveRule {
            from: ZoneRole::Cell,
            max_run: MaxRun::One,
            ..tableau
        },
        MoveRule {
            from: ZoneRole::Cell,
            ..home
        },
    ]);
}

pub(super) fn with_suited_homes(spec: Arc<GameSpec>) -> GameSpec {
    let mut spec = Arc::unwrap_or_clone(spec);
    for (home, suit) in spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == ZoneRole::Foundation)
        .zip(Suit::ALL)
    {
        home.fixed_suit = Some(suit);
        home.capacity = Some(13);
    }
    spec
}

pub(super) fn open_castle(
    identity: BuiltinIdentity,
    heights: &[u8],
    rank: RankStep,
    suit: SuitRule,
) -> Arc<GameSpec> {
    let mut zones = ZoneSpec::columns(heights.len() as u8).collect::<Vec<_>>();
    zones.extend((0..4).map(|pile| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile, 0),
        )
    }));

    let run = Link::ANY;
    let spec = GameSpec {
        zones,
        deal: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: heights.to_vec(),
            face_up_tail: heights
                .iter()
                .copied()
                .max()
                .expect("nonempty castle columns"),
        }],
        rules: vec![
            MoveRule {
                from: ZoneRole::Tableau,
                to: ZoneRole::Tableau,
                max_run: MaxRun::OneWithEmptyBuffers,
                run,
                onto: Link { rank, suit, ..run },
                empty: EmptyAccepts::Any,
            },
            MoveRule {
                from: ZoneRole::Tableau,
                to: ZoneRole::Foundation,
                max_run: MaxRun::One,
                run,
                onto: Link {
                    rank: RankStep::Ascending,
                    suit: SuitRule::Same,
                    ..run
                },
                empty: EmptyAccepts::Rank(Rank::Ace),
            },
        ],
        ..GameSpec::named(identity)
    };
    spec.finish()
}
