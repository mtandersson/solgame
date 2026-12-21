//! Draws the cards of any shared-engine table from its zones alone: every
//! pile in the board's drawing order, fanned bands, face-down backs, empty
//! outlines, the deal animation, and the selection and keyboard focus frames.
//! Chrome and labels outside the piles stay with the caller.

use crate::{
    Appearance, DealMotion, Dealt, art, board_band, board_face, card_back_themed, card_flight,
    draw_dealing, empty, face_band, face_themed, focus_frame, paint_deal_frame, rgb,
};
use macroquad::prelude::{Color, Rect, WHITE, draw_line, draw_rectangle};
use solgame_app::generic_board::GenericBoard;
use solgame_app::stock_display::{StockAmounts, StockDisplay};
use solgame_core::engine::{RuleGame, ZoneId, ZoneRole};

/// What the caller decides about one drawing of the table.
pub struct Paint<'a> {
    pub look: Appearance,
    pub motion: DealMotion,
    /// Show the keyboard focus frame.
    pub keys: bool,
    /// The focused card (zone and index; the index is ignored on stacked piles).
    pub focus: Option<(ZoneId, usize)>,
    /// The picked-up card, framed whether or not the keyboard is in use.
    pub selected: Option<(ZoneId, usize)>,
    /// Visible single-card slots selected for one group removal.
    pub selected_group: &'a [ZoneId],
    /// Where dealt cards fly from.
    pub deal_from: Rect,
    /// Position of a card in the deal under way; `None` for cards that never fly.
    /// A card's band shows once the card above it (index + 1) has landed.
    pub deal_order: &'a dyn Fn(ZoneId, usize) -> Option<usize>,
    pub deal_total: usize,
    /// Finite amounts not already labeled by the variant next to this stock.
    pub stock_amounts: StockAmounts,
    /// Report cards to the shared glide queue, so moves glide and turns flip.
    /// The caller brackets the frame with `card_flight` begin and `draw_flights`.
    pub track: bool,
    /// Cards newly shown on the waste glide in from the stock (Klondike's draw).
    pub waste_from_stock: bool,
    /// How many of a zone's cards (it holds the second argument) stay on the
    /// board; the rest are dragged or flying off. Usually `held::zone_shown`.
    pub shown: &'a dyn Fn(ZoneId, usize) -> usize,
    /// Where a card of a stacked pile shows apart from the stack, as in a
    /// draw-three waste fan; `None` keeps it hidden under the top card.
    pub spread: &'a dyn Fn(ZoneId, usize) -> Option<Rect>,
    /// The outline of an empty pile: `None` draws nothing, `Some(label)` an outline.
    pub empty: &'a dyn Fn(ZoneId) -> Option<Option<&'static str>>,
    /// Face-up copies of this card get an outline (the card overview, #497).
    pub locate: Option<solgame_core::Card>,
    /// A card that is shown but cannot be played (covered in Pyramid) is
    /// dimmed; the zone and index of the card.
    pub dimmed: &'a dyn Fn(ZoneId, usize) -> bool,
}

const FOCUS: u32 = 0xa6e7dc;
const LOCATE: u32 = 0xffd23f;
const DIM: Color = Color::new(0.09, 0.21, 0.17, 0.21);

/// Paint only the actionable outline; callers continue to render physical cards
/// and keep their original hitboxes, even when the supply is exhausted.
pub fn empty_stock(slot: Rect, display: StockDisplay, amounts: StockAmounts) {
    let (label, exhausted, ready) = match display {
        StockDisplay::Cards => {
            empty(slot, None);
            return;
        }
        StockDisplay::Ready(label) => (label, false, true),
        StockDisplay::Waiting(label) | StockDisplay::Blocked(label) => (label, false, false),
        StockDisplay::Exhausted(label) => (label, true, false),
        StockDisplay::PassiveEmpty => ("Empty", true, false),
    };
    let contrast = crate::view_options::current().contrast;
    empty(slot, None);
    if exhausted {
        // An inset, subdued slot with a strike below the caption stands out
        // from the interactive outline, even without color or motion.
        if !contrast {
            crate::art::plate(
                Rect::new(slot.x + 2., slot.y + 2., slot.w - 4., slot.h - 4.),
                4.,
                rgb(0x182b29),
            );
        }
        let center = slot.center();
        let half = 9_f32.min(slot.w * 0.18);
        draw_line(
            center.x - half,
            center.y + 14.,
            center.x + half,
            center.y + 14.,
            2.,
            if contrast { WHITE } else { rgb(0x9caeaa) },
        );
    }
    let quantity = if exhausted {
        None
    } else {
        amounts.captions().next()
    };
    if let Some((number, unit)) = quantity.as_deref().and_then(|text| text.split_once(' ')) {
        if let Some(
            [
                (action_y, action_size),
                (number_y, number_size),
                (unit_y, unit_size),
            ],
        ) = compact_quantity_lines(slot)
        {
            let ink = if contrast || ready {
                WHITE
            } else {
                rgb(0xc9d8d1)
            };
            stock_caption(slot, label, action_y, action_size, ink);
            stock_caption(slot, number, number_y, number_size, ink);
            stock_caption(slot, unit, unit_y, unit_size, ink);
            return;
        }
    }
    let center = slot.center();
    stock_caption(
        slot,
        label,
        center.y
            + if quantity.is_some() {
                -3.
            } else if exhausted {
                1.
            } else {
                5.
            },
        17.,
        if contrast {
            WHITE
        } else if ready {
            rgb(0xe4f6ed)
        } else {
            rgb(0xc9d8d1)
        },
    );
    if let Some(quantity) = quantity {
        stock_caption(
            slot,
            &quantity,
            center.y + 13.,
            15.,
            if contrast { WHITE } else { rgb(0xc9d8d1) },
        );
    }
}

