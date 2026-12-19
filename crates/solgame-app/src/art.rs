//! Original geometric playing-card artwork, drawn with the desktop renderer.
use macroquad::prelude::*;
use solgame_core::{Card, Suit};

pub fn rgb(n: u32) -> Color {
    Color::from_rgba((n >> 16) as u8, (n >> 8) as u8, n as u8, 255)
}
pub fn words(text: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(text, x, y, size, color);
}
pub fn centered(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let m = measure_text(text, None, size.round() as u16, 1.0);
    words(text, x - m.width / 2., y, size, color);
}
fn tri(x: f32, y: f32, s: f32, pts: [(f32, f32); 3], color: Color) {
    let [a, b, c] = pts.map(|(dx, dy)| vec2(x + dx * s, y + dy * s));
    draw_triangle(a, b, c, color);
}
pub fn pip(suit: Suit, x: f32, y: f32, s: f32, ink: Color) {
    match suit {
        Suit::Diamonds => {
            tri(x, y, s, [(-0.77, 0.), (0., -1.), (0.77, 0.)], ink);
            tri(x, y, s, [(-0.77, 0.), (0.77, 0.), (0., 1.)], ink);
        }
        Suit::Hearts => {
            draw_circle(x - 0.39 * s, y - 0.31 * s, s * 0.52, ink);
            draw_circle(x + 0.39 * s, y - 0.31 * s, s * 0.52, ink);
            tri(x, y, s, [(-0.87, -0.13), (0.87, -0.13), (0., 1.)], ink);
        }
        Suit::Clubs => {
            draw_circle(x, y - 0.48 * s, 0.49 * s, ink);
            draw_circle(x - 0.48 * s, y + 0.04 * s, 0.49 * s, ink);
            draw_circle(x + 0.48 * s, y + 0.04 * s, 0.49 * s, ink);
            tri(x, y, s, [(0., -0.12), (-0.36, 0.93), (0.36, 0.93)], ink);
        }
        Suit::Spades => {
            tri(x, y, s, [(0., -1.), (-0.77, -0.01), (0.77, -0.01)], ink);
            draw_circle(x - 0.35 * s, y + 0.11 * s, 0.49 * s, ink);
            draw_circle(x + 0.35 * s, y + 0.11 * s, 0.49 * s, ink);
            tri(x, y, s, [(0., 0.07), (-0.36, 1.), (0.36, 1.)], ink);
        }
    }
}
pub fn plate(r: Rect, rad: f32, color: Color) {
    draw_rectangle(r.x + rad, r.y, r.w - 2. * rad, r.h, color);
    draw_rectangle(r.x, r.y + rad, r.w, r.h - 2. * rad, color);
    for x in [r.x + rad, r.x + r.w - rad] {
        for y in [r.y + rad, r.y + r.h - rad] {
            draw_circle(x, y, rad, color);
        }
    }
}
pub fn frame(r: Rect, color: Color) {
    draw_rectangle_lines(r.x - 3., r.y - 3., r.w + 6., r.h + 6., 3., color);
}
pub fn card_back(r: Rect) {
    plate(r, 5., rgb(0xd0cbb7));
    let inner = Rect::new(r.x + 2., r.y + 2., r.w - 4., r.h - 4.);
    plate(inner, 4., rgb(0x23575d));
    draw_rectangle_lines(r.x + 6., r.y + 6., r.w - 12., r.h - 12., 1.5, rgb(0x86afa0));
    let cx = r.x + r.w / 2.;
    let cy = r.y + r.h / 2.;
    for i in 1..=4 {
        let w = i as f32 * r.w * 0.09;
        let h = i as f32 * r.h * 0.09;
        for (x1, y1, x2, y2) in [
            (cx, cy - h, cx + w, cy),
            (cx + w, cy, cx, cy + h),
            (cx, cy + h, cx - w, cy),
            (cx - w, cy, cx, cy - h),
        ] {
            draw_line(x1, y1, x2, y2, 1.4, rgb(0x92b5a4));
        }
    }
}
const PIPS: [&[(i8, i8)]; 10] = [
    &[(0, 0)],
    &[(0, -2), (0, 2)],
    &[(0, -2), (0, 0), (0, 2)],
    &[(-1, -2), (1, -2), (-1, 2), (1, 2)],
    &[(-1, -2), (1, -2), (0, 0), (-1, 2), (1, 2)],
    &[(-1, -2), (1, -2), (-1, 0), (1, 0), (-1, 2), (1, 2)],
    &[(-1, -2), (1, -2), (0, -1), (-1, 0), (1, 0), (-1, 2), (1, 2)],
    &[
        (-1, -2),
        (1, -2),
        (0, -1),
        (-1, 0),
        (1, 0),
        (0, 1),
        (-1, 2),
        (1, 2),
    ],
    &[
        (-1, -3),
        (1, -3),
        (-1, -1),
        (1, -1),
        (0, 0),
        (-1, 1),
        (1, 1),
        (-1, 3),
        (1, 3),
    ],
    &[
        (-1, -3),
        (1, -3),
        (0, -2),
        (-1, -1),
        (1, -1),
        (-1, 1),
        (1, 1),
        (0, 2),
        (-1, 3),
        (1, 3),
    ],
];
pub fn face(r: Rect, c: Card) {
    plate(Rect::new(r.x, r.y + 2., r.w, r.h), 5., rgb(0x142824));
    plate(r, 5., rgb(0xb7b6a8));
    plate(
        Rect::new(r.x + 1.4, r.y + 1.4, r.w - 2.8, r.h - 2.8),
        4.,
        rgb(0xfffcf2),
    );
    let ink = if matches!(c.suit, Suit::Diamonds | Suit::Hearts) {
        rgb(0xa32d37)
    } else {
        rgb(0x26373e)
    };
    let rank = c.rank.value();
    let label = match rank {
        1 => "A",
        2 => "2",
        3 => "3",
        4 => "4",
        5 => "5",
        6 => "6",
        7 => "7",
        8 => "8",
        9 => "9",
        10 => "10",
        11 => "J",
        12 => "Q",
        _ => "K",
    };
    words(label, r.x + 6., r.y + 20., 24., ink);
    pip(c.suit, r.x + 36., r.y + 12., 7., ink);
    let x = r.x + r.w / 2.;
    let y = r.y + r.h * 0.56;
    if rank <= 10 {
        for &(col, row) in PIPS[usize::from(rank - 1)] {
            pip(
                c.suit,
                x + f32::from(col) * r.w * 0.18,
                y + f32::from(row) * r.h * 0.104,
                if rank == 1 { 17. } else { 7. },
                ink,
            );
        }
    } else {
        for (dx, dy, rad) in [(0., -16., 7.), (-13., -11., 4.), (13., -11., 4.)] {
            draw_circle(x + dx, y + dy, rad, ink);
        }
        tri(x, y, 1., [(-16., -11.), (-10., 5.), (10., 5.)], ink);
        tri(x, y, 1., [(-16., -11.), (16., -11.), (10., 5.)], ink);
        draw_rectangle(x - 10., y + 7., 20., 2., ink);
        pip(c.suit, x, y + 21., 6., ink);
    }
}
