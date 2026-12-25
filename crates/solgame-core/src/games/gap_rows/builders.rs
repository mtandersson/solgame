//! Open cards on a grid with gaps, dealt from one deck.

use std::sync::Arc;

use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, DesktopProfile, FocusPolicy, Grid,
};
use crate::engine::{DealStep, GameSpec, GapFit, GapGrid, Layout, WinRule, ZoneRole, ZoneSpec};
use crate::Rank;

pub(super) const DESKTOP: DesktopProfile = DesktopProfile {
    board: BoardProfile::Grid(Grid::FourByThirteen),
    activation: Activation::SelectThenPlace,
    focus: FocusPolicy::ColumnsAndStock,
    ..DesktopProfile::DEFAULT
};

/// Rows of thirteen places from which the Aces were taken away.
pub(super) const WITHOUT_ACES: GapGrid = GapGrid {
    columns: 13,
    rows: 4,
    ranks: (Rank::Two, Rank::King),
    aside: Some(Rank::Ace),
    firsts_left: false,
    fit: GapFit::After,
    ring: false,
    redeals: 2,
};

/// Rows of fourteen places for all 52 cards.
pub(super) const WITH_ACES: GapGrid = GapGrid {
    columns: 14,
    ranks: (Rank::Ace, Rank::King),
    aside: None,
    firsts_left: true,
    ..WITHOUT_ACES
};

/// Eight rows for two decks.
pub(super) const DESKTOP_FOR_EIGHT: DesktopProfile = DesktopProfile {
    board: BoardProfile::Grid(Grid::Even),
    ..DESKTOP
};

/// The `vacant` column gets no cards in the deal.
pub(super) fn gap_rows(
    identity: BuiltinIdentity,
    grid: GapGrid,
    vacant: Option<u8>,
) -> Arc<GameSpec> {
    let slots = grid.columns * grid.rows;
    let place = |i| {
        let at = (i % grid.columns, i / grid.columns);
        ZoneSpec::new(
            format!("grid{}", i + 1),
            ZoneRole::Tableau,
            Layout::Pile,
            at,
        )
        .capacity(1)
    };
    let mut zones: Vec<_> = (0..slots).map(place).collect();
    let decks = if grid.rows == 8 { 2 } else { 1 };
    if grid.redeals > 0 {
        // The button for the redeal, which never holds cards.
        zones.push(ZoneSpec::new(
            "redeal",
            ZoneRole::Stock,
            Layout::Pile,
            // Eight rows leave no room below them.
            if decks > 1 {
                (grid.columns, 0)
            } else {
                (0, grid.rows)
            },
        ));
    }
    if let Some(rank) = grid.aside {
        let name = if rank == Rank::Ace { "aces" } else { "kings" };
        // Beside a grid that fills the height of the table, or else below it.
        let at = if grid.ring || decks > 1 {
            (grid.columns, decks - 1)
        } else {
            (grid.columns - 1, grid.rows)
        };
        zones.push(ZoneSpec::new(name, ZoneRole::Discard, Layout::Pile, at));
    }
    let spec = GameSpec {
        decks,
        zones,
        deal: vec![DealStep::Slots {
            role: ZoneRole::Tableau,
            vacant,
        }],
        win: WinRule::SuitedGapRows(grid),
        ..GameSpec::named(identity)
    };
    spec.finish()
}