/// A tall, narrow empty control (such as Gaps) has more vertical than
/// horizontal room. Keep the number large rather than squeezing three words
/// onto one line.
fn compact_quantity_lines(slot: Rect) -> Option<[(f32, f32); 3]> {
    let center = slot.center().y;
    (slot.w <= 72. && slot.h >= 64.).then_some([
        (center - 17., 15.),
        (center + 5., 23.),
        (center + 22., 14.),
    ])
}

/// Captions may also sit below a native pile; fit them to the same width.
pub fn stock_caption(
    slot: Rect,
    label: &str,
    y: f32,
    nominal: f32,
    ink: macroquad::prelude::Color,
) {
    let room = (slot.w - 8.).max(1.);
    let size = (nominal * room / art::text_width(label, nominal).max(1.))
        .clamp(1., nominal)
        .floor();
    crate::centered(label, slot.center().x, y, size, ink);
}

const SUPPLY_LINE: f32 = 14.;

/// Reserve a caption gutter without moving the card, any pile, or a hitbox.
fn stock_count_rect(
    slot: Rect,
    play: Rect,
    lines: usize,
    occupied: impl Fn(Rect) -> bool,
) -> Option<Rect> {
    let h = SUPPLY_LINE * lines as f32;
    if slot.w > play.w || h > play.h {
        return None;
    }
    let gap = 4.;
    let aligned_x = slot.x.clamp(play.x, play.right() - slot.w);
    let aligned_y = (slot.center().y - h / 2.).clamp(play.y, play.bottom() - h);
    [
        (aligned_x, slot.bottom() + gap),
        (aligned_x, slot.y - h - gap),
        (slot.right() + gap, aligned_y),
        (slot.x - slot.w - gap, aligned_y),
    ]
    .into_iter()
    .map(|(x, y)| Rect::new(x, y, slot.w, h))
    .find(|r| {
        r.x >= play.x
            && r.y >= play.y
            && r.right() <= play.right()
            && r.bottom() <= play.bottom()
            && !occupied(*r)
    })
}

/// Paint nonempty stock counts away from card art. Very dense layouts can put
/// them in the always-visible feedback line instead.
pub fn stock_count(game: &RuleGame, board: &GenericBoard, amounts: StockAmounts) -> Option<String> {
    let stock = game.spec().first_of(ZoneRole::Stock)?;
    if game.zone(stock).is_empty() {
        // Empty controls already show their action, budget, or exhaustion.
        return None;
    }
    let slot = board.slot(stock)?;
    let labels: Vec<_> = amounts.captions().collect();
    if labels.is_empty() {
        return None;
    }
    let visible = crate::viewport::projected();
    if !visible.overlaps(&slot) {
        return None;
    }
    let top = visible.y.max(crate::chrome::HEADER);
    let bottom = visible.bottom().min(crate::chrome::message_top());
    let play = Rect::new(visible.x, top, visible.w, (bottom - top).max(0.));
    let Some(area) = stock_count_area(game, board, stock, slot, play, labels.len()) else {
        return Some(labels.join(" · "));
    };
    let ink = if crate::view_options::current().contrast {
        WHITE
    } else {
        rgb(0xe4f6ed)
    };
    for (i, label) in labels.iter().enumerate() {
        stock_caption(area, label, area.y + 11. + i as f32 * SUPPLY_LINE, 13., ink);
    }
    None
}

