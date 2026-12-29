//! How a hint looks: a soft light around the cards and a curved arrow between
//! them, drawn as meshes whose edges fade out.
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;

fn faded(color: Color, alpha: f32) -> Color {
    Color {
        a: color.a * alpha,
        ..color
    }
}

fn vertex(at: Vec2, color: Color) -> Vertex {
    Vertex::new(at.x, at.y, 0., 0., 0., color)
}

fn draw(vertices: Vec<Vertex>, indices: Vec<u16>) {
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

/// A strip along `points`: `half(t)` is half its solid width, `soft` how far
/// its edges fade out beyond that.
fn ribbon(points: &[Vec2], half: impl Fn(f32) -> f32, soft: f32, color: Color) {
    let last = points.len() - 1;
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    for (i, &p) in points.iter().enumerate() {
        let along = (points[(i + 1).min(last)] - points[i.saturating_sub(1)]).normalize_or_zero();
        let side = vec2(-along.y, along.x);
        let h = half(i as f32 / last as f32);
        for (offset, alpha) in [(-h - soft, 0.), (-h, 1.), (h, 1.), (h + soft, 0.)] {
            vertices.push(vertex(p + side * offset, faded(color, alpha)));
        }
        if i > 0 {
            let at = (i as u16) * 4;
            for k in 0..3 {
                indices.extend([
                    at + k,
                    at + k + 1,
                    at + k - 4,
                    at + k + 1,
                    at + k - 3,
                    at + k - 4,
                ]);
            }
        }
    }
    draw(vertices, indices);
}

/// The outline of a card with round corners, `out` beyond its edge.
fn outline(r: Rect, out: f32) -> Vec<Vec2> {
    const ROUND: f32 = 6.;
    let mut points = Vec::new();
    for (corner, center) in [
        vec2(r.right() - ROUND, r.bottom() - ROUND),
        vec2(r.x + ROUND, r.bottom() - ROUND),
        vec2(r.x + ROUND, r.y + ROUND),
        vec2(r.right() - ROUND, r.y + ROUND),
    ]
    .into_iter()
    .enumerate()
    {
        for step in 0..=6 {
            let angle = (corner as f32 + step as f32 / 6.) * std::f32::consts::FRAC_PI_2;
            points.push(center + Vec2::from_angle(angle) * (ROUND + out));
        }
    }
    points
}

/// Light around a card: a thin clear edge that fades outwards.
fn glow(r: Rect, color: Color) {
    const RINGS: [(f32, f32); 6] = [
        (-1.5, 0.),
        (-0.5, 1.),
        (1.5, 1.),
        (2.5, 0.55),
        (6., 0.22),
        (13., 0.),
    ];
    let count = outline(r, 0.).len() as u16;
    let mut vertices = Vec::new();
    for (out, alpha) in RINGS {
        vertices.extend(
            outline(r, out)
                .into_iter()
                .map(|p| vertex(p, faded(color, alpha))),
        );
    }
    let mut indices = Vec::new();
    for ring in 1..RINGS.len() as u16 {
        for i in 0..count {
            let (a, b) = (ring * count + i, ring * count + (i + 1) % count);
            indices.extend([a, b, a - count, b, b - count, a - count]);
        }
    }
    draw(vertices, indices);
}

/// The colours and weight of an arrow.
struct Look {
    fill: Color,
    edge: Color,
    /// How far the edge reaches beyond the fill.
    rim: f32,
    /// Half the width where the arrow starts and where its head begins.
    half: [f32; 2],
    head: f32,
}

const INK: Color = Color::new(0.06, 0.05, 0.03, 1.);
const GOLD: Color = Color::new(1., 0.824, 0.38, 1.);

fn look() -> Look {
    if contrast() {
        Look {
            fill: Color::new(0.35, 1., 0.39, 1.),
            edge: BLACK,
            rim: 2.5,
            half: [3., 3.5],
            head: 24.,
        }
    } else {
        Look {
            fill: GOLD,
            edge: Color::new(0.29, 0.196, 0.03, 1.),
            rim: 1.3,
            half: [0.8, 2.7],
            head: 20.,
        }
    }
}

fn contrast() -> bool {
    crate::view_options::current().contrast
}

/// Colours that tell hints shown together apart. A number goes with each, since
/// colours come back and not everyone can tell them apart.
const MANY: [Color; 8] = [
    GOLD,
    Color::new(0.47, 0.8, 1., 1.),
    Color::new(1., 0.56, 0.72, 1.),
    Color::new(0.68, 0.95, 0.4, 1.),
    Color::new(0.8, 0.68, 1., 1.),
    Color::new(1., 0.62, 0.3, 1.),
    Color::new(0.4, 0.95, 0.87, 1.),
    Color::new(0.96, 0.96, 0.96, 1.),
];

fn numbered(number: usize) -> Color {
    MANY[(number - 1) % MANY.len()]
}

/// Mark a card that hint `number` of several is about.
pub fn mark_numbered(card: Rect, number: usize) {
    if contrast() {
        crate::frame(card, INK);
        let inner = Rect::new(card.x + 3., card.y + 3., card.w - 6., card.h - 6.);
        crate::frame(inner, numbered(number));
    } else {
        glow(card, numbered(number));
    }
}

/// How far a badge reaches from its middle.
pub const BADGE: f32 = 9.;

/// The number of one hint of several, in its colour.
pub fn badge(at: Vec2, number: usize) {
    draw_circle(at.x, at.y, BADGE + 1.5, INK);
    draw_circle(at.x, at.y, BADGE, numbered(number));
    let size = if number < 10 { 15. } else { 12. };
    crate::centered(&number.to_string(), at.x, at.y + size * 0.35, size, INK);
}

/// Mark a card that a hint is about.
pub fn mark(card: Rect) {
    if crate::shared_card_paint::surface(
        card,
        solgame_app::card_scene::Surface::Mark(solgame_app::card_scene::Mark::Hint),
    ) {
        return;
    }
    if contrast() {
        crate::drop_targets::mark(card);
    } else {
        glow(card, GOLD);
    }
}

/// The part of a curve before its head of `length`, and where the head points.
fn shaft(points: &[Vec2], length: f32) -> (Vec<Vec2>, Vec2) {
    let tip = points[points.len() - 1];
    let mut shaft = vec![points[0]];
    let rest = &points[1..];
    shaft.extend(rest.iter().take_while(|p| p.distance(tip) > length));
    let dir = (tip - shaft[shaft.len() - 1]).normalize_or_zero();
    shaft.push(tip - dir * length);
    (shaft, dir)
}

/// An arrow head with a notch, `grow` larger than its nominal size.
fn head(tip: Vec2, dir: Vec2, length: f32, grow: f32, soft: f32, color: Color) {
    let side = vec2(-dir.y, dir.x) * (length * 0.5 + grow * 1.3);
    let back = tip - dir * (length + grow);
    let solid = [
        tip + dir * grow * 1.6,
        back + side,
        tip - dir * (length * 0.78 + grow),
        back - side,
    ];
    let middle = solid.iter().copied().sum::<Vec2>() / 4.;
    let rim = solid.map(|p| p + (p - middle).normalize_or_zero() * soft);
    let vertices = solid
        .map(|p| vertex(p, color))
        .into_iter()
        .chain(rim.map(|p| vertex(p, faded(color, 0.))))
        .collect();
    let mut indices = vec![0, 1, 2, 0, 2, 3];
    for i in 0..4 {
        let j = (i + 1) % 4;
        indices.extend([i, j, i + 4, j, j + 4, i + 4]);
    }
    draw(vertices, indices);
}

/// An arrow along `points`, which are at least two, with a soft shadow.
pub fn arrow(points: &[Vec2]) {
    arrow_as(points, look());
}

/// The arrow of hint `number` of several.
pub fn arrow_numbered(points: &[Vec2], number: usize) {
    let fill = numbered(number);
    let edge = INK;
    arrow_as(
        points,
        Look {
            fill,
            edge,
            ..look()
        },
    );
}

fn arrow_as(points: &[Vec2], look: Look) {
    let tip = points[points.len() - 1];
    // A short arrow is smaller as a whole, not only shorter.
    let scale = (points[0].distance(tip) / 45.).clamp(0.55, 1.);
    let length = look.head * scale;
    let (shaft, dir) = shaft(points, length * 0.8);
    let half = |t: f32| (look.half[0] + (look.half[1] - look.half[0]) * t) * scale;
    let layer = |shift: Vec2, grow: f32, soft: f32, color: Color| {
        let line: Vec<Vec2> = shaft.iter().map(|&p| p + shift).collect();
        ribbon(&line, |t| half(t) + grow, soft, color);
        head(tip + shift, dir, length, grow, soft, color);
    };
    let shade = Color::new(0., 0., 0., 0.38);
    layer(vec2(1.5, 3.5) * scale, 0., 5. * scale, shade);
    if contrast() {
        layer(Vec2::ZERO, (look.rim + 2.) * scale, 0.8, WHITE);
    }
    layer(Vec2::ZERO, look.rim * scale, 0.8, look.edge);
    layer(Vec2::ZERO, 0., 0.6, look.fill);
}

/// A diamond on a card's corner: one of two that go together.
pub fn peer(at: Vec2) {
    let look = look();
    let rims = [(12., WHITE), (10., look.edge), (7., look.fill)];
    for (radius, color) in &rims[usize::from(!contrast())..] {
        draw_poly(at.x, at.y, 4, *radius, 0., *color);
    }
}
