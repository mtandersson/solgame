//! Static, paint-only directional cues for the ranked hint overlay.
use crate::hint_paint;
use macroquad::prelude::*;

#[derive(Clone, Debug, PartialEq)]
enum Cue {
    /// A short arrow at a card to press.
    Pointer(Vec2, Vec2),
    /// The way from one card to another.
    Transfer(Vec<Vec2>),
    Pair(Vec2, Vec2),
}

fn center(r: Rect) -> Vec2 {
    vec2(r.x + r.w * 0.5, r.y + r.h * 0.5)
}

fn pointer(rect: Rect) -> Cue {
    // Point at the middle of the right edge, clear of the card's indexed corners.
    let tip = vec2(rect.x + rect.w + 1.0, center(rect).y);
    Cue::Pointer(tip + vec2(40.0, 0.0), tip)
}

/// Points along a bow from `tail` to `tip` that is `bend` high in the middle, to
/// the left of the way there.
fn bow(tail: Vec2, tip: Vec2, bend: f32) -> Vec<Vec2> {
    let line = tip - tail;
    // Closer together than an index is wide.
    let parts = (line.length() / 8.).clamp(32., 400.) as u16;
    let control = (tail + tip) / 2. + vec2(line.y, -line.x).normalize_or_zero() * bend * 2.;
    (0..=parts)
        .map(|i| {
            let t = f32::from(i) / f32::from(parts);
            tail.lerp(control, t).lerp(control.lerp(tip, t), t)
        })
        .collect()
}

pub(crate) fn visible_indices(
    game: &solgame_core::engine::RuleGame,
    layout: solgame_app::board::BoardLayout,
    waste: Option<Rect>,
) -> Vec<Rect> {
    use solgame_app::generic_board::GenericBoard;
    let mut indices = Vec::new();
    let board = GenericBoard::new(game, layout);
    let first_waste = game.spec().first_of(solgame_core::engine::ZoneRole::Waste);
    for zone in board.draw_order(game) {
        let cards = game.zone(zone);
        if cards.is_empty() {
            continue;
        }
        let rects = board.card_rects(game, zone);
        let angle = board.angle(zone);
        for (i, (&r, card)) in rects.iter().zip(cards).enumerate() {
            if !card.face_up {
                continue;
            }
            let r = if Some(zone) == first_waste {
                waste.unwrap_or(r)
            } else {
                r
            };
            // A covered card on a turned pile shows either end, so both count.
            let turned = |index: Rect| {
                let center = solgame_app::dial::turn(index.center(), r.center(), angle);
                index.offset(center - index.center())
            };
            let height = rects.get(i + 1).map_or(r.h, |next| {
                if board.whole_faces() {
                    next.center().distance(r.center())
                } else if next.x > r.x {
                    // A waste fan that runs across shows each card's left edge.
                    r.h
                } else {
                    next.y - r.y
                }
            });
            if height <= 0. {
                continue;
            }
            let w = r.w * 0.22 + 7.;
            let corner = solgame_app::board::index_strip(r.size()).unwrap_or(0.);
            let h = corner.max(r.h * 0.25).min(height) + 7.;
            indices.push(turned(Rect::new(r.x - 7., r.y - 7., w + 7., h + 7.)));
            if i + 1 == cards.len() || board.whole_faces() {
                indices.push(turned(Rect::new(
                    r.right() - w,
                    r.bottom() - h,
                    w + 7.,
                    h + 7.,
                )));
            }
        }
    }
    indices
}

fn transfer(spots: &[Rect], indices: &[Rect]) -> Cue {
    let source = spots[0];
    let target = spots[spots.len() - 1];
    let mut tail = center(source);
    // The following card covers the lower part of a run's first card.
    // Keep the marker in the visible band, away from the rank at the left.
    if spots.len() > 2 || target.x == source.x {
        let exposed = spots[1].y - source.y;
        if exposed > 0. && exposed < source.h {
            tail.y = source.y + exposed * 0.5;
        }
    }
    let middle = center(target);
    if tail == middle {
        return pointer(target);
    }
    // Stop short of the middle, so that the face stays readable.
    let way = tail - middle;
    let tip = middle + way.normalize() * (target.w * 0.22).min(way.length() * 0.25);
    // Bows that open downwards look natural; the others are for avoiding what
    // is printed on the cards between, and the toolbar.
    let up = if tip.x < tail.x { -1. } else { 1. };
    let floor = solgame_app::board::TABLEAU_BOTTOM + solgame_app::board::extra_height();
    let (left, span) = solgame_app::board::visible_span();
    let table = |p: &&Vec2| {
        (crate::chrome::HEADER + 6.0..=floor).contains(&p.y)
            && (left + 4.0..=left + span - 4.0).contains(&p.x)
    };
    let length = tail.distance(tip);
    let mut best = (usize::MAX, Vec::new());
    // The last ones reach round a tall stack.
    for (share, highest) in [
        (0.13_f32, 70.),
        (-0.13, 70.),
        (0.22, 70.),
        (-0.22, 70.),
        (0.06, 70.),
        (-0.06, 70.),
        (0.4, 140.),
        (-0.4, 140.),
    ] {
        let bend = (share * length).clamp(-highest, highest);
        let points = bow(tail, tip, bend * up);
        let covered = points
            .iter()
            .filter(|&&p| indices.iter().any(|index| index.contains(p)))
            .count();
        let outside = points.len() - points.iter().filter(table).count();
        let cost = covered + 5 * outside;
        if cost < best.0 {
            best = (cost, points);
        }
        if cost == 0 {
            break;
        }
    }
    Cue::Transfer(best.1)
}

