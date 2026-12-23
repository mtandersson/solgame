//! Card backs drawn from a few lines of geometry instead of a file.
//!
//! Every shape is a flat convex polygon in the same 100 × 140 space as the SVG
//! backs. A big deal shows dozens of backs at once, so each stays small.
use super::{backs::Polygon, rgb, BackTheme};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const CENTRE: Vec2 = vec2(50., 70.);
/// The part inside the frame that the pattern may fill.
const FIELD: Rect = Rect::new(8., 8., 84., 124.);

struct Pattern {
    polygons: Vec<Polygon>,
}

/// The convex shape `points` without what lies outside the field.
fn clipped(mut points: Vec<Vec2>) -> Vec<Vec2> {
    let edges: [fn(Vec2) -> f32; 4] = [
        |p| p.x - FIELD.x,
        |p| FIELD.right() - p.x,
        |p| p.y - FIELD.y,
        |p| FIELD.bottom() - p.y,
    ];
    for inside in edges {
        let mut kept = Vec::with_capacity(points.len() + 1);
        for (i, &b) in points.iter().enumerate() {
            let a = points[(i + points.len() - 1) % points.len()];
            let (da, db) = (inside(a), inside(b));
            if da * db < 0. {
                kept.push(a + (b - a) * (da / (da - db)));
            }
            if db >= 0. {
                kept.push(b);
            }
        }
        points = kept;
    }
    points.dedup_by(|a, b| a.distance(*b) < 0.02);
    if points.len() > 1 && points[0].distance(points[points.len() - 1]) < 0.02 {
        points.pop();
    }
    points
}

fn area(points: &[Vec2]) -> f32 {
    let next = points.iter().cycle().skip(1);
    points.iter().zip(next).map(|(a, b)| a.perp_dot(*b)).sum()
}

fn polar(angle: f32, length: f32) -> Vec2 {
    Vec2::from_angle(angle) * length
}

/// The same place seen from the other end of the card.
fn turned(p: Vec2) -> Vec2 {
    2. * CENTRE - p
}

impl Pattern {
    /// A pale card edge around a coloured field with a thin inner line.
    fn new(edge: u32, field: u32, line: u32) -> Self {
        let mut pattern = Self {
            polygons: Vec::new(),
        };
        for (inset, radius, color) in [
            (0., 6., edge),
            (2., 4., field),
            (5.5, 3., line),
            (6.7, 2., field),
        ] {
            let r = Rect::new(inset, inset, 100. - 2. * inset, 140. - 2. * inset);
            let corners = [
                (r.right() - radius, r.bottom() - radius),
                (r.x + radius, r.bottom() - radius),
                (r.x + radius, r.y + radius),
                (r.right() - radius, r.y + radius),
            ];
            let points = corners
                .into_iter()
                .enumerate()
                .flat_map(|(quarter, (x, y))| {
                    (0..4).map(move |step| {
                        let angle = PI / 2. * (quarter as f32 + step as f32 / 3.);
                        vec2(x, y) + polar(angle, radius)
                    })
                })
                .collect();
            pattern.polygons.push(Polygon {
                color: rgb(color),
                points,
            });
        }
        pattern
    }

    fn shape(&mut self, color: u32, points: impl IntoIterator<Item = Vec2>) {
        let mut points = clipped(points.into_iter().collect());
        let area = area(&points);
        if points.len() < 3 || area.abs() < 0.1 {
            return;
        }
        if area < 0. {
            points.reverse();
        }
        self.polygons.push(Polygon {
            color: rgb(color),
            points,
        });
    }

    fn line(&mut self, color: u32, a: Vec2, b: Vec2, width: f32) {
        let side = (b - a).normalize_or_zero().perp() * width / 2.;
        self.shape(color, [a + side, b + side, b - side, a - side]);
    }

    fn disc(&mut self, color: u32, at: Vec2, radius: f32, sides: usize) {
        self.shape(
            color,
            (0..sides).map(|i| at + polar(TAU * (i as f32 + 0.5) / sides as f32, radius)),
        );
    }

