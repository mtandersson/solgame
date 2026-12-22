//! Clock's ring (#802): twelve piles at the hour positions, each turned to
//! point at the kings in the middle and fanned outwards, so the outer edge of
//! every covered card shows. The ring is as round as the window allows and
//! widens to an ellipse on a low table.
use macroquad::prelude::{vec2, Rect, Vec2};
use std::f32::consts::{PI, TAU};

const HOURS: usize = 12;
/// Height of a card relative to its width; the other tables use the same shape.
const ASPECT: f32 = 108. / 86.;
/// Largest card, in board units; spare room beyond it becomes a wider ring.
const MAX_WIDTH: f32 = 100.;
/// How much of a covered card shows, relative to its height, at Standard
/// spacing: the rank and most of the suit of a face, and an edge of a back.
const FACE_STEP: f32 = 0.22;
const BACK_STEP: f32 = 0.09;
/// A pile that has just received a card has this many covered cards.
const COVERED: usize = 4;
const GAP: f32 = 6.;
const MARGIN: f32 = 12.;
/// The ring never gets wider than this multiple of its height.
const MAX_STRETCH: f32 = 1.7;
/// Nor taller than this multiple of its width, on a portrait table.
const MAX_TALL: f32 = 1.25;

/// Turn `point` by `angle` radians (clockwise on screen) around `pivot`.
pub fn turn(point: Vec2, pivot: Vec2, angle: f32) -> Vec2 {
    if angle == 0. {
        return point;
    }
    pivot + Vec2::from_angle(angle).rotate(point - pivot)
}

/// The corners of `rect` once it is turned around its own centre.
pub fn corners(rect: Rect, angle: f32) -> [Vec2; 4] {
    [
        rect.point(),
        vec2(rect.right(), rect.y),
        vec2(rect.right(), rect.bottom()),
        vec2(rect.x, rect.bottom()),
    ]
    .map(|corner| turn(corner, rect.center(), angle))
}

/// The upright box around a turned card.
pub fn bounds(rect: Rect, angle: f32) -> Rect {
    if angle == 0. {
        return rect;
    }
    let corners = corners(rect, angle);
    let low = corners.into_iter().reduce(Vec2::min).unwrap();
    let high = corners.into_iter().reduce(Vec2::max).unwrap();
    Rect::new(low.x, low.y, high.x - low.x, high.y - low.y)
}

/// The part of a card on a turned pile that sticks out from under `next`,
/// turned around its own centre by the same angle as the card.
pub fn exposed(card: Rect, next: Rect) -> Rect {
    let step = card.center() - next.center();
    let height = step.length().min(card.h);
    let center = card.center() + step.normalize_or_zero() * (card.h - height) / 2.;
    Rect::new(card.x, center.y - height / 2., card.w, height)
        .offset(vec2(center.x - card.center().x, 0.))
}

/// Whether two turned rectangles share any area (separating axes).
fn overlap(a: [Vec2; 4], b: [Vec2; 4]) -> bool {
    let apart = |p: &[Vec2; 4], q: &[Vec2; 4]| {
        (0..2).any(|i| {
            let axis = (p[i + 1] - p[i]).perp();
            let span = |r: &[Vec2; 4]| {
                r.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| {
                    let d = v.dot(axis);
                    (lo.min(d), hi.max(d))
                })
            };
            let ((a0, a1), (b0, b1)) = (span(p), span(q));
            a1 <= b0 || b1 <= a0
        })
    };
    !apart(&a, &b) && !apart(&b, &a)
}

/// One pile of the ring. Card rectangles are upright and centred where the
/// card really is; `angle` turns each of them around its own centre.
#[derive(Clone, Copy, Debug)]
pub struct Spoke {
    /// The top card, nearest the middle.
    pub top: Rect,
    /// The direction in which covered cards stick out.
    out: Vec2,
    pub angle: f32,
}

#[derive(Clone, Debug)]
pub struct Dial {
    pub spokes: Vec<Spoke>,
    face_step: f32,
    back_step: f32,
}

