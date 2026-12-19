//! Static, paint-only directional cues for the ranked hint overlay.
use macroquad::prelude::*;

const GREEN: Color = Color::new(0.35, 1.0, 0.39, 1.0);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cue {
    Arrow { tail: Vec2, tip: Vec2 },
    Transfer { origin: Vec2, tail: Vec2, tip: Vec2 },
    Pair(Vec2, Vec2),
}

fn center(r: Rect) -> Vec2 {
    vec2(r.x + r.w * 0.5, r.y + r.h * 0.5)
}

fn edge_distance(rect: Rect, dir: Vec2) -> f32 {
    (rect.w * 0.5 / dir.x.abs()).min(rect.h * 0.5 / dir.y.abs())
}

fn pointer(rect: Rect) -> Cue {
    // Point at the middle of the right edge, clear of the card's indexed corners.
    let tip = vec2(rect.x + rect.w + 1.0, center(rect).y);
    Cue::Arrow {
        tail: tip + vec2(30.0, 0.0),
        tip,
    }
}

fn transfer(source: Rect, target: Rect) -> Cue {
    let a = center(source);
    let b = center(target);
    let dir = (b - a).normalize_or_zero();
    if dir == Vec2::ZERO {
        return pointer(target);
    }
    let tip = b - dir * (edge_distance(target, dir) + 13.0);
    let tail = a + dir * (edge_distance(source, dir) + 13.0);
    let gap = (tip - tail).dot(dir);
    if gap > 42.0 {
        Cue::Transfer {
            origin: tail,
            tail: tip - dir * 32.0,
            tip,
        }
    } else if gap >= 24.0 {
        Cue::Arrow { tail, tip }
    } else {
        // Tight / overlapping stacks: preserve move direction in a compact
        // arrow over the destination's centre, not across the exposed indices.
        Cue::Arrow {
            tail: b - dir * 15.0,
            tip: b + dir * 15.0,
        }
    }
}

fn pair(a: Rect, b: Rect) -> Cue {
    // Matching diamonds show two peers, not an ordered transfer.
    let marker = |r: Rect| vec2(r.x + r.w - 8.0, r.y + 8.0);
    Cue::Pair(marker(a), marker(b))
}

pub(crate) fn draw(move_to: bool, is_pair: bool, spots: &[Rect]) {
    let Some(&first) = spots.first() else {
        return;
    };
    let last = *spots.last().expect("non-empty");
    draw_cue(if move_to && spots.len() >= 2 {
        transfer(first, last)
    } else if is_pair && spots.len() == 2 {
        pair(first, last)
    } else {
        pointer(first)
    });
}

fn draw_cue(cue: Cue) {
    match cue {
        Cue::Arrow { tail, tip } => {
            let dir = (tip - tail).normalize();
            let normal = vec2(-dir.y, dir.x);
            for (color, width, length, wing) in [
                (WHITE, 13., 23., 14.),
                (BLACK, 9., 20., 11.),
                (GREEN, 5., 16., 8.),
            ] {
                draw_line(tail.x, tail.y, tip.x, tip.y, width, color);
                let base = tip - dir * length;
                draw_triangle(
                    tip + dir * (width * 0.35),
                    base + normal * wing,
                    base - normal * wing,
                    color,
                );
            }
        }
        Cue::Transfer { origin, tail, tip } => {
            for (radius, color) in [(9., WHITE), (7., BLACK), (4., GREEN)] {
                draw_circle(origin.x, origin.y, radius, color);
            }
            draw_cue(Cue::Arrow { tail, tip });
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
    fn transfer_leaves_room_for_both_horizontal_and_vertical_card_edges() {
        let a = Rect::new(10., 10., 60., 80.);
        for b in [
            Rect::new(170., 10., 60., 80.),
            Rect::new(10., 190., 60., 80.),
        ] {
            let Cue::Transfer { origin, tail, tip } = transfer(a, b) else {
                panic!("expected bounded arrow and a source marker")
            };
            let dir = (center(b) - center(a)).normalize();
            assert!(
                !a.contains(origin - dir * 9.0),
                "source ring clears the card"
            );
            assert!(
                !b.contains(tip + dir * 11.1),
                "outlined arrow head clears the card"
            );
            assert_eq!(tip.distance(tail), 32.0);
            assert!((tip - tail).dot(dir) > 0.);
        }
    }

    #[test]
    fn compact_arrow_still_points_toward_target_in_both_directions() {
        let a = Rect::new(10., 10., 60., 80.);
        let b = Rect::new(14., 10., 60., 80.);
        for (src, dst) in [(a, b), (b, a)] {
            let Cue::Arrow { tail, tip } = transfer(src, dst) else {
                panic!("expected arrow")
            };
            assert!((tip - tail).dot(center(dst) - center(src)) > 0.);
            assert!(transfer(src, src) == pointer(src));
        }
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