    fn rhombus(&mut self, color: u32, at: Vec2, half: Vec2) {
        let (x, y) = (vec2(half.x, 0.), vec2(0., half.y));
        self.shape(color, [at - y, at + x, at + y, at - x]);
    }

    /// A star of narrow points, each with a lit and a shaded side.
    fn star(&mut self, colors: [u32; 2], at: Vec2, radius: f32, points: usize, start: f32) {
        let step = PI / points as f32;
        for i in 0..points {
            let angle = start + 2. * step * i as f32;
            let tip = at + polar(angle, radius);
            for (color, side) in colors.into_iter().zip([-step, step]) {
                self.shape(color, [at, at + polar(angle + side, radius * 0.38), tip]);
            }
        }
    }

    fn snowflake(&mut self, color: u32, at: Vec2, radius: f32, branches: bool) {
        for arm in 0..6 {
            let angle = PI / 6. + PI / 3. * arm as f32;
            self.line(color, at, at + polar(angle, radius), radius * 0.09);
            if branches {
                for (along, length) in [(0.45, 0.34), (0.7, 0.24)] {
                    let from = at + polar(angle, radius * along);
                    for side in [-PI / 4., PI / 4.] {
                        let to = from + polar(angle + side, radius * length);
                        self.line(color, from, to, radius * 0.07);
                    }
                }
            }
        }
    }

    fn blossom(&mut self, [petal, heart]: [u32; 2], at: Vec2, radius: f32, start: f32) {
        for i in 0..5 {
            let middle = at + polar(start + TAU * i as f32 / 5., radius * 0.6);
            self.disc(petal, middle, radius * 0.42, 6);
        }
        self.disc(heart, at, radius * 0.26, 6);
    }

    fn leaf(&mut self, [lit, shaded]: [u32; 2], at: Vec2, length: f32, angle: f32) {
        let along = polar(angle, length / 2.);
        let across = along.perp() * 0.5;
        let [stalk, tip] = [at - along, at + along];
        for (color, side) in [(lit, 1.), (shaded, -1.)] {
            self.shape(
                color,
                [
                    stalk,
                    at - along * 0.45 + across * side * 0.85,
                    at + along * 0.15 + across * side,
                    tip,
                ],
            );
        }
        self.line(shaded, stalk - along * 0.35, stalk, length * 0.06);
    }
}

/// Uneven but fixed places over the upper half; the lower half mirrors them.
const SCATTER: [(f32, f32, f32); 9] = [
    (20., 20., 0.3),
    (49., 16., 1.9),
    (79., 23., 4.1),
    (33., 37., 5.2),
    (64., 39., 0.9),
    (16., 54., 2.7),
    (87., 55., 3.4),
    (45., 56., 4.6),
    (71., 63., 2.2),
];

fn scattered() -> impl Iterator<Item = (Vec2, f32, usize)> {
    SCATTER
        .into_iter()
        .enumerate()
        .flat_map(|(i, (x, y, angle))| {
            let at = vec2(x, y);
            [(at, angle, i), (turned(at), angle + PI, i)]
        })
}

pub(super) fn polygons(theme: BackTheme) -> Vec<Polygon> {
    let pattern = match theme {
        BackTheme::Waves => waves(),
        BackTheme::NightSky => night_sky(),
        BackTheme::Argyle => argyle(),
        BackTheme::Honeycomb => honeycomb(),
        BackTheme::Chevron => chevron(),
        BackTheme::Compass => compass(),
        BackTheme::Blossom => blossom(),
        BackTheme::Sunburst => sunburst(),
        BackTheme::Leaves => leaves(),
        BackTheme::Snowflakes => snowflakes(),
        _ => unreachable!("only patterned backs are made here"),
    };
    pattern.polygons
}

