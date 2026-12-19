mod art;
mod table;

use art::{card_back, centered, face, frame, pip, plate, rgb, words};
use macroquad::prelude::*;
use solgame_core::{Game, Suit};
use table::{Spot, Table};

const W: f32 = 1000.;
const H: f32 = 685.;
const CW: f32 = 117.;
const CH: f32 = 145.;
const TOP: f32 = 108.;
const ROW: f32 = 297.;
const BOTTOM: f32 = 617.;
const SIDE: f32 = 30.;
const GAP: f32 = 137.;

fn card_rect(col: usize, y: f32) -> Rect {
    Rect::new(SIDE + col as f32 * GAP, y, CW, CH)
}
fn slot(s: Spot) -> Rect {
    match s {
        Spot::Stock => card_rect(0, TOP),
        Spot::Waste => card_rect(1, TOP),
        Spot::Base(suit) => card_rect(3 + Suit::ALL.iter().position(|v| *v == suit).unwrap(), TOP),
        Spot::Column(c, _) => card_rect(c, ROW),
    }
}
/// Shrink the exposed bands of long columns rather than clipping the bottom card.
fn column_layout(game: &Game, col: usize) -> Vec<Rect> {
    let cards = game.column(col);
    let mut y = ROW;
    let desired: f32 = cards
        .iter()
        .take(cards.len().saturating_sub(1))
        .map(|c| if c.face_up { 25. } else { 13. })
        .sum();
    let scale = ((BOTTOM - ROW - CH) / desired.max(1.)).min(1.);
    cards
        .iter()
        .map(|card| {
            let r = card_rect(col, y);
            y += scale * if card.face_up { 25. } else { 13. };
            r
        })
        .collect()
}
fn hit(table: &Table, p: Vec2) -> Option<Spot> {
    for s in [Spot::Stock, Spot::Waste]
        .into_iter()
        .chain(Suit::ALL.into_iter().map(Spot::Base))
    {
        if slot(s).contains(p) {
            return Some(s);
        }
    }
    for c in 0..7 {
        let rects = column_layout(&table.game, c);
        if rects.is_empty() && slot(Spot::Column(c, 0)).contains(p) {
            return Some(Spot::Column(c, 0));
        }
        for (i, r) in rects.iter().enumerate().rev() {
            if r.contains(p) {
                return Some(Spot::Column(c, i));
            }
        }
    }
    None
}
fn outline(table: &Table, s: Spot, r: Rect, keys: bool) {
    if table.selected == Some(s) {
        frame(r, rgb(0xffc967));
    } else if keys && s == table.focus {
        frame(r, rgb(0xa6e7dc));
    }
}
fn empty(r: Rect, caption: Option<&str>) {
    plate(r, 5., rgb(0x35685c));
    plate(
        Rect::new(r.x + 1.5, r.y + 1.5, r.w - 3., r.h - 3.),
        4.,
        rgb(0x214c41),
    );
    if let Some(t) = caption {
        centered(t, r.x + r.w / 2., r.y + r.h / 2. + 5., 17., rgb(0xa5bcaa));
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Auto,
    Finish,
    Undo,
    Restart,
    New,
}
const BTNS: [(Action, &str, f32, f32); 5] = [
    (Action::Finish, "Finish (F8)", 324., 129.),
    (Action::Auto, "Auto: off (F7)", 463., 152.),
    (Action::Undo, "Undo (U)", 625., 103.),
    (Action::Restart, "Replay (R)", 737., 105.),
    (Action::New, "New (N)", 851., 118.),
];
fn button_rect(x: f32, w: f32) -> Rect {
    Rect::new(x, 28., w, 37.)
}
fn render(table: &Table, keys: bool, confirm: Option<Action>, mouse: Vec2) {
    clear_background(rgb(0x193e36));
    draw_rectangle(0., 0., W, H, rgb(0x214c41));
    draw_rectangle(0., 0., W, 87., rgb(0x15382f));
    words("S O L G A M E", 30., 35., 21., rgb(0xf0cd91));
    words("Klondike", 29., 71., 40., rgb(0xfff9e9));
    words("DRAW ONE", 220., 36., 17., rgb(0xbed0ba));
    words(
        &format!("Deal {}", table.game.seed()),
        220.,
        57.,
        16.,
        rgb(0xbed0ba),
    );
    for (a, label, x, w) in BTNS {
        let r = button_rect(x, w);
        plate(
            r,
            6.,
            if confirm == Some(a) {
                rgb(0x876634)
            } else if r.contains(mouse) {
                rgb(0x426c5c)
            } else {
                rgb(0x2b5246)
            },
        );
        centered(
            if confirm == Some(a) {
                "Confirm?"
            } else if a == Action::Auto && table.autoplay {
                "Auto: on (F7)"
            } else if a == Action::Finish && table.is_finishing() {
                "Stop (F8)"
            } else {
                label
            },
            r.x + r.w / 2.,
            r.y + 24.,
            21.,
            rgb(0xfbf5e4),
        );
    }
    for s in [Spot::Stock, Spot::Waste]
        .into_iter()
        .chain(Suit::ALL.into_iter().map(Spot::Base))
    {
        let r = slot(s);
        match s {
            Spot::Stock => {
                if table.game.stock_len() > 0 {
                    card_back(r);
                } else if table.game.waste().is_empty() {
                    empty(r, Some("Empty"));
                } else {
                    empty(r, Some("Recycle"));
                }
                centered(
                    &format!("STOCK  {}", table.game.stock_len()),
                    r.x + CW / 2.,
                    r.y + CH + 21.,
                    17.,
                    rgb(0xc3d4c2),
                );
            }
            Spot::Waste => {
                if let Some(&c) = table.game.waste().last() {
                    face(r, c);
                } else {
                    empty(r, None);
                }
                centered("WASTE", r.x + CW / 2., r.y + CH + 21., 17., rgb(0xc3d4c2));
            }
            Spot::Base(suit) => {
                if let Some(&c) = table.game.foundation(suit).last() {
                    face(r, c);
                } else {
                    empty(r, None);
                    pip(suit, r.x + CW / 2., r.y + CH / 2., 15., rgb(0x6a9080));
                }
            }
            _ => unreachable!(),
        }
        outline(table, s, r, keys);
    }
    words(
        "FOUNDATIONS",
        slot(Spot::Base(Suit::ALL[0])).x,
        TOP + CH + 21.,
        17.,
        rgb(0xc3d4c2),
    );
    for c in 0..7 {
        let cards = table.game.column(c);
        if cards.is_empty() {
            let s = Spot::Column(c, 0);
            let r = slot(s);
            empty(r, Some("K"));
            outline(table, s, r, keys);
        } else {
            for (i, (&v, r)) in cards.iter().zip(column_layout(&table.game, c)).enumerate() {
                if v.face_up {
                    face(r, v.card);
                } else {
                    card_back(r);
                }
                outline(table, Spot::Column(c, i), r, keys);
            }
        }
    }
    draw_rectangle(0., 626., W, H - 626., rgb(0x15382f));
    let progress;
    let msg = if confirm.is_some() {
        "Press the same command again to replace this deal, or Esc to keep playing."
    } else if table.game.is_won() {
        "You won! Start a new deal, replay this one, or undo."
    } else if table.is_finishing() {
        progress = format!(
            "Finishing: {} left. Esc or click to stop.",
            table.finish_remaining()
        );
        &progress
    } else {
        table.message
    };
    words(msg, 30., 651., 21., rgb(0xf0cd91));
    words("Tab / arrows: navigate    Enter: select/move    D: draw    Q: to foundation    F7: autoplay    F8: finish    U: undo    Esc: stop",30.,674.,17.,rgb(0xc3d4c2));
}
fn command(table: &mut Table, action: Action, confirm: &mut Option<Action>) {
    if action == Action::Finish {
        *confirm = None;
        table.toggle_finish();
        return;
    }
    table.stop_finish();
    if action == Action::Auto {
        *confirm = None;
        table.toggle_autoplay();
        return;
    }
    if action == Action::Undo {
        *confirm = None;
        table.undo();
        return;
    }
    if *confirm != Some(action) {
        *confirm = Some(action);
        return;
    }
    let seed = table.game.seed();
    *table = Table::new(if action == Action::New {
        seed.wrapping_add(1)
    } else {
        seed
    });
    *confirm = None;
}
/// At most one game action per keyboard frame, including simultaneous presses.
fn play_keys(table: &mut Table, pressed: impl Fn(KeyCode) -> bool, shift: bool) -> bool {
    use KeyCode::*;
    if pressed(F8) {
        table.toggle_finish();
    } else if pressed(F7) {
        table.toggle_autoplay();
    } else if pressed(Q) {
        table.quick_move();
    } else if pressed(Enter) || pressed(Space) {
        table.activate(table.focus);
    } else if pressed(D) {
        table.draw();
    } else if pressed(Tab) || pressed(Left) || pressed(Right) {
        table.change_pile(if pressed(Left) || (pressed(Tab) && shift) {
            -1
        } else {
            1
        });
    } else if pressed(Up) || pressed(Down) {
        table.change_depth(if pressed(Up) { -1 } else { 1 });
    } else {
        return false;
    }
    true
}

#[cfg(test)]
mod input_tests {
    use super::*;
    #[test]
    fn concurrent_play_keys_cannot_draw_a_second_card() {
        let mut table = Table::new(5);
        let stock = table.game.stock_len();
        table.focus = Spot::Column(2, 2);
        play_keys(&mut table, |k| matches!(k, KeyCode::Q | KeyCode::D), false);
        assert_eq!(table.game.move_count(), 1);
        assert_eq!(table.game.stock_len(), stock);
        table.focus = Spot::Stock;
        play_keys(
            &mut table,
            |k| matches!(k, KeyCode::Enter | KeyCode::D),
            false,
        );
        assert_eq!(table.game.move_count(), 2);
        assert_eq!(table.game.stock_len(), stock - 1);
    }
}
fn settings() -> Conf {
    Conf {
        window_title: "Solgame | Klondike".to_owned(),
        window_width: 1000,
        window_height: 685,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}
fn start_seed() -> u64 {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--seed" {
            if let Some(seed) = args.next().and_then(|v| v.parse().ok()) {
                return seed;
            }
        }
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
#[macroquad::main(settings)]
async fn main() {
    let mut table = Table::new(start_seed());
    let mut keys = false;
    let mut confirm = None;
    let mut next_auto = 0.;
    let mut down: Option<(Spot, Vec2)> = None;
    loop {
        let scale = (screen_width() / W).min(screen_height() / H).max(0.01);
        let full = vec2(screen_width() / scale, screen_height() / scale);
        let off = (full - vec2(W, H)) / 2.;
        set_camera(&Camera2D::from_display_rect(Rect::new(
            -off.x, -off.y, full.x, full.y,
        )));
        let (mx, my) = mouse_position();
        let mouse = vec2(mx, my) / scale - off;
        if is_key_pressed(KeyCode::Escape) {
            table.autoplay = false;
            table.cancel();
            confirm = None;
            down = None;
            keys = true;
        } else if is_key_pressed(KeyCode::U)
            || ((is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
                && is_key_pressed(KeyCode::Z))
        {
            command(&mut table, Action::Undo, &mut confirm);
            keys = true;
        } else if is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::N) {
            command(
                &mut table,
                if is_key_pressed(KeyCode::R) {
                    Action::Restart
                } else {
                    Action::New
                },
                &mut confirm,
            );
            keys = true;
        } else if confirm.is_none()
            && play_keys(
                &mut table,
                is_key_pressed,
                is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
            )
        {
            keys = true;
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            keys = false;
            if let Some((a, _, _, _)) = BTNS
                .iter()
                .find(|(_, _, x, w)| button_rect(*x, *w).contains(mouse))
            {
                command(&mut table, *a, &mut confirm);
                down = None;
            } else if confirm.is_none() {
                table.stop_finish();
                down = hit(&table, mouse).map(|s| (s, mouse));
            }
        }
        if is_mouse_button_released(MouseButton::Left) {
            if let Some((s, origin)) = down.take() {
                if let Some(end) = hit(&table, mouse) {
                    if origin.distance(mouse) > 7. && !s.same_pile(end) {
                        // Drags transfer an actual face-up source only; never accidentally deal stock.
                        if !matches!(s, Spot::Stock) && !matches!(end, Spot::Stock) {
                            table.selected = None;
                            table.activate(s);
                            if table.selected == Some(s) {
                                table.activate(end);
                            }
                        }
                    } else if s.same_pile(end) {
                        table.activate(s);
                    }
                }
            }
        }
        let now = get_time();
        if get_last_key_pressed().is_some()
            || is_mouse_button_down(MouseButton::Left)
            || is_mouse_button_released(MouseButton::Left)
            || confirm.is_some()
        {
            next_auto = now + 0.22;
        } else if now >= next_auto && (table.is_finishing() || table.autoplay) {
            if table.is_finishing() {
                table.tick_finish();
            } else {
                table.tick_autoplay();
            }
            next_auto = now + 0.22;
        }
        render(&table, keys, confirm, mouse);
        next_frame().await;
    }
}