/// The ring for one card width: outer ends on an ellipse with these half axes.
fn dial(table: Rect, width: f32, half: Vec2, spacing: f32) -> Dial {
    let size = vec2(width, width * ASPECT);
    let face_step = size.y * FACE_STEP * spacing;
    let fan = face_step * COVERED as f32;
    let middle = table.center();
    let card = |center: Vec2| {
        let corner = center - size / 2.;
        Rect::new(corner.x, corner.y, size.x, size.y)
    };
    let mut spokes: Vec<Spoke> = (1..=HOURS)
        .map(|hour| {
            let hour_angle = TAU * hour as f32 / HOURS as f32;
            let out = vec2(hour_angle.sin(), -hour_angle.cos());
            let reach = 1. / (out / half).length();
            // A card looks the same after half a turn, so never turn it further
            // than a quarter: a card gliding between two piles spins less.
            let angle = hour_angle - (hour_angle / PI).round() * PI;
            Spoke {
                top: card(middle + out * (reach - fan - size.y / 2.)),
                out,
                angle,
            }
        })
        .collect();
    // The kings fan upwards, centred on the middle with all four in place.
    let kings = vec2(0., face_step * (COVERED - 1) as f32 / 2.);
    spokes.push(Spoke {
        top: card(middle + kings),
        out: vec2(0., -1.),
        angle: 0.,
    });
    Dial {
        spokes,
        face_step,
        back_step: size.y * BACK_STEP * spacing,
    }
}

