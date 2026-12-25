//! Draws the cards of any shared-engine table from its zones alone: every
//! pile in the board's drawing order, fanned bands, face-down backs, empty
//! outlines, the deal animation, and the selection and keyboard focus frames.
//! Chrome and labels outside the piles stay with the caller.

use crate::card_flight::{Flights, Place, Show};
use crate::empty_pile;
use crate::held;
use crate::screen_reader::scene;
use crate::ui::table::board::{draw_dealing, empty};
use crate::{
    art, card_back_themed, card_flight, card_turning, covered_face, deal_motion::Dealt,
    face_themed, focus_frame, paint_dealt, rgb, Appearance, DealMotion,
};
use macroquad::prelude::{draw_line, draw_rectangle, Color, Rect, WHITE};
use solgame_app::dial;
use solgame_app::generic_board::GenericBoard;
use solgame_app::host::{BoardView, Pile};
use solgame_app::stock_display::{StockAmounts, StockDisplay};
use solgame_core::engine::{RuleGame, ZoneId, ZoneRole};

/// A pile with no card on it, as seen: its card may still be on its way, or
/// dragged or flying off. Pictures what it takes, or else shows `label`.
fn vacant(game: &RuleGame, zone: ZoneId, slot: Rect, label: Option<&str>) {
    match game
        .awaited(zone)
        .filter(|&takes| empty_pile::is_specific(takes))
    {
        Some(takes) => {
            empty(slot, None);
            empty_pile::draw(slot, takes);
        }
        None => empty(slot, label),
    }
}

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
    /// How many of a zone's cards (it holds the second argument) stay on the
    /// board; the rest are dragged or flying off. Usually `held::zone_shown`.
    pub shown: &'a dyn Fn(ZoneId, usize) -> usize,
    /// Where a card of a stacked pile shows apart from the stack, as in a
    /// draw-three waste fan; `None` keeps it hidden under the top card.
    pub spread: &'a dyn Fn(ZoneId, usize) -> Option<Rect>,
    /// The outline of an empty pile: `None` draws nothing, `Some(label)` an outline.
    /// A pile that takes only certain cards shows them dimmed instead of the label.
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
        if let Some([(action_y, action_size), (number_y, number_size), (unit_y, unit_size)]) =
            compact_quantity_lines(slot)
        {
            let ink = if contrast || ready {
                WHITE
            } else {
                crate::table_theme::caption()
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
            crate::table_theme::caption()
        },
    );
    if let Some(quantity) = quantity {
        stock_caption(
            slot,
            &quantity,
            center.y + 13.,
            15.,
            if contrast {
                WHITE
            } else {
                crate::table_theme::caption()
            },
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
    let size = art::fitted(label, nominal, room).floor();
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
    let size = art::fitted(label, 15., band.w - 6.);
    crate::centered(label, band.center().x, band.center().y + 4., size, WHITE);
}

/// One pile as it is drawn this frame.
struct Laid {
    pile: Pile,
    /// How many of its cards are on the board; the rest are held or gone.
    count: usize,
    /// The lowest card of a stacked pile that shows apart from the stack.
    spread: Option<usize>,
    /// How each card is drawn while it may be moving.
    shows: Vec<Show>,
}

/// Lay out every pile and report each physical card of it to the glide queue.
fn lay_out(
    game: &RuleGame,
    board: &GenericBoard,
    shown: &dyn Fn(ZoneId, usize) -> usize,
    spread: &dyn Fn(ZoneId, usize) -> Option<Rect>,
    mut flights: Option<&mut Flights>,
) -> Vec<Laid> {
    let lifted = held::current();
    let held = lifted.as_ref().map_or_else(Vec::new, |held| held.rects());
    let view = BoardView { game, board };
    view.piles()
        .map(|mut pile| {
            let cards = game.zone(pile.zone);
            let count = shown(pile.zone, cards.len()).min(cards.len());
            let mut lowest = None;
            let mut apart = vec![false; cards.len()];
            if !pile.fanned {
                for (index, rect) in pile.rects.iter_mut().enumerate().take(count) {
                    if let Some(at) = spread(pile.zone, index) {
                        *rect = at;
                        apart[index] = true;
                        lowest = lowest.or(Some(index));
                    }
                }
            }
            // The cards missing from the pile are the ones under the pointer,
            // unless they left it for good (a victory, Pyramid's removed pile).
            let missing = &cards[count..];
            let dragged = !missing.is_empty()
                && missing.len() == held.len()
                && missing
                    .iter()
                    .zip(&held)
                    .all(|(c, (card, _))| c.card == *card);
            let from_under = lifted
                .as_ref()
                .and_then(|held| held.taken_from_under(pile.zone, cards.len()));
            let shows = cards
                .iter()
                .zip(&pile.rects)
                .enumerate()
                .map(|(index, (state, &rect))| {
                    let Some(flights) = flights.as_deref_mut() else {
                        return Show::Rest;
                    };
                    let place = Place {
                        zone: pile.zone,
                        slot: pile.slot,
                        rect,
                        angle: pile.angle,
                        face_up: state.face_up,
                        visible: index < count
                            && (pile.fanned || index + 1 == count || apart[index]),
                    };
                    let under_pointer = if from_under == Some(index) {
                        Some(0)
                    } else {
                        index.checked_sub(count).filter(|_| dragged)
                    };
                    if let Some(nth) = under_pointer {
                        let rect = held[nth].1;
                        let held = Place {
                            rect,
                            angle: 0.,
                            ..place
                        };
                        flights.hold(state.instance, held);
                        return Show::Away;
                    }
                    flights.place(state.instance, state.card, place)
                })
                .collect();
            Laid {
                pile,
                count,
                spread: lowest,
                shows,
            }
        })
        .collect()
}

/// Every pile of the table. Stacked piles show their top card only.
pub fn draw_cards(game: &RuleGame, board: &GenericBoard, paint: &Paint) {
    solgame_app::board::set_cards_fill_table(board.cards_fill_table());
    solgame_app::board::set_narrow_cards(
        board
            .is_large()
            .then(|| macroquad::window::screen_width() / crate::viewport::projected().w),
    );
    let total = paint.deal_total;
    let stock = game.spec().first_of(ZoneRole::Stock);
    let stock_display = StockDisplay::for_game(game);
    let piles = if paint.track {
        card_flight::with(|f| lay_out(game, board, paint.shown, paint.spread, Some(f)))
    } else {
        lay_out(game, board, paint.shown, paint.spread, None)
    };
    let deal = if paint.motion.active() && total > 0 {
        // Keep an ordinal even for a card without a place, so that later cards
        // keep their stagger. A card without a place is never drawn.
        let mut targets = vec![paint.deal_from; total];
        for Pile { zone, rects, .. } in piles.iter().map(|laid| &laid.pile) {
            for (index, &rect) in rects.iter().enumerate() {
                let ordinal = (paint.deal_order)(*zone, index);
                if let Some(target) = ordinal.and_then(|ordinal| targets.get_mut(ordinal)) {
                    *target = rect;
                }
            }
        }
        paint.motion.sample(paint.deal_from, &targets)
    } else {
        Vec::new()
    };
    let dealt = |ordinal: usize| deal.get(ordinal).copied().unwrap_or(Dealt::Landed);
    for Laid {
        pile:
            Pile {
                zone,
                slot,
                mut rects,
                fanned,
                angle,
            },
        count,
        spread,
        shows,
    } in piles
    {
        // Cards being dragged are drawn under the pointer, not on their pile.
        let cards = &game.zone(zone)[..count];
        rects.truncate(count);
        let mut start = count.saturating_sub(1);
        if let Some(lowest) = spread {
            start = start.min(lowest);
        }
        // Until its new top lands, a stacked pile shows the card beneath.
        if let Some(rest) = shows[..count].iter().rposition(|s| *s != Show::Away) {
            start = start.min(rest);
        }
        if cards.is_empty() {
            if let Some(label) = (paint.empty)(zone) {
                if Some(zone) == stock {
                    if let Some(display) = stock_display {
                        empty_stock(slot, display, paint.stock_amounts);
                    }
                } else {
                    art::turned(slot, angle, || vacant(game, zone, slot, label));
                }
            }
        }
        if fanned {
            start = 0;
        }
        // Only the cards that are turned up. The stock is told of by its count.
        let seen = rects.iter().zip(cards).skip(start).filter(|(_, card)| {
            card.face_up && game.spec().zones[zone.index()].role != ZoneRole::Stock
        });
        scene::pile(
            slot,
            || solgame_app::announcer::pile_phrase(game, zone),
            seen.map(|(&rect, card)| (card.card, rect)),
        );
        // During an opening, even cards that will be covered on a
        // stacked destination need a flight of their own.
        if paint.motion.active() && !fanned {
            if let Some(top_landed) = (0..cards.len()).rfind(|&index| {
                (paint.deal_order)(zone, index).is_none_or(|o| dealt(o) == Dealt::Landed)
            }) {
                start = start.min(top_landed);
            }
        }
        let mut landed = vec![true; cards.len()];
        let first = if paint.motion.active() { 0 } else { start };
        for (index, (state, &rect)) in cards.iter().zip(&rects).enumerate().skip(first) {
            let ordinal = (paint.deal_order)(zone, index);
            if let Some(ordinal) = ordinal {
                if !paint_dealt(
                    paint.motion,
                    dealt(ordinal),
                    angle,
                    state.card,
                    state.face_up,
                ) {
                    landed[index] = false;
                    continue;
                }
            }
            if index < start || shows[index] == Show::Away {
                continue;
            }
            let next_landed = shows.get(index + 1) != Some(&Show::Away)
                && (paint.deal_order)(zone, index + 1).is_none_or(|o| dealt(o) == Dealt::Landed);
            let band = rects
                .get(index + 1)
                .filter(|_| fanned && next_landed && !board.whole_faces())
                .map(|next| Rect::new(rect.x, rect.y, rect.w, next.y - rect.y));
            crate::card_peek::painted(
                (rect, angle),
                (state.face_up && game.spec().zones[zone.index()].role != ZoneRole::Stock)
                    .then_some(state.card),
            );
            art::turned(rect, angle, || match (shows[index], state.face_up, band) {
                (Show::Turning(phase), face_up, _) => card_turning(
                    rect,
                    phase,
                    state.card,
                    face_up,
                    paint.look.face,
                    paint.look.back,
                ),
                (_, false, _) => card_back_themed(rect, paint.look.back),
                (_, true, Some(band)) => covered_face(rect, band.h, state.card, paint.look.face),
                (_, true, None) => face_themed(rect, state.card, paint.look.face),
            });
            if state.face_up && (paint.dimmed)(zone, index) {
                art::turned(rect, angle, || {
                    draw_rectangle(rect.x, rect.y, rect.w, rect.h, DIM)
                });
            }
        }
        // A stacked pile whose card is still on its way shows its outline.
        let settled = |index: usize| landed[index] && shows[index] != Show::Away;
        if !fanned && !cards.is_empty() && !(0..count).any(settled) {
            if let Some(label) = (paint.empty)(zone) {
                vacant(game, zone, slot, label);
            }
        }
        if Some(zone) == stock && count > 0 && settled(count - 1) {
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
                if drawn && state.face_up && state.card == wanted && settled(index) {
                    // On a fanned pile only the part not covered by the next card shows.
                    let shown = rects
                        .get(index + 1)
                        .filter(|_| fanned)
                        .map_or(rect, |next| {
                            if board.whole_faces() {
                                dial::exposed(rect, *next)
                            } else if next.y - rect.y > 1. {
                                Rect::new(rect.x, rect.y, rect.w, next.y - rect.y)
                            } else if next.x - rect.x > 1. {
                                Rect::new(rect.x, rect.y, next.x - rect.x, rect.h)
                            } else {
                                rect
                            }
                        });
                    art::turned(shown, angle, || focus_frame(shown, rgb(LOCATE)));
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
            // On a turned pile a frame never runs across the cards above.
            let rect = rects
                .get(index + 1)
                .filter(|_| fanned && board.whole_faces())
                .map_or(rect, |&next| dial::exposed(rect, next));
            art::turned(rect, angle, || {
                if selected {
                    art::selection_frame(rect);
                } else {
                    focus_frame(rect, rgb(FOCUS));
                }
            });
        }
    }

    // The logical stock still holds its own settled cards. These offset
    // backs represent only the part of the opening deal yet to depart.
    let origin = paint.deal_from;
    let layer_step = (origin.w * 0.02).min(2.5);
    let layers = paint.motion.source_depth(&deal);
    let offset = layers.saturating_sub(1) as f32 * layer_step;
    let bottom = card_table::Rect::new(origin.x + offset, origin.y + offset, origin.w, origin.h);
    let source = card_table::Pile::fan(bottom, (-layer_step, -layer_step), layers);
    for slot in source.iter().flat_map(|source| source.slots(None)) {
        let r = slot.rect;
        card_back_themed(Rect::new(r.x, r.y, r.w, r.h), paint.look.back);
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
        let vegas = solgame_core::engine::RuleGame::new(
            solgame_core::engine::klondike::vegas(solgame_core::DrawProfile::Three),
            5,
        )
        .unwrap();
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
                (&vegas, 2, solgame_app::board::BoardLayout::KLONDIKE),
            ] {
                let board = GenericBoard::new(game, layout);
                let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
                let slot = board.slot(stock).unwrap();
                let area = stock_count_area(game, &board, stock, slot, play, lines).unwrap();
                assert!(area.y > slot.bottom(), "{size:?} {slot:?} {area:?}");
                assert!(area.bottom() < play.bottom());
                assert!(board
                    .hit(game, slot.center())
                    .is_some_and(|hit| hit.zone == stock));
                assert!(board.hit(game, area.center()).is_none());
            }
        }
        let _viewport = crate::Viewport::new(vec2(crate::W, crate::H), vec2(crate::W, crate::H));
    }

    #[test]
    fn gaps_stock_reserves_a_large_digit_between_separate_action_and_unit_lines() {
        let slot = Rect::new(33., 515., 66., 84.);
        let [(action, action_size), (number, number_size), (unit, unit_size)] =
            compact_quantity_lines(slot).unwrap();
        assert!(action - action_size > slot.y);
        assert!(action < number && number < unit && unit < slot.bottom());
        assert!(number_size > action_size && number_size > unit_size);
        assert!(compact_quantity_lines(Rect::new(0., 0., 66., 55.)).is_none());
        assert!(compact_quantity_lines(Rect::new(0., 0., 117., 145.)).is_none());
    }

    /// Every registered game: a card that can be seen before or after a move
    /// and changes piles travels there, turning if its side changed, and undo
    /// takes it back the same way.
    #[test]
    fn every_card_that_changes_piles_glides_in_every_game() {
        use crate::card_flight::{Flights, Show};
        use solgame_core::engine::demo::Search;
        use solgame_core::engine::{registry, CardInstanceId, Game as _, RuleGame, ZoneId};
        use std::collections::HashMap;

        type Seen = HashMap<CardInstanceId, (ZoneId, Rect, bool, bool, Show)>;
        fn frame(game: &RuleGame, flights: &mut Flights, now: f64) -> (Seen, usize) {
            let board = GenericBoard::for_game(game);
            flights.begin(now, true);
            let piles = super::lay_out(game, &board, &|_, len| len, &|_, _| None, Some(flights));
            let mut seen = Seen::new();
            for laid in piles {
                let cards = game.zone(laid.pile.zone);
                for (i, card) in cards.iter().enumerate() {
                    let visible = laid.pile.fanned || i + 1 == cards.len();
                    let rect = laid.pile.rects[i];
                    let show = laid.shows[i];
                    seen.insert(
                        card.instance,
                        (laid.pile.zone, rect, card.face_up, visible, show),
                    );
                }
            }
            (seen, flights.finish().len())
        }
        fn check(id: &str, before: &Seen, after: &Seen, flown: usize) -> usize {
            let mut moved = 0;
            for (card, new) in after {
                let Some(old) = before.get(card) else {
                    continue;
                };
                if old.0 != new.0 && old.1.point().distance(new.1.point()) > 2. {
                    assert_eq!(new.4, Show::Away, "{id}: {card:?} did not travel");
                    moved += usize::from(old.3 || new.3);
                }
            }
            assert!(flown >= moved, "{id}: {flown} of {moved} cards fly");
            moved
        }

        for entry in registry::entries() {
            let id = entry.id().as_str();
            // Now and then a deal has no move at all.
            let mut deals = (7..).map(|seed| entry.start(seed).unwrap());
            let mut game = deals.find(|game| !game.legal_actions().is_empty()).unwrap();
            let mut flights = Flights::default();
            let (mut now, mut moves, mut pick) = (0., 0, 11_usize);
            // Chance rarely turns up a pair among so many hidden cards.
            let known = game.spec().is_memory().then(|| Search::new(&game).moves());
            for turn in 0..known.as_ref().map_or(12, Vec::len) {
                let actions = match &known {
                    Some(moves) => vec![moves[turn]],
                    None => game.legal_actions(),
                };
                if actions.is_empty() {
                    break;
                }
                pick = pick.wrapping_mul(31).wrapping_add(7);
                now += 10.;
                let (before, _) = frame(&game, &mut flights, now);
                assert!(before.values().all(|card| card.4 == Show::Rest), "{id}");
                game.apply(actions[pick % actions.len()]).unwrap();
                now += 0.01;
                let (after, flown) = frame(&game, &mut flights, now);
                moves += check(id, &before, &after, flown);
                now += 10.;
                frame(&game, &mut flights, now);
                if game.spec().is_memory() {
                    continue;
                }
                assert!(game.undo());
                now += 0.01;
                let (back, flown) = frame(&game, &mut flights, now);
                check(id, &after, &back, flown);
                game.apply(actions[pick % actions.len()]).unwrap();
                frame(&game, &mut flights, now);
            }
            assert!(moves > 0, "{id}: no card ever travelled");
        }
    }
}