fn waves() -> Pattern {
    let mut art = Pattern::new(0xeef3f1, 0x12506a, 0x9fd0d3);
    for band in 0..9 {
        let y = 8. + 15.5 * band as f32;
        let surface = |x: f32, lift: f32| {
            let swell = (x / 84. * TAU * 1.5 + 1.6 * band as f32).sin();
            vec2(FIELD.x + x, y + lift + 3. * swell)
        };
        for i in 0..12 {
            let [a, b] = [i, i + 1].map(|i| 7. * i as f32);
            for (color, top, bottom) in [(0x2b7f94, 0., 6.5), (0xbfe3df, 0., 1.4)] {
                art.shape(
                    color,
                    [
                        surface(a, top),
                        surface(b, top),
                        surface(b, bottom),
                        surface(a, bottom),
                    ],
                );
            }
        }
    }
    art
}

fn night_sky() -> Pattern {
    let mut art = Pattern::new(0xe9e6f2, 0x1b2150, 0xd9c27a);
    for (at, angle, i) in scattered() {
        if at.distance(CENTRE) > 21. {
            let size = [3.4, 2.2, 5.][i % 3];
            let color = [0xf3e6b4, 0xaeb9e6][i % 2];
            art.star([color, color], at, size, 4, angle);
        }
    }
    // Two crescents facing each other keep the card the same both ways up.
    art.disc(0x2b3474, CENTRE, 21., 20);
    for side in [0., PI] {
        for i in 0..10 {
            let edge = |i: i32, radius: f32, shift: f32| {
                let angle = side - PI / 2. + PI * i as f32 / 10.;
                CENTRE + polar(side, shift) + polar(angle, radius)
            };
            let hollow = |i: i32| {
                let angle = PI * i as f32 / 10.;
                edge(i, 17., 0.) - polar(side, 8. * angle.sin())
            };
            art.shape(
                0xf0dc9a,
                [
                    edge(i, 17., 0.),
                    edge(i + 1, 17., 0.),
                    hollow(i + 1),
                    hollow(i),
                ],
            );
        }
    }
    art.star([0xffffff, 0xcfd6f4], CENTRE, 7., 4, PI / 4.);
    art
}

fn argyle() -> Pattern {
    let mut art = Pattern::new(0xf2ead9, 0x5c1a2b, 0xd3b06f);
    let half = vec2(10.5, 15.5);
    for row in 0..9 {
        for col in 0..5 {
            if row % 2 == 1 && col == 4 {
                continue;
            }
            let shift = if row % 2 == 1 { half.x } else { 0. };
            let at = vec2(
                FIELD.x + 2. * half.x * col as f32 + shift,
                FIELD.y + half.y * row as f32,
            );
            art.rhombus(if row % 2 == 1 { 0x7f2f42 } else { 0x43101d }, at, half);
        }
    }
    for i in -5..=9 {
        let x = FIELD.x + half.x * (2 * i + 1) as f32;
        let rise = FIELD.h * half.x / half.y;
        let top = vec2(x, FIELD.y);
        art.line(0xd3b06f, top, vec2(x + rise, FIELD.bottom()), 0.7);
        art.line(
            0xd3b06f,
            vec2(x + rise, FIELD.y),
            vec2(x, FIELD.bottom()),
            0.7,
        );
    }
    art
}

fn honeycomb() -> Pattern {
    let mut art = Pattern::new(0xf6efdc, 0x6d4312, 0xf0c257);
    let across = 9. * 3f32.sqrt();
    for row in -5..=5i32 {
        for col in -3..=3i32 {
            let shift = if row % 2 == 0 { 0. } else { across / 2. };
            let at = CENTRE + vec2(across * col as f32 + shift, 13.5 * row as f32);
            let ring = ((at - CENTRE) / vec2(1., 1.45)).length();
            let color = match ring {
                r if r < 1. => 0xfbe49a,
                r if r < 20. => 0xe6a72c,
                r if r < 37. => 0xc98620,
                _ => 0xa9691b,
            };
            art.disc(color, at, 8., 6);
        }
    }
    art
}