impl Dial {
    /// The largest ring with full piles that fits `table` without overlaps.
    pub fn fit(table: Rect, spacing: f32) -> Self {
        let room = table.size() / 2. - Vec2::splat(MARGIN);
        let mut best: Option<(f32, Vec2)> = None;
        // Prefer the roundest ring among those that allow the same card size.
        for step in 0..=14 {
            let stretch = 1. + (MAX_STRETCH - 1.) * step as f32 / 14.;
            let half = vec2(room.x.min(room.y * stretch), room.y.min(room.x * MAX_TALL));
            let fits = |width: f32| dial(table, width, half, spacing).fits(table);
            let (mut low, mut high) = (best.map_or(20., |(width, _)| width + 0.5), MAX_WIDTH);
            if !fits(low) {
                continue;
            }
            if fits(high) {
                low = high;
            }
            while high - low > 0.25 {
                let middle = (low + high) / 2.;
                if fits(middle) {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            best = Some((low, half));
            if low >= MAX_WIDTH - 0.5 {
                break;
            }
        }
        let (width, half) = best.unwrap_or((20., room));
        dial(table, width, half, spacing)
    }

    /// The area of a pile with every covered card showing its full step.
    fn full(&self, spoke: &Spoke, covered: usize) -> [Vec2; 4] {
        let fan = self.face_step * covered as f32;
        let mut area = spoke.top;
        area.w += GAP;
        area.h += fan + GAP;
        let center = spoke.top.center() + spoke.out * fan / 2.;
        area.x = center.x - area.w / 2.;
        area.y = center.y - area.h / 2.;
        corners(area, spoke.angle)
    }

    fn fits(&self, table: Rect) -> bool {
        // The ring is symmetric, so one quarter and the kings decide.
        let kings = self.full(&self.spokes[HOURS], COVERED - 1);
        let quarter = [11, 0, 1, 2].map(|i| self.full(&self.spokes[i], COVERED));
        quarter.windows(2).all(|pair| !overlap(pair[0], pair[1]))
            && quarter.iter().all(|&pile| {
                !overlap(pile, kings)
                    && pile.iter().all(|p| {
                        p.x >= table.x
                            && p.x <= table.right()
                            && p.y >= table.y
                            && p.y <= table.bottom()
                    })
            })
    }

    /// One rectangle per card, bottom to top. The top card keeps its place, so
    /// a card slipped under the pile only adds an edge on the outside.
    pub fn cards(&self, pile: usize, face_up: impl DoubleEndedIterator<Item = bool>) -> Vec<Rect> {
        let spoke = &self.spokes[pile];
        let mut out = 0.;
        let mut rects: Vec<Rect> = face_up
            .rev()
            .enumerate()
            .map(|(depth, up)| {
                if depth > 0 {
                    out += if up { self.face_step } else { self.back_step };
                }
                spoke.top.offset(spoke.out * out)
            })
            .collect();
        rects.reverse();
        rects
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Table areas of a nominal, a near-square, a portrait and an ultrawide window.
    const TABLES: [Rect; 4] = [
        Rect::new(0., 76., 1000., 555.),
        Rect::new(0., 76., 1000., 711.),
        Rect::new(0., 76., 1000., 1451.),
        Rect::new(-312., 76., 1624., 555.),
    ];

    #[test]
    fn full_piles_never_overlap_or_leave_the_table() {
        for table in TABLES {
            for spacing in [0.8, 1., 1.3] {
                let dial = Dial::fit(table, spacing);
                assert_eq!(dial.spokes.len(), 13);
                let piles: Vec<Vec<_>> = (0..13)
                    .map(|pile| {
                        let count = if pile == 12 { 4 } else { 5 };
                        dial.cards(pile, std::iter::repeat_n(true, count))
                            .into_iter()
                            .map(|card| corners(card, dial.spokes[pile].angle))
                            .collect()
                    })
                    .collect();
                for (i, pile) in piles.iter().enumerate() {
                    for point in pile.iter().flatten() {
                        assert!(point.x >= table.x && point.x <= table.right());
                        assert!(point.y >= table.y && point.y <= table.bottom());
                    }
                    for other in &piles[..i] {
                        assert!(!pile.iter().any(|a| other.iter().any(|&b| overlap(*a, b))));
                    }
                }
            }
        }
    }

    #[test]
    fn cards_are_capped_undistorted_and_readable_in_every_window() {
        for table in TABLES {
            let top = Dial::fit(table, 1.).spokes[0].top;
            assert!(top.w <= MAX_WIDTH + 0.01 && top.w >= 62., "{}", top.w);
            assert!((top.h / top.w - ASPECT).abs() < 0.001);
        }
        // The reported near-square window keeps cards close to the former 86.
        assert!(Dial::fit(TABLES[1], 1.).spokes[0].top.w >= 82.);
    }

    #[test]
    fn hours_stand_where_a_clock_has_them_and_a_card_below_adds_an_outer_edge() {
        let table = TABLES[2];
        let dial = Dial::fit(table, 1.);
        let middle = table.center();
        let at = |hour: usize| dial.spokes[hour - 1].top.center() - middle;
        assert!(at(12).y < 0. && at(12).x.abs() < 0.01);
        assert!(at(3).x > 0. && at(3).y.abs() < 0.01);
        assert!(at(6).y > 0. && at(6).x.abs() < 0.01);
        assert!(at(9).x < 0. && at(9).y.abs() < 0.01);
        for hour in 1..=12 {
            let four = dial.cards(hour - 1, [false; 4].into_iter());
            let five = dial.cards(hour - 1, [true, false, false, false, false].into_iter());
            assert_eq!(five[1..], four[..], "the pile stays put");
            let reach = |card: Rect| card.center().distance(middle);
            assert!(reach(five[0]) > reach(four[0]));
            assert!(dial.spokes[hour - 1].angle.abs() <= PI / 2. + 0.001);
        }
    }

    #[test]
    fn the_exposed_edge_of_a_covered_card_stays_clear_of_the_cards_above_it() {
        let dial = Dial::fit(TABLES[0], 1.);
        for (pile, spoke) in dial.spokes.iter().enumerate() {
            let cards = dial.cards(pile, [true, true, false].into_iter());
            for pair in cards.windows(2) {
                let edge = exposed(pair[0], pair[1]);
                assert!((edge.h - pair[0].center().distance(pair[1].center())).abs() < 0.01);
                let inset = Rect::new(edge.x, edge.y + 0.1, edge.w, edge.h - 0.2);
                assert!(!overlap(
                    corners(inset, spoke.angle),
                    corners(pair[1], spoke.angle)
                ));
            }
        }
    }

    #[test]
    fn turning_back_undoes_a_turn_and_the_bounds_hold_every_corner() {
        let card = Rect::new(100., 50., 80., 100.);
        let point = vec2(110., 60.);
        let there = turn(point, card.center(), 0.7);
        assert!(turn(there, card.center(), -0.7).distance(point) < 0.001);
        let sideways = bounds(card, PI / 2.);
        assert!((sideways.w - 100.).abs() < 0.001 && (sideways.h - 80.).abs() < 0.001);
        assert_eq!(bounds(card, 0.), card);
    }
}
