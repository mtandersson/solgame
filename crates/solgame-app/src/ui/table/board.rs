//! Drawing a deal in play: the shell around it, its piles and what moves on it.

use crate::appearance::Appearance;
use crate::art::{card_back_themed, centered, face_themed, plate, rgb, words};
use crate::deal_motion::{DealMotion, Dealt};
use crate::foundation_motion::FoundationMotion;
use crate::ui::table::{pyramid, spider};
use crate::{
    art, board_render, card_overview, chrome, drop_targets, generic_deal_piles, generic_hit,
    generic_layout, held, klondike_family, pile_help, pointer, run_clear, said, toolbar,
    view_options, viewport, Action, AutoIndicator, CH, CW, TOP,
};
use macroquad::prelude::*;
use solgame_app::clock::{Clock, SystemClock};
use solgame_app::generic_board::GenericBoard;
use solgame_app::generic_table::GenericTable;
use solgame_app::stock_display::{StockAmounts, StockDisplay};
use solgame_core::engine::{Game as _, Outcome as GenericOutcome, RuleGame, ZoneRole};
use solgame_core::DrawProfile;

/// The court cards that belong on this place, where only some of them do.
fn court_place(game: &RuleGame, zone: solgame_core::engine::ZoneId) -> &'static str {
    use solgame_core::{engine::EmptyAccepts, Rank};
    let court = [Rank::Jack, Rank::Queen, Rank::King];
    let named = match game.spec().zones[zone.index()].empty_override {
        Some(EmptyAccepts::Rank(rank)) if game.spec().pair.is_some() => Some(rank),
        Some(EmptyAccepts::AllBut(ranks)) => {
            let mut fits = court.into_iter().filter(|rank| !ranks.contains(rank));
            fits.next().filter(|_| fits.next().is_none())
        }
        _ => None,
    };
    match named {
        Some(Rank::Jack) => "Jack",
        Some(Rank::Queen) => "Queen",
        Some(Rank::King) => "King",
        _ => "",
    }
}

/// What each row and column is worth, at its end.
fn hand_points(game: &RuleGame, board: &GenericBoard) {
    let ink = crate::table_theme::caption();
    for hand in game.hands() {
        let Some(last) = hand.zones.last().and_then(|&zone| board.slot(zone)) else {
            continue;
        };
        let points = hand.points.to_string();
        if hand.upright {
            centered(&points, last.center().x, last.bottom() + 18., 17., ink);
        } else {
            let text = hand.name.unwrap_or(&points);
            words(text, last.right() + 10., last.center().y + 6., 17., ink);
        }
    }
}

pub(crate) fn empty(r: Rect, caption: Option<&str>) {
    if view_options::current().contrast {
        plate(r, 5., WHITE);
        plate(Rect::new(r.x + 3., r.y + 3., r.w - 6., r.h - 6.), 3., BLACK);
    } else {
        crate::table_theme::slot(r);
    }
    if let Some(t) = caption {
        centered(
            t,
            r.x + r.w / 2.,
            r.y + r.h / 2. + 5.,
            17.,
            crate::table_theme::caption(),
        );
    }
}
pub(crate) fn draw_foundation_motion(motion: &FoundationMotion, now: f64) {
    let layout = solgame_app::board::BoardLayout::KLONDIKE;
    for (suit, phase) in motion.active(now) {
        let Some(rect) = layout.slot(solgame_app::board::Zone::Foundation(suit)) else {
            continue;
        };
        let margin = 1.5 + phase * 4.0;
        let mut color = rgb(0xffd88b);
        color.a = (1.0 - phase) * 0.82;
        draw_rectangle_lines(
            rect.x - margin,
            rect.y - margin,
            rect.w + margin * 2.0,
            rect.h + margin * 2.0,
            2.0,
            color,
        );
    }
}

thread_local! {
    pub(crate) static DEALING: std::cell::RefCell<Vec<(Rect, f32, Option<solgame_core::Card>)>> = const {
        std::cell::RefCell::new(Vec::new())
    };
}

/// Register a card in the shared opening draw pass; true means paint its
/// authoritative face at the destination now.
pub(crate) fn paint_dealt(
    motion: DealMotion,
    origin: Rect,
    (ordinal, total): (usize, usize),
    (target, angle): (Rect, f32),
    card: solgame_core::Card,
    face_up: bool,
) -> bool {
    match motion.place(origin, ordinal, total, target) {
        Dealt::Waiting => false,
        Dealt::Flying(at) => {
            // An opening card leaves the source face down and is revealed
            // only once the settled board shows it. Spider's later stock row
            // retains its existing face-up motion.
            let face = (motion.is_spider_stock_row() && face_up).then_some(card);
            DEALING.with(|d| d.borrow_mut().push((at, angle, face)));
            false
        }
        Dealt::Landed => true,
    }
}

