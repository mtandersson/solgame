//! A row of 52 open cards that closes up.

use std::sync::Arc;

use crate::engine::registry::{Activation, BoardProfile, BuiltinIdentity, DesktopProfile, Grid};
use crate::engine::{
    CompactionOrder, CompactionRule, CompactionTrigger, DealStep, GameSpec, Layout, PairMatch,
    PairReach, PairRule, SingleRemoval, WinRule, ZoneRole, ZoneSpec,
};
use crate::games::other::accordion::accordion;

pub(super) const DESKTOP: DesktopProfile = DesktopProfile {
    board: BoardProfile::Grid(Grid::Even),
    activation: Activation::Pair,
    ..DesktopProfile::DEFAULT
};
pub(super) const LAYOUT: &str =
    "All 52 cards lie open in one long row, which goes on from line to line. There is no stock.";
pub(super) const CLOSES_UP: &str = "The row closes up at once, so cards that were apart can meet.";
pub(super) const PICK_ENDS: &str =
    "Pick the first and the last card of the group. All the cards between them leave too.";

/// Cards leave the row until `to_remove` are gone. `first` are cards that are dealt
/// before the rest of the shuffled deck.
pub(super) fn thinned(
    identity: BuiltinIdentity,
    first: Vec<DealStep>,
    (matching, reach): (PairMatch, PairReach),
    single: SingleRemoval,
    to_remove: u16,
) -> Arc<GameSpec> {
    use ZoneRole::{Discard, Tableau};
    let mut zones: Vec<_> = (0..52_u8)
        .map(|i| {
            let name = format!("place{}", i + 1);
            ZoneSpec::new(name, Tableau, Layout::Pile, (i % 11, i / 11)).capacity(1)
        })
        .collect();
    zones.push(ZoneSpec::new("discard", Discard, Layout::Pile, (11, 0)));
    let mut deal = first;
    deal.push(DealStep::OneEach {
        role: Tableau,
        face_up: true,
    });
    let spec = GameSpec {
        zones,
        deal,
        pair: Some(PairRule {
            matching,
            reach,
            single,
            from: vec![Tableau],
            to: Discard,
        }),
        compaction: Some(CompactionRule {
            to: Tableau,
            trigger: CompactionTrigger::AfterRemoval,
            order: CompactionOrder::CloseUp,
        }),
        win: match to_remove {
            52 => WinRule::AllCardsIn(Discard),
            count => WinRule::CountIn {
                role: Discard,
                count,
            },
        },
        ..GameSpec::named(identity)
    };
    spec.finish()
}

/// Accordion with another rule or two.
pub(super) fn folded(
    identity: BuiltinIdentity,
    change: impl FnOnce(&mut GameSpec),
) -> Arc<GameSpec> {
    let mut game = accordion();
    let spec = Arc::make_mut(&mut game);
    spec.rename(identity);
    change(spec);
    spec.validate().expect("a valid row");
    game
}
