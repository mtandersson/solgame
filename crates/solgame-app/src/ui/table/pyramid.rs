//! Draw the Pyramid board, stock and waste labels, and its status.

use crate::{
    appearance::Appearance,
    art::{card_back_themed, centered, rgb},
    board_render, card_overview, chrome,
    deal_motion::DealMotion,
    held, pile_help, pointer, said, shell, toolbar, Action, AutoIndicator,
};
use macroquad::prelude::Rect;
use solgame_app::{
    board::Zone,
    pyramid_board::{self, PyramidTable, Spot as PyramidSpot},
    stock_display::StockAmounts,
};
use solgame_core::engine::ZoneRole;

pub(crate) const PYRAMID_PILE_NAME_SIZE: f32 = 15.;
pub(crate) const PYRAMID_PILE_COUNT_SIZE: f32 = 17.;

pub(crate) fn pyramid_pile_label_baselines(slot: Rect) -> (f32, f32) {
    (slot.bottom() + 21., slot.bottom() + 41.)
}

fn render_pyramid_pile_label(slot: Rect, name: &str, count: usize) {
    let (name_y, count_y) = pyramid_pile_label_baselines(slot);
    let center = slot.center().x;
    let ink = rgb(0xf0f6ee);
    centered(name, center, name_y, PYRAMID_PILE_NAME_SIZE, ink);
    centered(
        &count.to_string(),
        center,
        count_y,
        PYRAMID_PILE_COUNT_SIZE,
        ink,
    );
}

pub(crate) fn render_pyramid(
    active: &PyramidTable,
    keys: bool,
    confirm: Option<Action>,
    look: Appearance,
    motion: DealMotion,
) {
    shell(look, "Pyramid");
    toolbar(
        active.can_redo(),
        &[
            chrome::Tool::Games,
            chrome::Tool::History,
            chrome::Tool::Help,
            chrome::Tool::Look,
            chrome::Tool::Save,
            chrome::Tool::Resume,
            chrome::Tool::New,
            chrome::Tool::Replay,
            chrome::Tool::Undo,
            chrome::Tool::Redo,
            chrome::Tool::Hint,
            chrome::Tool::Auto,
        ],
        confirm,
        AutoIndicator::new(active.autoplay_enabled(), active.autoplay_running()),
        false,
        None,
    );
    let view = active.game().view();
    let amounts = StockAmounts::for_game(active.rules());
    let rules = active.rules();
    let game = active.game();
    let board = pyramid_board::board(game);
    let spec = rules.spec();
    let stock_zone = spec.first_of(ZoneRole::Stock);
    let waste_zone = spec.first_of(ZoneRole::Waste);
    let removed_zone = spec.first_of(ZoneRole::Discard);
    let frame = |source: Option<solgame_core::pyramid::Source>| {
        let zone = game.zone_of(source?)?;
        // A pyramid card is its own pile; the waste frames its top card.
        Some((zone, rules.zone(zone).len().saturating_sub(1)))
    };
    // Only a pile that holds cards takes a frame; empty slots are not targets.
    let focus = active
        .focus()
        .and_then(|spot| match spot {
            PyramidSpot::Stock => stock_zone.map(|zone| (zone, 0)),
            PyramidSpot::Card(source) => frame(Some(source)),
        })
        .filter(|&(zone, _)| !rules.zone(zone).is_empty());
    board_render::draw_cards(
        rules,
        &board,
        &board_render::Paint {
            selected_group: &[],
            locate: card_overview::locating(),
            dimmed: &|zone, _| {
                matches!(
                    game.source(zone),
                    Some(solgame_core::pyramid::Source::Pyramid(position))
                        if !view.is_exposed(position)
                )
            },
            look,
            motion,
            keys,
            focus,
            selected: frame(active.selection()),
            deal_from: pyramid_board::stock_rect(),
            deal_order: &|zone, index| match game.source(zone) {
                Some(solgame_core::pyramid::Source::Pyramid(position)) if index == 0 => {
                    Some(position.index())
                }
                _ => None,
            },
            deal_total: solgame_core::pyramid::CELLS,
            stock_amounts: StockAmounts::default(),
            track: false,
            waste_from_stock: false,
            // The removed pile shows as one counted card back, below.
            shown: &|zone, len| {
                if Some(zone) == removed_zone {
                    0
                } else {
                    held::zone_shown(zone, len)
                }
            },
            spread: &|_, _| None,
            empty: &|zone| (Some(zone) == stock_zone || Some(zone) == waste_zone).then_some(None),
        },
    );
    if let Some(amount) = amounts.current {
        if amount.count() > 0 {
            render_pyramid_pile_label(pyramid_board::stock_rect(), "Cards left", amount.count());
        }
    }
    render_pyramid_pile_label(pyramid_board::waste_rect(), "Waste", view.waste_count);
    if view.removed_count > 0 {
        let rect = pyramid_board::removed_rect();
        card_back_themed(rect, look.back);
        render_pyramid_pile_label(rect, "Removed", view.removed_count);
    }
    let spoken = said(active.status(), active.announcement());
    chrome::message(if confirm.is_some() {
        "Repeat the command to confirm or Esc to cancel."
    } else if active.is_stuck() {
        if look.show_stuck {
            chrome::STUCK
        } else {
            ""
        }
    } else {
        &spoken
    });

    chrome::status(
        "Pyramid",
        active.progress(),
        None, // The draw count is already shown at the stock.
        look.show_timer,
    );
    chrome::note_shown(chrome::Tool::PileHelp);
    if confirm.is_none() && !motion.active() {
        let rules = active.rules();
        let zone_of = |spot: PyramidSpot| match spot {
            PyramidSpot::Stock => {
                solgame_app::announcer::at(rules, Zone::Stock, None).map(|(id, _)| id)
            }
            PyramidSpot::Card(source) => active.game().zone_of(source),
        };
        pile_help::show_generic(
            rules,
            pyramid_board::hit(&view, pointer()).and_then(zone_of),
            keys.then(|| active.focus().and_then(zone_of)).flatten(),
        );
    }
}