/// Draw the cards flying out of the deck above everything else.
pub(crate) fn draw_dealing(look: Appearance) {
    for (rect, angle, face) in DEALING.with(|d| std::mem::take(&mut *d.borrow_mut())) {
        art::turned(rect, angle, || {
            if let Some(card) = face {
                face_themed(rect, card, look.face);
            } else {
                card_back_themed(rect, look.back);
            }
        });
    }
}

/// The buttons that every game shows.
pub(crate) const TOOLBAR: [chrome::Tool; 12] = [
    chrome::Tool::Games,
    chrome::Tool::History,
    chrome::Tool::Save,
    chrome::Tool::Resume,
    chrome::Tool::Help,
    chrome::Tool::Look,
    chrome::Tool::New,
    chrome::Tool::Replay,
    chrome::Tool::Undo,
    chrome::Tool::Redo,
    chrome::Tool::Hint,
    chrome::Tool::Auto,
];

/// The table without anything on it.
pub(crate) fn background(look: Appearance) {
    clear_background(look.table.margin());
    if view_options::current().contrast {
        clear_background(BLACK);
    } else {
        look.table.draw(viewport::visible());
    }
}

pub(crate) fn shell(look: Appearance, _title: &str) {
    background(look);
    chrome::header();
}

/// Count the stock and name the waste under a Klondike board.
pub(crate) fn klondike_captions(game: &RuleGame, b: &GenericBoard, amounts: StockAmounts) {
    let spec = game.spec();
    if let Some((stock, slot)) = spec
        .first_of(ZoneRole::Stock)
        .and_then(|zone| Some((zone, b.slot(zone)?)))
    {
        if amounts.current.is_none() {
            centered(
                &format!("STOCK  {}", game.zone(stock).len()),
                slot.x + CW / 2.,
                slot.y + CH + 21.,
                17.,
                crate::table_theme::caption(),
            );
        }
    }
    if let Some((waste, slot)) = spec
        .first_of(ZoneRole::Waste)
        .and_then(|zone| Some((zone, b.slot(zone)?)))
    {
        // Under the middle of the fan that the last draw left.
        let rects = b.card_rects(game, waste);
        let fan = &rects[rects.len().saturating_sub(game.waste_fan())..];
        let area = fan.iter().fold(slot, |area, card| area.combine_with(*card));
        centered(
            "WASTE",
            area.center().x,
            area.bottom() + 21.,
            15.,
            crate::table_theme::caption(),
        );
    }
}

