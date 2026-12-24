//! Hidden cards in rows, to be found again in pairs.

use std::sync::Arc;

use crate::engine::registry::{BoardProfile, BuiltinIdentity, DesktopProfile, Grid};
use crate::engine::{
    DealStep, GameId, GameSpec, Layout, PairMatch, PairReach, PairRule, SingleRemoval, WinRule,
    ZoneRole, ZoneSpec,
};
use crate::Suit;

pub(super) const DESKTOP: DesktopProfile = DesktopProfile {
    board: BoardProfile::Grid(Grid::Even),
    ..DesktopProfile::DEFAULT
};

/// Every card of the deck lies hidden, `width` to a row.
pub(super) fn memory(
    identity: BuiltinIdentity,
    decks: u8,
    run_suits: Option<Vec<Suit>>,
    width: u8,
    matching: PairMatch,
) -> Arc<GameSpec> {
    let cards = run_suits
        .as_ref()
        .map_or(52, |suits| 13 * suits.len() as u8)
        * decks;
    let mut zones: Vec<_> = (0..cards)
        .map(|i| {
            let at = (i % width, i / width);
            let name = format!("grid{}", i + 1);
            ZoneSpec::new(name, ZoneRole::Tableau, Layout::Pile, at).capacity(1)
        })
        .collect();
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (width, 0),
    ));
    let spec = GameSpec {
        id: GameId::new(identity.key),
        title: identity.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks,
        run_suits,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        zones,
        deal: vec![DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: false,
        }],
        rules: vec![],
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching,
            reach: PairReach::FromMemory,
            single: SingleRemoval::Never,
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        rotations: None,
        jokers: 0,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    };
    spec.validate().expect("built-in memory rules are valid");
    Arc::new(spec)
}