fn stock_count_area(
    game: &RuleGame,
    board: &GenericBoard,
    stock: ZoneId,
    slot: Rect,
    play: Rect,
    lines: usize,
) -> Option<Rect> {
    let obstacles: Vec<_> = board
        .draw_order(game)
        .into_iter()
        .filter(|&zone| zone != stock)
        .filter_map(|zone| {
            let base = board.slot(zone)?;
            let cards = board.card_rects(game, zone);
            let area = cards.into_iter().fold(base, |a, b| {
                let x = a.x.min(b.x);
                let y = a.y.min(b.y);
                Rect::new(
                    x,
                    y,
                    a.right().max(b.right()) - x,
                    a.bottom().max(b.bottom()) - y,
                )
            });
            Some(area)
        })
        .collect();
    stock_count_rect(slot, play, lines, |r| {
        obstacles.iter().any(|o| o.overlaps(&r))
    })
}

fn blocked_stock(slot: Rect, label: &str) {
    // Keep the card back visible around the note so this cannot be mistaken
    // for an exhausted stock. Contrast and text both signal the temporary block.
    let contrast = crate::view_options::current().contrast;
    let band = Rect::new(slot.x + 3., slot.center().y - 10., slot.w - 6., 20.);
    if contrast {
        art::plate(band, 3., WHITE);
        art::plate(
            Rect::new(band.x + 1., band.y + 1., band.w - 2., band.h - 2.),
            3.,
            macroquad::prelude::BLACK,
        );
    } else {
        art::plate(band, 3., rgb(0x182b29));
    }
    let size = (15. * (band.w - 6.).max(1.) / art::text_width(label, 15.).max(1.))
        .min(15.)
        .floor();
    crate::centered(label, band.center().x, band.center().y + 4., size, WHITE);
}