pub(crate) fn render_generic(
    active: &GenericTable,
    keys: bool,
    confirm: Option<Action>,
    look: Appearance,
    motion: DealMotion,
) {
    let klondike = klondike_family(&active.game);
    let draw = active.klondike_draw();
    // Both draw profiles are one game to the player.
    let title = if draw.is_some() {
        "Klondike"
    } else {
        active.variant().title()
    };
    shell(look, title);
    let mut tools = TOOLBAR.to_vec();
    if klondike {
        tools.extend([chrome::Tool::Change, chrome::Tool::Finish]);
    }
    if draw.is_some() {
        tools.push(chrome::Tool::Draw);
    }
    toolbar(
        active.can_redo(),
        &tools,
        confirm,
        AutoIndicator::new(active.autoplay_enabled(), active.autoplay),
        active.is_finishing(),
        draw,
    );
    let layout = generic_layout(active);
    // While a run is shown card by card, the board is a step on the way there.
    let flight = active.supermove_frame();
    let game = flight.as_ref().map_or(&active.game, |step| step.before);
    let b = flight.as_ref().map_or_else(
        || GenericBoard::new(game, layout),
        |step| step.board(game, layout),
    );
    // A table that fits its rows to the window has no room between them for titles.
    let titled = !b.is_large();
    let safe_home = active.safe_home();
    let cells = safe_home
        .then(|| game.spec().zones_of(ZoneRole::Cell))
        .filter(|cells| !cells.is_empty());
    let homes = game.spec().zones_of(ZoneRole::Foundation);
    if !titled {
        // The piles speak for themselves.
    } else if let Some(cells) = &cells {
        for (zone, title) in [
            (cells.first(), "FREE CELLS"),
            (homes.first(), "FOUNDATIONS"),
        ] {
            if let Some(rect) = zone.and_then(|&zone| b.slot(zone)) {
                words(
                    title,
                    rect.x,
                    rect.bottom() + 23.,
                    17.,
                    crate::table_theme::caption(),
                );
            }
        }
    } else if klondike {
        let first = homes.iter().filter_map(|&zone| b.slot(zone));
        if let Some(rect) = first.min_by(|a, b| a.x.total_cmp(&b.x)) {
            words(
                "FOUNDATIONS",
                rect.x,
                rect.bottom() + 21.,
                17.,
                crate::table_theme::caption(),
            );
        }
    }
    let amounts = StockAmounts::for_game(game);
    let pyramid = pyramid::is_pyramid(game);
    // A Spider board counts its completed runs and captions its stock itself.
    let counter = b.counts_completed_runs();
    let stock_row = counter && motion.is_spider_stock_row();
    let removed = game.spec().first_of(ZoneRole::Discard);
    let (deal_zones, deal_lens) = if stock_row {
        let columns = game.spec().zones_of(ZoneRole::Tableau);
        let lens = columns.iter().map(|&zone| game.zone(zone).len()).collect();
        (columns, lens)
    } else if motion.active() {
        generic_deal_piles(game, &b)
    } else {
        (Vec::new(), Vec::new())
    };
    let view = viewport::visible();
    let deck = game
        .spec()
        .first_of(ZoneRole::Stock)
        .and_then(|zone| b.slot(zone))
        .unwrap_or_else(|| Rect::new(view.x + (view.w - CW) / 2., TOP, CW, CH));
    let feed = game.spec().refill.filter(|rule| {
        rule.from == ZoneRole::Stock
            && rule.to == ZoneRole::Reserve
            && game.spec().zones_of(rule.to).len() == 1
    });
    board_render::draw_cards(
        game,
        &b,
        &board_render::Paint {
            selected_group: active.group_selection(),
            locate: card_overview::locating().or(game.last_card()),
            dimmed: &|zone, _| pyramid && pyramid::covered(game, zone),
            look,
            motion,
            keys,
            focus: flight
                .is_none()
                .then_some((active.focus.zone, active.focus.index)),
            selected: active
                .selected
                .filter(|_| flight.is_none())
                .map(|s| (s.zone, s.index)),
            deal_from: deck,
            deal_order: &|zone, index| {
                let col = deal_zones.iter().position(|&id| id == zone)?;
                if stock_row {
                    // A stock row flies one card per column.
                    (index + 1 == deal_lens[col]).then_some(col)
                } else {
                    (index < deal_lens[col]).then(|| DealMotion::rank(&deal_lens, col, index))
                }
            },
            deal_total: if stock_row {
                deal_lens.len()
            } else {
                deal_lens.iter().sum()
            },
            // A pyramid captions its own stock count below the pile.
            stock_amounts: if pyramid || counter {
                StockAmounts::default()
            } else {
                amounts
            },
            track: flight.is_none(),
            // A pyramid's removed pile shows as one counted card back.
            shown: &|zone, len| {
                if let Some(step) = &flight {
                    // The one flying card is drawn once above the other cards.
                    len.saturating_sub(usize::from(zone == step.from))
                } else if pyramid && Some(zone) == removed {
                    0
                } else {
                    held::zone_shown(zone, len)
                }
            },
            spread: &|zone, index| b.fanned_rect(game, zone, index),
            empty: &|zone| {
                if pyramid {
                    // Only the stock and the waste keep an outline.
                    let role = game.spec().zones[zone.index()].role;
                    return matches!(role, ZoneRole::Stock | ZoneRole::Waste).then_some(None);
                }
                b.shows_empty(game, zone).then(|| {
                    Some(match game.spec().zones[zone.index()].role {
                        // The "FREE CELLS" heading already names these.
                        ZoneRole::Cell if safe_home && titled => "",
                        ZoneRole::Cell if game.spec().zones[zone.index()].opens_after.is_some() => {
                            if game.is_open(zone) {
                                "Pocket"
                            } else {
                                "Closed"
                            }
                        }
                        ZoneRole::Cell if game.spec().hands.is_some() => "Crib",
                        ZoneRole::Cell if !game.is_open(zone) => "Gone",
                        ZoneRole::Cell if game.spec().zones[zone.index()].vanishes => "Once",
                        ZoneRole::Cell => "Cell",
                        // Board paint supplies the same stock status as native games.
                        ZoneRole::Stock => "",
                        ZoneRole::Waste if klondike => "",
                        ZoneRole::Waste if game.spec().hands.is_some() => "Starter",
                        ZoneRole::Waste => "Waste",
                        ZoneRole::Discard if active.uses_group_selection() => "Confirm group",
                        ZoneRole::Discard if game.spec().jokers > 0 => "Jokers",
                        ZoneRole::Discard => "Discard",
                        ZoneRole::Reserve
                            if game.spec().deal_row.is_some_and(|row| {
                                matches!(
                                    row.width,
                                    solgame_core::engine::DealRowWidth::DivertFinalPartial {
                                        to: ZoneRole::Reserve
                                    }
                                )
                            }) =>
                        {
                            "Grace"
                        }
                        ZoneRole::Reserve if feed.is_some() => "Empty",
                        ZoneRole::Reserve => "Reserve",
                        ZoneRole::Tableau if feed.is_some() => "Park",
                        ZoneRole::Tableau => court_place(game, zone),
                        _ => "",
                    })
                })
            },
        },
    );
    let supply = if pyramid {
        pyramid::render_side_piles(game, &b, look);
        None
    } else if counter {
        spider::render_counter(game, &b);
        None
    } else {
        board_render::stock_count(game, &b, amounts)
    };
    if let Some(feed) = feed {
        for (role, label) in [(feed.from, "Stock"), (feed.to, "Next card")] {
            if let Some(area) = game.spec().first_of(role).and_then(|zone| b.slot(zone)) {
                centered(
                    label,
                    area.center().x,
                    area.y - 10.,
                    17.,
                    crate::table_theme::caption(),
                );
            }
        }
    }
    hand_points(game, &b);
    if counter {
        run_clear::draw(SystemClock.now().as_secs_f64(), look);
    }
    if klondike && titled {
        klondike_captions(game, &b, amounts);
    }
    if let Some(step) = &flight {
        if let Some(rect) = step.rect(layout) {
            face_themed(rect, step.card, look.face);
        }
    } else {
        if look.drop_hints {
            drop_targets::shared(active, &b);
        }
        crate::fit_cues::draw(active, &b);
        held::draw(look);
    }
    if active.uses_group_selection() {
        if let Some(slot) = game
            .spec()
            .first_of(ZoneRole::Discard)
            .and_then(|zone| b.slot(zone))
        {
            let label = if active.group_ready() {
                "Remove group"
            } else {
                "Discard"
            };
            centered(
                label,
                slot.center().x,
                slot.bottom() + 20.,
                15.,
                crate::table_theme::caption(),
            );
        }
    }
    let stock = game
        .spec()
        .first_of(ZoneRole::Stock)
        .map_or(0, |zone| game.zone(zone).len());
    let said: String = if confirm == Some(Action::Rules) {
        match draw {
            Some(DrawProfile::Three) => "Start a new Draw 1 deal? Press F6 again or Esc to cancel.",
            _ => "Start a new Draw 3 deal? Press F6 again or Esc to cancel.",
        }
        .into()
    } else if confirm.is_some() {
        "Repeat the command to confirm or Esc to cancel.".into()
    } else if motion.active() {
        "Dealing… Click to skip, or use the keyboard to play.".into()
    } else if active.game.outcome() == GenericOutcome::Won {
        format!("You won! {}", active.announcement())
    } else if let Some(fits) = crate::fit_cues::message(active) {
        fits
    } else if active.is_finishing() {
        format!(
            "Finishing: {} left. Esc or click to stop.",
            active.finish_remaining()
        )
    } else if active.game.outcome() == GenericOutcome::Stuck && look.show_stuck {
        chrome::STUCK.into()
    } else if crate::lost_warning::showing() {
        crate::lost_warning::TEXT.into()
    } else {
        // The outcome of the last action, then where focus is now.
        said(active.message, active.announcement())
    };
    chrome::message_with_supply(&said, supply.as_deref());
    chrome::status(
        if game.spec().id.as_str() == solgame_core::engine::spider::SPIDER_1SUIT {
            "Spider"
        } else {
            title
        },
        active.progress(),
        if counter {
            let (completed, required) = spider::completed_runs(game);
            Some(("Cards left", 13 * (required - completed)))
        } else if safe_home {
            let home: usize = homes.iter().map(|&zone| game.zone(zone).len()).sum();
            let cards = 52 * usize::from(game.spec().decks);
            Some(("Cards left", cards - home))
        } else if let solgame_core::engine::WinRule::HandPoints(goal) = game.spec().win {
            Some(("Goal", goal.into()))
        } else if let Some(total) = game.total() {
            Some(("Total", total as usize))
        } else if pyramid || amounts.current.is_some() {
            None // The same finite amount is already shown at the control.
        } else if game.spec().has_unlimited_redeal() {
            Some((
                "In fans",
                game.spec()
                    .zones_of(ZoneRole::Tableau)
                    .into_iter()
                    .map(|zone| game.zone(zone).len())
                    .sum(),
            ))
        } else {
            Some((
                if StockDisplay::shows_fill_shortcut(game) {
                    "Fill (D)"
                } else {
                    "Stock"
                },
                stock,
            ))
        },
        look.show_timer,
    );
    chrome::note_shown(chrome::Tool::PileHelp);
    if confirm.is_none()
        && !motion.active()
        && flight.is_none()
        && active.game.outcome() != GenericOutcome::Won
    {
        pile_help::show_generic(
            game,
            generic_hit(active, pointer()).map(|spot| spot.zone),
            keys.then_some(active.focus.zone),
        );
    }
}