fn chevron() -> Pattern {
    let mut art = Pattern::new(0xf1f1ee, 0x22303f, 0xe08a5b);
    for band in 0..12 {
        let y = 1. + 11.6 * band as f32;
        let color = [0xe08a5b, 0x4e8d99, 0xe9d8b4][band % 3];
        for i in 0..4 {
            let [a, b] = [i, i + 1].map(|i| {
                let dip = if i % 2 == 0 { 0. } else { 9. };
                vec2(FIELD.x + 21. * i as f32, y + dip)
            });
            let down = vec2(0., 5.4);
            art.shape(color, [a, b, b + down, a + down]);
        }
    }
    art
}

fn compass() -> Pattern {
    let mut art = Pattern::new(0xf1e7d0, 0x24453f, 0xc9a45c);
    for (x, y) in [
        (FIELD.x, FIELD.y),
        (FIELD.right(), FIELD.y),
        (FIELD.x, FIELD.bottom()),
        (FIELD.right(), FIELD.bottom()),
    ] {
        art.disc(0x2f5a52, vec2(x, y), 26., 20);
        art.star([0xc9a45c, 0x8f7038], vec2(x, y), 22., 8, 0.);
    }
    art.disc(0xc9a45c, CENTRE, 37., 28);
    art.disc(0x2f5a52, CENTRE, 35.4, 28);
    art.disc(0x1b3631, CENTRE, 27., 24);
    art.star([0x8fae9f, 0x5d8073], CENTRE, 31., 8, PI / 8.);
    art.star([0xf0dca8, 0xb58d45], CENTRE, 35., 4, PI / 2.);
    art.disc(0x24453f, CENTRE, 4.5, 12);
    art.disc(0xf0dca8, CENTRE, 2.6, 10);
    art
}

fn blossom() -> Pattern {
    let mut art = Pattern::new(0xfaf0f0, 0x5f8f7c, 0xf3c9d2);
    for (at, angle, i) in scattered() {
        art.leaf([0x86b59b, 0x46735f], at + polar(angle, 8.), 9., angle);
        let colors = [[0xf8d3dc, 0xd9627f], [0xffffff, 0xe9b949]][i % 2];
        art.blossom(colors, at, [8.6, 7.][i % 2], angle);
    }
    art
}

fn sunburst() -> Pattern {
    let mut art = Pattern::new(0xfdf3dc, 0x1f7f93, 0xffd166);
    for ray in 0..16 {
        let angle = PI / 8. * ray as f32;
        let [a, b] = [-PI / 32., PI / 32.].map(|side| CENTRE + polar(angle + side, 90.));
        art.shape([0xf6b84a, 0xf4e2a6][ray % 2], [CENTRE, a, b]);
    }
    art.disc(0x1f7f93, CENTRE, 25., 24);
    art.star([0xffd166, 0xf29e38], CENTRE, 24., 12, 0.);
    art.disc(0xffe39a, CENTRE, 13., 20);
    art.disc(0xf6b84a, CENTRE, 9.5, 18);
    art
}

fn leaves() -> Pattern {
    let mut art = Pattern::new(0xf5ead6, 0x5a2d1d, 0xd99a4e);
    for (at, angle, i) in scattered() {
        let colors = [
            [0xe0862f, 0xb9611c],
            [0xd4b045, 0xa8842a],
            [0xb8402c, 0x8c2a1d],
        ][i % 3];
        art.leaf(colors, at, [19., 16., 21.][i % 3], angle);
    }
    art
}

fn snowflakes() -> Pattern {
    let mut art = Pattern::new(0xf1f6fa, 0x2a5578, 0xa9d0e8);
    for (at, _, i) in scattered() {
        if at.distance(CENTRE) > 30. {
            art.snowflake(0x8fbfdd, at, [6., 4.5, 7.][i % 3], false);
        }
    }
    art.snowflake(0xeaf5fc, CENTRE, 27., true);
    art
}
