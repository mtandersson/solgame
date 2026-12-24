//! Resolve declarative catalog capabilities without storing them in saves.
use solgame_core::engine::{
    klondike,
    registry::{self, Activation, DesktopProfile, FocusPolicy},
    GameSpec, ZoneRole,
};

pub(crate) fn profile(spec: &GameSpec) -> DesktopProfile {
    // Vegas is Klondike with a redeal limit, and the catalog does not list it.
    let id = match spec.id.as_str() {
        klondike::VEGAS_DRAW1 => klondike::KLONDIKE_DRAW1,
        klondike::VEGAS_DRAW3 => klondike::KLONDIKE_DRAW3,
        id => id,
    };
    registry::lookup_str(id)
        .map(|entry| entry.metadata().desktop)
        .unwrap_or_default()
}

pub(crate) fn activation(policy: Activation, spec: &GameSpec) -> Activation {
    match policy {
        Activation::Automatic if spec.clock.is_some() => Activation::Forced,
        Activation::Automatic if spec.group_rule().is_some() => Activation::SelectThenPlace,
        Activation::Automatic
            if spec
                .pair
                .as_ref()
                .is_some_and(|rule| !rule.requires_discard_target()) =>
        {
            Activation::Pair
        }
        Activation::Automatic => Activation::SelectThenPlace,
        other => other,
    }
}

pub(crate) fn accepts(policy: FocusPolicy, spec: &GameSpec, role: ZoneRole) -> bool {
    if role == ZoneRole::Stock {
        return spec.has_manual_stock();
    }
    match policy {
        FocusPolicy::ColumnsAndStock => role == ZoneRole::Tableau,
        FocusPolicy::Automatic if spec.gap_redeals().is_some() => role == ZoneRole::Tableau,
        FocusPolicy::Automatic if spec.pair.is_none() => true,
        // Some games move cards besides removing them.
        FocusPolicy::Automatic
            if spec
                .rules
                .iter()
                .any(|rule| rule.from == role || rule.to == role) =>
        {
            true
        }
        FocusPolicy::PairParticipants | FocusPolicy::Automatic => {
            spec.pair.as_ref().is_some_and(|rule| {
                rule.from.contains(&role)
                    || (role == rule.to
                        && (rule.requires_discard_target() || spec.group_rule().is_some()))
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        board::set_visible_span, generic_board::GenericBoard, generic_table::GenericTable,
    };
    use solgame_core::engine::{
        fan::CRUEL, gaps::GAPS, golf::GOLF_RUSH, pyramid::GIZA, ZoneId, ZoneRole,
    };

    #[test]
    fn keyboard_and_pointer_reach_the_same_interactive_zones_at_both_widths() {
        for (left, width) in [(0., 1000.), (-200., 1400.)] {
            set_visible_span(left, width);
            for id in [GOLF_RUSH, GIZA, GAPS, CRUEL] {
                let mut table = GenericTable::new(id, 1).unwrap();
                let board = GenericBoard::for_game(&table.game);
                let mut visited = Vec::new();
                while !visited.contains(&table.focus.zone) {
                    visited.push(table.focus.zone);
                    table.change_pile(1);
                }
                assert_eq!(table.focus.zone, visited[0]);
                for (i, pile) in table.game.spec().zones.iter().enumerate() {
                    let zone = ZoneId(i as u16);
                    let interactive = match pile.role {
                        ZoneRole::Stock => table.game.spec().has_manual_stock(),
                        ZoneRole::Discard => false,
                        _ => true,
                    };
                    // Keyboard focus skips what cannot be pressed (covered pyramid cards).
                    let top = table.game.zone(zone).len().saturating_sub(1);
                    let focusable = interactive
                        && table.is_available(crate::generic_table::Spot { zone, index: top });
                    assert_eq!(visited.contains(&zone), focusable, "{id} {pile:?}");
                    let area = board
                        .card_rects(&table.game, zone)
                        .last()
                        .copied()
                        .unwrap_or_else(|| board.slot(zone).unwrap());
                    assert!(area.x >= left && area.right() <= left + width, "{id}");
                    if interactive {
                        let point = macroquad::prelude::vec2(area.center().x, area.y + 4.);
                        assert_eq!(
                            board.hit(&table.game, point).map(|h| h.zone),
                            Some(zone),
                            "{id} {pile:?}"
                        );
                    }
                }
            }
        }
        set_visible_span(0., 1000.);
    }
}
