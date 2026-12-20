//! Draws the cards of any shared-engine table from its zones alone: every
//! pile in the board's drawing order, fanned bands, face-down backs, empty
//! outlines, the deal animation, and the selection and keyboard focus frames.
//! Chrome and labels outside the piles stay with the caller.

use crate::{
    art, board_band, board_face, card_back_themed, card_flight, empty, face_band, face_themed,
    focus_frame, paint_dealt, rgb, Appearance, DealMotion,
};
use macroquad::prelude::{draw_line, Rect, WHITE};
use solgame_app::generic_board::GenericBoard;
use solgame_app::stock_display::StockDisplay;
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
    /// Where dealt cards fly from.
    pub deal_from: Rect,
    /// Position of a card in the deal under way; `None` for cards that never fly.
    /// A card's band shows once the card above it (index + 1) has landed.
    pub deal_order: &'a dyn Fn(ZoneId, usize) -> Option<usize>,
    pub deal_total: usize,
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
}

const FOCUS: u32 = 0xa6e7dc;
const LOCATE: u32 = 0xffd23f;

/// Paint only the actionable outline; callers continue to render physical cards
/// and keep their original hitboxes, even when the supply is exhausted.
pub fn empty_stock(slot: Rect, display: StockDisplay) {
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
    let text_room = (slot.w - 8.).max(1.);
    let size = (17. * text_room / art::text_width(label, 17.).max(1.))
        .min(17.)
        .floor();
    crate::centered(
        label,
        slot.center().x,
        slot.center().y + if exhausted { 1. } else { 5. },
        size,
        if contrast {
            WHITE
        } else if ready {
            rgb(0xe4f6ed)
        } else {
            rgb(0xc9d8d1)
        },
    );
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
    for zone in board.draw_order(game) {
        let Some(slot) = board.slot(zone) else {
            continue;
        };
        let all = game.zone(zone);
        // Cards being dragged are drawn under the pointer, not on their pile.
        let cards = &all[..(paint.shown)(zone, all.len()).min(all.len())];
        let mut rects = board.card_rects(game, zone);
        rects.truncate(cards.len());
        let fanned = board.fanned(game, zone);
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
                        empty_stock(slot, display);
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
        let mut landed = vec![true; cards.len()];
        for (index, (state, &rect)) in cards.iter().zip(&rects).enumerate().skip(start) {
            let ordinal = (paint.deal_order)(zone, index);
            if let Some(ordinal) = ordinal {
                if !paint_dealt(
                    paint.motion,
                    paint.deal_from,
                    (ordinal, total),
                    rect,
                    state.card,
                    state.face_up,
                ) {
                    landed[index] = false;
                    continue;
                }
            }
            let next_landed =
                (paint.deal_order)(zone, index + 1).is_none_or(|o| paint.motion.landed(o, total));
            let band = rects
                .get(index + 1)
                .filter(|_| fanned && next_landed)
                .map(|next| Rect::new(rect.x, rect.y, rect.w, next.y - rect.y));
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
        }
        if from_stock {
            card_flight::with(|f| f.spawn_from(None));
        }
        // A stacked pile whose card is still on its way shows its outline.
        if !fanned && landed.last() == Some(&false) {
            if let Some(label) = (paint.empty)(zone) {
                empty(slot, label);
            }
        }
        if Some(zone) == stock && landed.last() == Some(&true) {
            if let Some(StockDisplay::Blocked(label)) = stock_display {
                if let Some(&rect) = rects.last() {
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
        let frames = [
            (paint.selected, true),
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
}