/// Every pile of the table. Stacked piles show their top card only.
pub fn draw_cards(game: &RuleGame, board: &GenericBoard, paint: &Paint) {
    let total = paint.deal_total;
    let stock = game.spec().first_of(ZoneRole::Stock);
    let stock_display = StockDisplay::for_game(game);
    use solgame_app::host::{BoardView, Pile};
    let view = BoardView { game, board };
    let deal = if paint.motion.active() && total > 0 {
        // Keep an ordinal even for a temporarily unprojected card so later
        // cards preserve their stagger. Absent destinations never get drawn.
        let mut targets = vec![paint.deal_from; total];
        for pile in view.piles() {
            for (index, rect) in pile.rects.into_iter().enumerate() {
                if let Some(target) = (paint.deal_order)(pile.zone, index)
                    .and_then(|ordinal| targets.get_mut(ordinal))
                {
                    *target = (paint.spread)(pile.zone, index).unwrap_or(rect);
                }
            }
        }
        paint.motion.sample(paint.deal_from, &targets)
    } else {
        Vec::new()
    };
    let phase = |ordinal: usize| deal.get(ordinal).copied().unwrap_or(Dealt::Landed);
    for Pile {
        zone,
        slot,
        mut rects,
        fanned,
    } in view.piles()
    {
        let all = game.zone(zone);
        // Cards being dragged are drawn under the pointer, not on their pile.
        let cards = &all[..(paint.shown)(zone, all.len()).min(all.len())];
        rects.truncate(cards.len());
        let mut start = cards.len().saturating_sub(1);
        if !fanned {
            for (index, rect) in rects.iter_mut().enumerate() {
                if let Some(spread) = (paint.spread)(zone, index) {
                    *rect = spread;
                    start = start.min(index);
                }
            }
        }
        if cards.is_empty() {
            if let Some(label) = (paint.empty)(zone) {
                if Some(zone) == stock {
                    if let Some(display) = stock_display {
                        empty_stock(slot, display, paint.stock_amounts);
                    }
                } else {
                    empty(slot, label);
                }
            }
        }
        if fanned {
            start = 0;
        }
        let from_stock = paint.track
            && paint.waste_from_stock
            && game.spec().zones[zone.index()].role == ZoneRole::Waste;
        if from_stock {
            let stock = game.spec().first_of(ZoneRole::Stock);
            card_flight::with(|f| f.spawn_from(stock.and_then(|z| board.slot(z))));
        }
        // During an opening, even cards that will be covered on a
        // stacked destination need a flight of their own.
        if paint.motion.active() && !fanned {
            if let Some(top_landed) = (0..cards.len()).rfind(|&index| {
                (paint.deal_order)(zone, index).is_none_or(|o| phase(o) == Dealt::Landed)
            }) {
                start = start.min(top_landed);
            }
        }
        let mut landed = vec![true; cards.len()];
        let first = if paint.motion.active() { 0 } else { start };
        for (index, (state, &rect)) in cards.iter().zip(&rects).enumerate().skip(first) {
            let ordinal = (paint.deal_order)(zone, index);
            if let Some(ordinal) = ordinal {
                if !paint_deal_frame(paint.motion, phase(ordinal), state.card, state.face_up) {
                    landed[index] = false;
                    continue;
                }
            }
            if index < start {
                continue;
            }
            let next_landed =
                (paint.deal_order)(zone, index + 1).is_none_or(|o| phase(o) == Dealt::Landed);
            let band = rects
                .get(index + 1)
                .filter(|_| fanned && next_landed)
                .map(|next| Rect::new(rect.x, rect.y, rect.w, next.y - rect.y));
            crate::card_peek::painted(
                rect,
                (state.face_up && game.spec().zones[zone.index()].role != ZoneRole::Stock)
                    .then_some(state.card),
            );
            match (state.face_up, band, paint.track) {
                // Face-down places are noted even untracked, so a turned card flips.
                (false, _, _) => {
                    card_flight::with(|f| f.note_down(rect));
                    card_back_themed(rect, paint.look.back);
                }
                (true, Some(band), true) => board_band(band, state.card, paint.look.face),
                (true, Some(band), false) => {
                    art::face_turning(band, |r| face_band(r, state.card, paint.look.face))
                }
                (true, None, true) => board_face(rect, state.card, paint.look.face),
                (true, None, false) => {
                    art::face_turning(rect, |r| face_themed(r, state.card, paint.look.face))
                }
            }
            if state.face_up && (paint.dimmed)(zone, index) {
                draw_rectangle(rect.x, rect.y, rect.w, rect.h, DIM);
            }
        }
        if from_stock {
            card_flight::with(|f| f.spawn_from(None));
        }
        // A stacked pile whose card is still on its way shows its outline.
        if !fanned && !landed.iter().any(|&card| card) && !landed.is_empty() {
            if let Some(label) = (paint.empty)(zone) {
                empty(slot, label);
            }
        }
        if Some(zone) == stock && landed.last() == Some(&true) {
            if let Some(&rect) = rects.last() {
                if let Some(StockDisplay::Blocked(label)) = stock_display {
                    blocked_stock(rect, label);
                }
            }
        }
        if let Some(wanted) = paint.locate {
            for (index, (state, &rect)) in cards.iter().zip(&rects).enumerate() {
                // A stacked pile shows only its top card (or a spread-out one).
                let drawn =
                    fanned || index + 1 == cards.len() || (paint.spread)(zone, index).is_some();
                if drawn && state.face_up && state.card == wanted && landed[index] {
                    // On a fanned pile only the part not covered by the next card shows.
                    let shown = rects
                        .get(index + 1)
                        .filter(|_| fanned)
                        .map_or(rect, |next| {
                            if next.y - rect.y > 1. {
                                Rect::new(rect.x, rect.y, rect.w, next.y - rect.y)
                            } else if next.x - rect.x > 1. {
                                Rect::new(rect.x, rect.y, next.x - rect.x, rect.h)
                            } else {
                                rect
                            }
                        });
                    focus_frame(shown, rgb(LOCATE));
                }
            }
        }
        if paint.motion.active() {
            continue;
        }
        let frames = [
            (
                paint
                    .selected
                    .or_else(|| paint.selected_group.contains(&zone).then_some((zone, 0))),
                true,
            ),
            (paint.focus.filter(|_| paint.keys), false),
        ];
        for (spot, selected) in frames {
            let Some((_, index)) = spot.filter(|(z, _)| *z == zone) else {
                continue;
            };
            let at = if fanned {
                index
            } else {
                cards.len().saturating_sub(1)
            };
            // Frame only a card that is drawn: not one being dragged or gone.
            if !landed.get(at).copied().unwrap_or(true)
                || fanned && !cards.is_empty() && index >= cards.len()
            {
                continue;
            }
            let rect = if fanned {
                rects.get(index).copied().unwrap_or(slot)
            } else {
                rects.last().copied().unwrap_or(slot)
            };
            if selected {
                art::selection_frame(rect);
            } else {
                focus_frame(rect, rgb(FOCUS));
            }
        }
    }

    // The logical stock still holds its own settled cards. These offset
    // backs represent only the part of the opening deal yet to depart.
    let origin = paint.deal_from;
    let layer_step = (origin.w * 0.02).min(2.5);
    let layers = paint.motion.source_depth(&deal);
    let offset = layers.saturating_sub(1) as f32 * layer_step;
    let back = card_table::Rect::new(origin.x + offset, origin.y + offset, origin.w, origin.h);
    if let Some(pile) = card_table::Pile::fan(back, (-layer_step, -layer_step), layers) {
        for slot in pile.slots(None) {
            let r = slot.rect;
            card_back_themed(Rect::new(r.x, r.y, r.w, r.h), paint.look.back);
        }
    }
    draw_dealing(paint.look);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_supply_uses_a_clear_gutter_or_defers_to_feedback() {
        let play = Rect::new(0., 74., 1000., 567.);
        let slot = Rect::new(30., 108., 86., 108.);
        let next = Rect::new(30., 250., 86., 108.);
        let below = stock_count_rect(slot, play, 2, |r| next.overlaps(&r)).unwrap();
        assert_eq!(below, Rect::new(30., 220., 86., 28.));
        assert!(!slot.overlaps(&below));
        assert_eq!(stock_count_rect(slot, play, 2, |_| true), None);
        let covered_below = Rect::new(30., 218., 86., 108.);
        assert!(
            stock_count_rect(slot, play, 2, |r| covered_below.overlaps(&r))
                .is_some_and(|r| r.bottom() < slot.y && r.y >= play.y)
        );
    }

    #[test]
    fn caption_aligns_to_the_visible_part_of_stock_at_a_pan_edge() {
        let slot = Rect::new(30., 108., 86., 108.);
        let projected = Rect::new(50., 74., 500., 265.);
        let area = stock_count_rect(slot, projected, 1, |_| false).unwrap();
        assert_eq!((area.x, area.y), (50., 220.));
        assert!(area.right() <= projected.right());
        let near_bottom = Rect::new(30., 210., 86., 108.);
        let area = stock_count_rect(near_bottom, projected, 2, |_| false).unwrap();
        assert_eq!((area.x, area.bottom()), (50., 206.));
        assert!(!area.overlaps(&near_bottom));
    }

    #[test]
    fn emperor_and_vegas_use_under_stock_space_on_responsive_boards() {
        use macroquad::prelude::vec2;
        use solgame_core::engine::{forty_thieves::EMPEROR, registry};

        let emperor = registry::lookup_str(EMPEROR).unwrap().start(25).unwrap();
        let vegas =
            solgame_app::klondike_game::KlondikeGame::vegas(5, solgame_core::DrawProfile::Three);
        for size in [
            vec2(640., 480.),
            vec2(1000., 685.),
            vec2(2048., 1566.),
            vec2(2390., 510.),
            vec2(720., 1100.),
        ] {
            let _viewport = crate::Viewport::new(size, vec2(crate::W, crate::H));
            let bounds = crate::viewport::visible();
            let play = Rect::new(
                bounds.x,
                crate::chrome::HEADER,
                bounds.w,
                crate::chrome::message_top() - crate::chrome::HEADER,
            );
            for (game, lines, layout) in [
                (&emperor, 1, GenericBoard::layout_for_game(&emperor)),
                (vegas.rules(), 2, solgame_app::board::BoardLayout::KLONDIKE),
            ] {
                let board = GenericBoard::new(game, layout);
                let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
                let slot = board.slot(stock).unwrap();
                let area = stock_count_area(game, &board, stock, slot, play, lines).unwrap();
                assert!(area.y > slot.bottom(), "{size:?} {slot:?} {area:?}");
                assert!(area.bottom() < play.bottom());
                assert!(
                    board
                        .hit(game, slot.center())
                        .is_some_and(|hit| hit.zone == stock)
                );
                assert!(board.hit(game, area.center()).is_none());
            }
        }
        let _viewport = crate::Viewport::new(vec2(crate::W, crate::H), vec2(crate::W, crate::H));
    }

    #[test]
    fn gaps_stock_reserves_a_large_digit_between_separate_action_and_unit_lines() {
        let slot = Rect::new(33., 515., 66., 84.);
        let [
            (action, action_size),
            (number, number_size),
            (unit, unit_size),
        ] = compact_quantity_lines(slot).unwrap();
        assert!(action - action_size > slot.y);
        assert!(action < number && number < unit && unit < slot.bottom());
        assert!(number_size > action_size && number_size > unit_size);
        assert!(compact_quantity_lines(Rect::new(0., 0., 66., 55.)).is_none());
        assert!(compact_quantity_lines(Rect::new(0., 0., 117., 145.)).is_none());
    }
}