/// The curve from the first of `spots` to the last.
pub(crate) fn way(spots: &[Rect], indices: &[Rect]) -> Vec<Vec2> {
    match transfer(spots, indices) {
        Cue::Transfer(points) => points,
        Cue::Pointer(tail, tip) => vec![tail, tip],
        Cue::Pair(..) => unreachable!("a transfer is no pair"),
    }
}

/// Where the number of an arrow goes: behind its head, by turns nearer and farther
/// so that neighbours stay apart. A short arrow has its number at the start alone.
pub(crate) fn before_tip(points: &[Vec2], place: usize) -> Option<Vec2> {
    let tip = *points.last()?;
    let back = if place.is_multiple_of(2) { 30. } else { 52. };
    if points[0].distance(tip) < back + 2. * hint_paint::BADGE {
        return Some(points[0]);
    }
    let before = |p: &&Vec2| p.distance(tip) >= back;
    points.iter().rev().find(before).copied()
}

/// A free place for a number down the right edge of `card`, that no other badge
/// covers. The rest of the face stays readable.
pub(crate) fn badge_on(card: Rect, taken: &[(Vec2, usize)]) -> Option<Vec2> {
    let step = 2. * hint_paint::BADGE + 3.;
    let rows = (card.h / step).max(1.) as usize;
    let half = hint_paint::BADGE + 1.;
    (0..rows)
        .map(|row| vec2(card.right() - half, card.y + half + row as f32 * step))
        .find(|at| {
            taken
                .iter()
                .all(|(other, _)| other.distance(*at) >= step - 2.)
        })
}

fn pair(a: Rect, b: Rect) -> Cue {
    // Matching diamonds show two peers, not an ordered transfer.
    let marker = |r: Rect| vec2(r.x + r.w - 8.0, r.y + 8.0);
    Cue::Pair(marker(a), marker(b))
}

pub(crate) fn draw(move_to: bool, is_pair: bool, spots: &[Rect], indices: &[Rect]) {
    let Some(&first) = spots.first() else {
        return;
    };
    let last = *spots.last().expect("non-empty");
    draw_cue(if move_to && spots.len() >= 2 {
        transfer(spots, indices)
    } else if is_pair && spots.len() == 2 {
        pair(first, last)
    } else {
        pointer(first)
    });
}

