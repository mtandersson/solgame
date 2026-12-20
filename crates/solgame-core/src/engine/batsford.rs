use std::sync::Arc;

use super::{double_klondike::double_klondike, spec::*};
use crate::Rank;

pub const BATSFORD: &str = "batsford";

pub fn batsford() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(double_klondike());
    spec.id = GameId::new(BATSFORD);
    spec.title = "Batsford".into();
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(0),
    });
    spec.zones.push(ZoneSpec::new(
        "tableau10",
        ZoneRole::Tableau,
        Layout::FanDown,
        (9, 1),
    ));
    spec.zones
        .push(ZoneSpec::new("reserve", ZoneRole::Reserve, Layout::Pile, (10, 0)).capacity(3));
    let same_rank = Link {
        rank: RankStep::Equal,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    // Empty reserve takes a king, and the same-rank link preserves that
    // invariant until the last king has been removed.
    for from in [ZoneRole::Tableau, ZoneRole::Waste] {
        spec.rules.push(MoveRule {
            from,
            to: ZoneRole::Reserve,
            max_run: MaxRun::One,
            run: same_rank,
            onto: same_rank,
            empty: EmptyAccepts::Rank(Rank::King),
        });
    }
    let exits: Vec<_> = spec
        .rules
        .iter()
        .filter(|rule| {
            rule.from == ZoneRole::Waste
                && matches!(rule.to, ZoneRole::Tableau | ZoneRole::Foundation)
        })
        .map(|rule| MoveRule {
            from: ZoneRole::Reserve,
            ..*rule
        })
        .collect();
    spec.rules.extend(exits);
    spec.validate().expect("built-in Batsford rules are valid");
    Arc::new(spec)
}
