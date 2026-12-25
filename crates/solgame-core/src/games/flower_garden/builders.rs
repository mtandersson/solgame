//! Shared recipes for these game declarations.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::{Rank, Suit};

pub(super) fn build_garden(identity: BuiltinIdentity, tableau_runs: bool) -> Arc<GameSpec> {
    let mut zones =
        ZoneSpec::row("tableau", ZoneRole::Tableau, Layout::FanDown, 6, (0, 2)).collect::<Vec<_>>();
    zones.extend(Suit::ALL.into_iter().enumerate().map(|(pile, suit)| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile as u8, 2),
        )
        .capacity(13)
        .fixed_suit(suit)
    }));
    zones.extend((0..16).map(|flower| {
        ZoneSpec::new(
            format!("bouquet{}", flower + 1),
            ZoneRole::Reserve,
            Layout::Pile,
            (flower % 8, flower / 8),
        )
        .capacity(1)
    }));

    let link = Link::ANY;
    let rules = [ZoneRole::Tableau, ZoneRole::Reserve]
        .into_iter()
        .flat_map(|from| {
            let allows_run = from == ZoneRole::Tableau && tableau_runs;
            [
                MoveRule {
                    from,
                    to: ZoneRole::Tableau,
                    max_run: if allows_run {
                        MaxRun::UnlimitedWithEmptyBuffers
                    } else if from == ZoneRole::Tableau {
                        MaxRun::OneWithEmptyBuffers
                    } else {
                        MaxRun::One
                    },
                    run: if allows_run {
                        link.step(RankStep::Descending).suits(SuitRule::Same)
                    } else {
                        link
                    },
                    onto: link.step(RankStep::Descending),
                    empty: EmptyAccepts::Any,
                },
                MoveRule {
                    from,
                    to: ZoneRole::Foundation,
                    max_run: MaxRun::One,
                    run: link,
                    onto: link.step(RankStep::Ascending).suits(SuitRule::Same),
                    empty: EmptyAccepts::Rank(Rank::Ace),
                },
            ]
        })
        .collect();
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::open(ZoneRole::Tableau, vec![6; 6]),
            DealStep::one_each(ZoneRole::Reserve),
        ],
        rules,
        ..GameSpec::named(identity)
    };
    spec.finish()
}
