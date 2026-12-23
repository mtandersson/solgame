//! Static, paint-only directional cues for the ranked hint overlay.
use macroquad::prelude::*;

const GREEN: Color = Color::new(0.35, 1.0, 0.39, 1.0);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cue {
    Arrow {
        tail: Vec2,
        tip: Vec2,
    },
    Transfer {
        tail: Vec2,
        tip: Vec2,
    },
    Routed {
        tail: Vec2,
        tip: Vec2,
        via: [Vec2; 2],
    },
    Pair(Vec2, Vec2),
}

fn center(r: Rect) -> Vec2 {
    vec2(r.x + r.w * 0.5, r.y + r.h * 0.5)
}

fn pointer(rect: Rect) -> Cue {
    // Point at the middle of the right edge, clear of the card's indexed corners.
    let tip = vec2(rect.x + rect.w + 1.0, center(rect).y);
    Cue::Arrow {
        tail: tip + vec2(30.0, 0.0),
        tip,
    }
}

// Measure clearance against visible card indices on the actual resized board.
fn blocked(tail: Vec2, tip: Vec2, index: Rect) -> bool {
    let line = tip - tail;
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    for (start, delta, min, max) in [
        (tail.x, line.x, index.x, index.right()),
        (tail.y, line.y, index.y, index.bottom()),
    ] {
        if delta.abs() < f32::EPSILON {
            if !(min..=max).contains(&start) {
                return false;
            }
        } else {
            let a = (min - start) / delta;
            let b = (max - start) / delta;
            lo = lo.max(a.min(b));
            hi = hi.min(a.max(b));
        }
    }
    lo <= hi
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
    let tip = center(target);
    if tail == tip {
        return pointer(target);
    }
    // Try central anchors first. Only move within the exposed part of each card.
    let mut best = Cue::Transfer { tail, tip };
    let mut least = usize::MAX;
    let direction = tip - tail;
    for offset in [0., -0.2, 0.2, -0.32, 0.32] {
        let start = tail + vec2(0., offset * (tail.y - source.y) * 2.);
        let end = tip + vec2(0., offset * target.h);
        if (end - start).dot(direction) <= 0. {
            continue;
        }
        let hits = indices.iter().filter(|&&r| blocked(start, end, r)).count();
        if hits < least {
            best = Cue::Transfer {
                tail: start,
                tip: end,
            };
            least = hits;
            if hits == 0 {
                break;
            }
        }
    }
    if least > 0 && (tail.x - tip.x).abs() > 12. {
        // A tall stack can block every straight route. Join the centres
        // through the nearest clear horizontal lane between visible ranks.
        let mut lanes = indices
            .iter()
            .flat_map(|r| [r.y - 2., r.bottom() + 2.])
            .filter(|&y| {
                (80.0..=solgame_app::board::TABLEAU_BOTTOM).contains(&y)
                    && (y - tip.y).abs() >= 30.
                    && (y - tail.y).abs() >= 10.
            })
            .collect::<Vec<_>>();
        let distance = |y: f32| (y - tail.y).abs() + (y - tip.y).abs();
        lanes.sort_by(|&a, &b| distance(a).total_cmp(&distance(b)));
        lanes.dedup();
        for y in lanes {
            let via = [vec2(tail.x, y), vec2(tip.x, y)];
            if !indices.iter().any(|&r| {
                blocked(tail, via[0], r) || blocked(via[0], via[1], r) || blocked(via[1], tip, r)
            }) {
                return Cue::Routed { tail, tip, via };
            }
        }
    }
    best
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
        Cue::Arrow { tail, tip } | Cue::Transfer { tail, tip } | Cue::Routed { tail, tip, .. } => {
            let last = match cue {
                Cue::Routed { via, .. } => via[1],
                _ => tail,
            };
            let scale = if !matches!(cue, Cue::Arrow { .. }) {
                (last.distance(tip) / 34.).min(1.)
            } else {
                1.
            };
            let dir = (tip - last).normalize();
            let normal = vec2(-dir.y, dir.x);
            for (color, width, length, wing) in [
                (WHITE, 13., 23., 14.),
                (BLACK, 9., 20., 11.),
                (GREEN, 5., 16., 8.),
            ] {
                let (width, length, wing) = (width * scale, length * scale, wing * scale);
                if let Cue::Routed { via: [a, b], .. } = cue {
                    draw_line(tail.x, tail.y, a.x, a.y, width, color);
                    draw_line(a.x, a.y, b.x, b.y, width, color);
                    for p in [a, b] {
                        draw_circle(p.x, p.y, width / 2., color);
                    }
                }
                draw_line(last.x, last.y, tip.x, tip.y, width, color);
                let base = tip - dir * length;
                draw_triangle(
                    tip + dir * (width * 0.35),
                    base + normal * wing,
                    base - normal * wing,
                    color,
                );
            }
            if !matches!(cue, Cue::Arrow { .. }) {
                for (radius, color) in [(9., WHITE), (7., BLACK), (4., GREEN)] {
                    draw_circle(tail.x, tail.y, radius * scale, color);
                }
            }
        }
        Cue::Pair(a, b) => {
            for p in [a, b] {
                for (radius, color) in [(12., WHITE), (10., BLACK), (7., GREEN)] {
                    draw_poly(p.x, p.y, 4, radius, 0.0, color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaft_connects_both_cards_across_an_intervening_column() {
        for scale in [0.6, 1., 2.] {
            let card = |x| Rect::new(x * scale, 20. * scale, 80. * scale, 110. * scale);
            let (left, middle, right) = (card(0.), card(100.), card(200.));
            for (source, target) in [(left, right), (right, left)] {
                let Cue::Transfer { tail, tip } = transfer(&[source, target], &[]) else {
                    panic!()
                };
                assert_eq!((tail, tip), (center(source), center(target)));
                assert!(middle.contains((tail + tip) * 0.5));
                assert!(!middle.contains(tail) && !middle.contains(tip));
            }
        }
    }

    #[test]
    fn straight_shaft_can_clear_a_middle_rank_without_leaving_either_card() {
        let a = Rect::new(0., 0., 80., 110.);
        let b = Rect::new(200., 0., 80., 110.);
        let rank = Rect::new(100., 50., 24., 16.);
        assert!(blocked(center(a), center(b), rank));
        let Cue::Transfer { tail, tip } = transfer(&[a, b], &[rank]) else {
            panic!()
        };
        assert!(a.contains(tail) && b.contains(tip));
        assert!(!blocked(tail, tip, rank));
    }

    #[test]
    fn nearby_overlapping_and_empty_slots_keep_both_anchors() {
        let a = Rect::new(0., 0., 80., 110.);
        for b in [
            Rect::new(82., 0., 80., 110.),
            Rect::new(40., 300., 80., 110.),
        ] {
            assert_eq!(
                transfer(&[a, b], &[]),
                Cue::Transfer {
                    tail: center(a),
                    tip: center(b)
                }
            );
        }
        let lower = Rect::new(0., 16., 80., 110.);
        let Cue::Transfer { tail, tip } = transfer(&[a, lower], &[]) else {
            panic!()
        };
        assert!(a.contains(tail) && !lower.contains(tail));
        assert_eq!(tip, center(lower));
        assert_eq!(transfer(&[a, a], &[]), pointer(a));
    }

    #[test]
    fn continuous_route_avoids_a_tall_intervening_stack() {
        let a = Rect::new(0., 150., 80., 110.);
        let b = Rect::new(200., 150., 80., 110.);
        let ranks: Vec<_> = (0..8)
            .map(|i| Rect::new(100., 140. + i as f32 * 18., 26., 24.))
            .collect();
        let Cue::Routed { tail, via, tip } = transfer(&[a, b], &ranks) else {
            panic!()
        };
        assert_eq!((tail, tip), (center(a), center(b)));
        for segment in [tail, via[0], via[1], tip].windows(2) {
            assert!(!ranks.iter().any(|&r| blocked(segment[0], segment[1], r)));
        }
    }

    #[test]
    fn overlapping_run_starts_on_its_first_exposed_band() {
        let card = |y| Rect::new(20., y, 80., 110.);
        let target = Rect::new(320., 200., 80., 110.);
        let Cue::Transfer { tail, tip } = transfer(&[card(60.), card(78.), card(96.), target], &[])
        else {
            panic!()
        };
        assert_eq!(tail, vec2(60., 69.));
        assert_eq!(tip, center(target));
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
            let Cue::Transfer { tail, tip } = transfer(&spots, &indices) else {
                panic!()
            };
            let board = GenericBoard::new(&game, solgame_app::board::BoardLayout::KLONDIKE);
            assert_eq!(board.hit(&game, tail).unwrap().zone, from);
            assert_eq!(board.hit(&game, tip).unwrap().zone, to);
            assert!(!indices.iter().any(|&r| blocked(tail, tip, r)));
        }
        set_visible_span(0., 1000.);
    }

    #[test]
    fn pairs_have_non_directional_markers_and_stock_gets_a_pointer() {
        let a = Rect::new(10., 10., 60., 80.);
        let b = Rect::new(130., 10., 60., 80.);
        assert_eq!(pair(a, b), Cue::Pair(vec2(62., 18.), vec2(182., 18.)));
        let Cue::Arrow { tail, tip } = pointer(a) else {
            panic!("expected pointer")
        };
        assert_eq!(tip.y, center(a).y);
        assert!(tail.x > tip.x && tip.x > a.x + a.w);
    }
}