fn draw_cue(cue: Cue) {
    match cue {
        Cue::Pointer(tail, tip) => hint_paint::arrow(&[tail, tip]),
        Cue::Transfer(points) => hint_paint::arrow(&points),
        Cue::Pair(a, b) => {
            hint_paint::peer(a);
            hint_paint::peer(b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bow_runs_from_one_card_to_the_other_in_every_direction() {
        let a = Rect::new(400., 250., 80., 110.);
        for (x, y) in [
            (700., 250.),
            (100., 250.),
            (400., 420.),
            (400., 90.),
            (482., 250.),
            (430., 280.),
            (120., 450.),
        ] {
            let b = Rect::new(x, y, 80., 110.);
            let points = way(&[a, b], &[]);
            assert_eq!(points[0], center(a));
            assert!(b.contains(points[points.len() - 1]), "{b:?}");
            let middle = (points[0] + points[points.len() - 1]) / 2.;
            let bend = points[points.len() / 2] - middle;
            assert!(bend.length() > 0.5, "{b:?} is straight");
            assert!(x == 400. || bend.y < 0., "{b:?} bows downwards");
        }
        assert_eq!(transfer(&[a, a], &[]), pointer(a));
    }

    #[test]
    fn a_bow_takes_the_side_where_no_index_is_covered() {
        let a = Rect::new(100., 250., 80., 110.);
        let b = Rect::new(500., 250., 80., 110.);
        let above = Rect::new(250., 200., 150., 90.);
        assert!(way(&[a, b], &[]).iter().any(|&p| above.contains(p)));
        let points = way(&[a, b], &[above]);
        assert!(!points.iter().any(|&p| above.contains(p)));
    }

    #[test]
    fn a_bow_reaches_round_a_tall_stack() {
        let a = Rect::new(100., 150., 80., 110.);
        let b = Rect::new(400., 150., 80., 110.);
        let ranks: Vec<_> = (0..8)
            .map(|i| Rect::new(230., 140. + i as f32 * 18., 26., 24.))
            .collect();
        let points = way(&[a, b], &ranks);
        assert!(!points.iter().any(|&p| ranks.iter().any(|r| r.contains(p))));
    }

    #[test]
    fn a_bow_along_the_edge_of_the_table_stays_in_the_window() {
        for x in [6., 942.] {
            let a = Rect::new(x, 500., 52., 66.);
            let b = Rect::new(x, 90., 52., 66.);
            for spots in [[a, b], [b, a]] {
                let points = way(&spots, &[]);
                assert!(points.iter().all(|p| (0.0..=1000.).contains(&p.x)));
            }
        }
    }

    #[test]
    fn a_bow_between_the_top_piles_stays_below_the_toolbar() {
        let a = Rect::new(20., 84., 80., 110.);
        let b = Rect::new(900., 84., 80., 110.);
        let points = way(&[a, b], &[]);
        assert!(points.iter().all(|p| p.y > crate::chrome::HEADER));
    }

    #[test]
    fn overlapping_run_starts_on_its_first_exposed_band() {
        let card = |y| Rect::new(20., y, 80., 110.);
        let target = Rect::new(320., 200., 80., 110.);
        let points = way(&[card(60.), card(78.), card(96.), target], &[]);
        assert_eq!(points[0], vec2(60., 69.));
    }

    #[test]
    fn seeded_hint_hits_the_ace_and_its_empty_home_at_both_widths() {
        use solgame_app::{board::set_visible_span, generic_board::GenericBoard};
        use solgame_core::engine::{assist, registry, Action};
        let game = registry::lookup_str("klondike-draw1")
            .unwrap()
            .start(5)
            .unwrap();
        let hint = assist::hints(&game)[0];
        let Action::Move { from, to, .. } = hint else {
            panic!()
        };
        assert!(game.zone(to).is_empty());
        for width in [1000., 1400.] {
            set_visible_span((1000. - width) / 2., width);
            let spots = crate::ui::table::hint_rects(
                &game,
                solgame_app::board::BoardLayout::KLONDIKE,
                None,
                hint,
            );
            let indices = visible_indices(&game, solgame_app::board::BoardLayout::KLONDIKE, None);
            let points = way(&spots, &indices);
            let (tail, tip) = (points[0], points[points.len() - 1]);
            let board = GenericBoard::new(&game, solgame_app::board::BoardLayout::KLONDIKE);
            assert_eq!(board.hit(&game, tail).unwrap().zone, from);
            assert_eq!(board.hit(&game, tip).unwrap().zone, to);
        }
        set_visible_span(0., 1000.);
    }

    #[test]
    fn pairs_have_non_directional_markers_and_stock_gets_a_pointer() {
        let a = Rect::new(10., 10., 60., 80.);
        let b = Rect::new(130., 10., 60., 80.);
        assert_eq!(pair(a, b), Cue::Pair(vec2(62., 18.), vec2(182., 18.)));
        let Cue::Pointer(tail, tip) = pointer(a) else {
            panic!("expected pointer")
        };
        assert_eq!(tip.y, center(a).y);
        assert!(tail.x > tip.x && tip.x > a.x + a.w);
    }

    #[test]
    fn numbers_on_one_card_stay_apart_and_on_the_card() {
        let card = Rect::new(100., 100., 80., 110.);
        let mut taken = Vec::new();
        while let Some(at) = badge_on(card, &taken) {
            assert!(card.contains(at));
            taken.push((at, taken.len() + 1));
        }
        assert!(taken.len() >= 4);
    }

    #[test]
    fn a_short_arrow_has_its_number_at_the_start_only() {
        let short = [vec2(0., 0.), vec2(20., 0.)];
        assert_eq!(before_tip(&short, 0), Some(short[0]));
        let long: Vec<_> = (0..=40).map(|i| vec2(i as f32 * 5., 0.)).collect();
        assert_eq!(before_tip(&long, 0), Some(vec2(170., 0.)));
        assert!(before_tip(&long, 1).unwrap().x < 170.);
    }
}
