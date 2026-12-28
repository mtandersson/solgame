//! Small moving pictures that show what a setting in Options does (#983). Each
//! plays over and over on a piece of table, in the look that is chosen.
use crate::toolkit::*;
use crate::{
    appearance::Appearance,
    appearance_panel as panel,
    art::{
        card_back_themed, centered, face_themed, frame, index, pip, plate, rank_label, rgb,
        suit_ink, words, FaceTheme,
    },
    palette::{self, palette, Palette},
    table_theme,
};
use solgame_core::{Card, Rank, Suit};

/// Seconds for one round.
const ROUND: f64 = 3.6;
const CARD: Vec2 = vec2(50., 70.);
/// Where the card starts, and where it can go: a column and a foundation.
const START: Vec2 = vec2(50., 46.);
const COLUMN: Vec2 = vec2(150., 30.);
const LANDED: Vec2 = vec2(150., 50.);
const HOME: Vec2 = vec2(250., 46.);
const GOLD: Color = Color::new(1., 0.79, 0.4, 1.);

const TWO: Card = card(Suit::Hearts, 2);
const SEVEN: Card = card(Suit::Hearts, 7);
const EIGHT: Card = card(Suit::Clubs, 8);

const fn card(suit: Suit, rank: usize) -> Card {
    Card {
        suit,
        rank: Rank::ALL[rank - 1],
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Button {
    Left,
    Right,
}

/// How far something is that happens between `from` and `to`, soft at both ends.
fn between(t: f32, from: f32, to: f32) -> f32 {
    let part = ((t - from) / (to - from)).clamp(0., 1.);
    part * part * (3. - 2. * part)
}

/// The point in the round, and whether it is an odd one. Without motion the
/// picture stands still when the most can be seen.
fn moment(still: bool) -> (f32, bool) {
    if still {
        return (0.8, false);
    }
    let rounds = crate::ui_time::seconds() / ROUND;
    (rounds.fract() as f32, rounds as u64 % 2 == 1)
}

struct Scene {
    area: Rect,
    look: Appearance,
    t: f32,
}

impl Scene {
    fn at(&self, p: Vec2) -> Rect {
        let corner = self.area.point() + p;
        Rect::new(corner.x, corner.y, CARD.x, CARD.y)
    }

    fn face(&self, p: Vec2, card: Card) {
        face_themed(self.at(p), card, self.look.visual.face);
    }

    fn back(&self, p: Vec2) {
        card_back_themed(self.at(p), self.look.visual.back);
    }

    /// The column and the foundation that wait for a card.
    fn targets(&self) {
        self.face(COLUMN, EIGHT);
        table_theme::slot(self.at(HOME));
        self.face(HOME, card(Suit::Hearts, 1));
    }

    fn pointer(&self, p: Vec2, held: Option<Button>) {
        let tip = self.area.point() + p;
        let arrow = [(0., 0.), (0., 19.), (5., 15.), (13., 13.)].map(|(x, y)| tip + vec2(x, y));
        let [a, b, c, d] = arrow;
        draw_triangle(a, b, c, WHITE);
        draw_triangle(a, c, d, WHITE);
        for (from, to) in [(a, b), (b, c), (c, d), (d, a)] {
            draw_line(from.x, from.y, to.x, to.y, 1.6, BLACK);
        }
        // A mouse beside it, with the button that is down.
        let body = Rect::new(tip.x + 20., tip.y + 4., 20., 28.);
        plate(body, 7., BLACK);
        plate(
            Rect::new(body.x + 1.5, body.y + 1.5, 17., 25.),
            6.,
            rgb(0xf2f4f6),
        );
        for (button, x) in [(Button::Left, 2.5), (Button::Right, 10.5)] {
            if held == Some(button) {
                plate(
                    Rect::new(body.x + x, body.y + 2.5, 7., 10.),
                    3.,
                    rgb(0xd9480f),
                );
            }
        }
        draw_line(
            body.x + 10.,
            body.y + 2.,
            body.x + 10.,
            body.y + 13.,
            1.,
            BLACK,
        );
        draw_line(
            body.x + 2.,
            body.y + 13.,
            body.x + 18.,
            body.y + 13.,
            1.,
            BLACK,
        );
    }

    /// `card` goes to `to` between two moments, or stays.
    fn travel(&self, card: Card, to: Option<Vec2>, from: f32, until: f32) {
        let goal = to.unwrap_or(START);
        self.face(START.lerp(goal, between(self.t, from, until)), card);
    }

    /// Clicks on a card that is sent away.
    fn send(&self, button: Button, to_home: bool, on: bool) {
        self.targets();
        let (card, to) = if to_home {
            (TWO, HOME)
        } else {
            (SEVEN, LANDED)
        };
        self.travel(card, on.then_some(to), 0.42, 0.65);
        let down = match button {
            Button::Right => (0.24..0.34).contains(&self.t),
            Button::Left => (0.2..0.26).contains(&self.t) || (0.32..0.38).contains(&self.t),
        };
        self.pointer(START + vec2(24., 40.), down.then_some(button));
    }

    fn drag(&self, marked: bool) {
        self.targets();
        if marked {
            frame(self.at(COLUMN), GOLD);
        }
        let way = between(self.t, 0.25, 0.65);
        let p = START.lerp(LANDED, way);
        self.face(p, SEVEN);
        let held = (0.15..0.7).contains(&self.t);
        self.pointer(p + vec2(24., 40.), held.then_some(Button::Left));
    }

    fn click_twice(&self) {
        self.targets();
        self.travel(SEVEN, Some(LANDED), 0.6, 0.8);
        if (0.18..0.6).contains(&self.t) {
            frame(self.at(START), GOLD);
        }
        let way = between(self.t, 0.28, 0.48);
        let down = (0.14..0.2).contains(&self.t) || (0.52..0.58).contains(&self.t);
        let p = START.lerp(COLUMN, way) + vec2(24., 40.);
        self.pointer(p, down.then_some(Button::Left));
    }

    fn click_once(&self, on: bool) {
        self.targets();
        self.travel(SEVEN, on.then_some(LANDED), 0.35, 0.6);
        if !on && self.t > 0.25 {
            frame(self.at(START), GOLD);
        }
        let down = (0.18..0.26).contains(&self.t);
        self.pointer(START + vec2(24., 40.), down.then_some(Button::Left));
    }

    fn notice(&self, text: &str, buttons: &[&str]) {
        let p = palette();
        let r = Rect::new(self.area.x + 65., self.area.y + 40., 200., 84.);
        plate(
            Rect::new(r.x - 1., r.y - 1., r.w + 2., r.h + 2.),
            6.,
            rgb(p.border),
        );
        plate(r, 5., rgb(p.surface));
        centered(text, r.center().x, r.y + 30., 16., rgb(p.ink));
        let width = 84.;
        let left = r.center().x - (width + 6.) * buttons.len() as f32 / 2. + 3.;
        for (i, label) in buttons.iter().enumerate() {
            let b = Rect::new(left + (width + 6.) * i as f32, r.y + 46., width, 24.);
            let first = i == 0;
            plate(b, 4., rgb(if first { p.button } else { p.bar }));
            let ink = if first { 0xffffff } else { p.ink };
            centered(label, b.center().x, b.y + 17., 13., rgb(ink));
        }
    }

    /// A deal with a few cards.
    fn deal(&self, cards: [Card; 3]) {
        self.back(vec2(38., 46.));
        for (i, card) in cards.into_iter().enumerate() {
            self.face(vec2(108. + 66. * i as f32, 46.), card);
        }
    }

    fn time(&self, on: bool) {
        let p = palette();
        let cards = [EIGHT, SEVEN, card(Suit::Spades, 12)];
        self.deal(cards);
        let bar = Rect::new(self.area.x, self.area.bottom() - 26., self.area.w, 26.);
        draw_rectangle(bar.x, bar.y, bar.w, bar.h, rgb(p.bar));
        words("Moves 12", bar.x + 16., bar.y + 18., 14., rgb(p.ink));
        if on {
            let time = format!("Time 02:{:02}", crate::ui_time::seconds() as u64 % 60);
            words(&time, bar.x + 130., bar.y + 18., 14., rgb(p.ink));
        }
        words("F1 Help", bar.right() - 70., bar.y + 18., 14., rgb(p.ink));
    }

    fn uncover(&self, on: bool) {
        self.targets();
        if on && self.t > 0.65 {
            self.face(START, card(Suit::Diamonds, 11));
        } else {
            self.back(START);
        }
        self.travel(SEVEN, on.then_some(LANDED), 0.35, 0.6);
    }

    fn stock(&self, count: usize) {
        self.back(START);
        for (i, card) in [EIGHT, SEVEN, card(Suit::Spades, 12)][3 - count..]
            .iter()
            .enumerate()
        {
            let from = 0.2 + 0.08 * i as f32;
            if self.t > from {
                let goal = vec2(140. + 24. * i as f32, START.y);
                self.face(START.lerp(goal, between(self.t, from, from + 0.2)), *card);
            }
        }
    }

    fn score(&self, choice: usize) {
        self.targets();
        self.travel(TWO, Some(HOME), 0.3, 0.55);
        let (gain, cost) = [
            ("+5", None),
            ("+10", Some("Time −2")),
            ("+5", Some("Deal −52")),
        ][choice];
        let ink = table_theme::caption();
        if self.t > 0.5 {
            let p = self.area.point() + HOME + vec2(25., -10.);
            centered(gain, p.x, p.y, 22., ink);
        }
        if let Some(cost) = cost {
            words(cost, self.area.x + 16., self.area.y + 24., 16., ink);
        }
    }

    fn suits(&self, four: bool) {
        for (i, suit) in [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs]
            .into_iter()
            .enumerate()
        {
            let r = self.at(vec2(38. + 68. * i as f32, 46.));
            let ink = suit_ink(suit, FaceTheme::Traditional, four);
            plate(r, 4., rgb(0x8c8c8c));
            plate(Rect::new(r.x + 1., r.y + 1., r.w - 2., r.h - 2.), 3., WHITE);
            index(rank_label(1), r.x + 5., r.y + 19., 18., ink);
            pip(suit, r.center().x, r.center().y + 8., 14., ink);
        }
    }
}

/// A small window as it looks in these colours.
fn window(r: Rect, p: Palette) {
    plate(
        Rect::new(r.x - 1., r.y - 1., r.w + 2., r.h + 2.),
        5.,
        rgb(p.border),
    );
    plate(r, 4., rgb(p.surface));
    plate(Rect::new(r.x, r.y, r.w, 24.), 4., rgb(p.bar));
    words("Game", r.x + 10., r.y + 17., 14., rgb(p.ink));
    words("A window", r.x + 10., r.y + 46., 14., rgb(p.ink));
    words("with text", r.x + 10., r.y + 63., 13., rgb(p.muted));
    let button = Rect::new(r.x + 10., r.bottom() - 34., 56., 24.);
    plate(button, 4., rgb(p.button));
    centered("OK", button.center().x, button.y + 17., 14., WHITE);
}

/// Show what choice number `choice` of setting `id` does. Any other control
/// shows the cards and the table. `still` is for reduced motion.
pub fn draw(area: Rect, id: usize, choice: usize, look: Appearance, still: bool) {
    look.visual.table.draw(area);
    let motion = id == panel::MOTION;
    let (t, odd) = moment(still && !motion);
    let scene = Scene { area, look, t };
    let on = choice == 1;
    let home = panel::HOMES.get(choice) != Some(&Some(false));
    let usual = [EIGHT, SEVEN, card(Suit::Spades, 12)];
    match id {
        panel::MODE => {
            let left = Rect::new(area.x + 26., area.y + 18., 128., 126.);
            let right = Rect::new(area.x + 176., left.y, left.w, left.h);
            let wide = Rect::new(area.x + 75., left.y, 180., left.h);
            match palette::Mode::ALL[choice] {
                palette::Mode::System => {
                    window(left, look.visual.style.colors(false));
                    window(right, look.visual.style.colors(true));
                }
                mode => window(wide, look.visual.style.colors(mode == palette::Mode::Dark)),
            }
        }
        panel::STYLE => {
            let r = Rect::new(area.x + 75., area.y + 18., 180., 126.);
            window(r, palette::Style::ALL[choice].colors(palette::dark()));
        }
        panel::SUITS => scene.suits(on),
        panel::MOTION => {
            scene.targets();
            let (from, until) = if on { (0.499, 0.5) } else { (0.3, 0.7) };
            scene.travel(SEVEN, Some(LANDED), from, until);
        }
        panel::CONFIRM => {
            let new = !on && t > 0.4;
            scene.deal(if new {
                [TWO, card(Suit::Clubs, 13), card(Suit::Diamonds, 5)]
            } else {
                usual
            });
            if on && t > 0.25 {
                scene.notice("Leave this deal?", &["New deal", "Keep playing"]);
            }
        }
        panel::TIMER => scene.time(on),
        panel::STUCK => {
            scene.deal(usual);
            if choice > 0 && t > 0.25 {
                let says = ["", "No moves left", "Can't be won"][choice];
                scene.notice(says, &["Undo", "New deal"]);
            }
        }
        panel::AUTO => {
            scene.targets();
            scene.travel(TWO, on.then_some(HOME), 0.35, 0.6);
        }
        panel::FORCED_REVEALS => scene.uncover(on),
        panel::DRAW => scene.stock([1, 3][choice]),
        panel::SCORING => scene.score(choice),
        panel::INPUT if choice == 1 || choice == 0 && !odd => scene.drag(false),
        panel::INPUT => scene.click_twice(),
        panel::SINGLE => scene.click_once(on),
        panel::DROP_HINTS => scene.drag(on),
        panel::RIGHT_HOME => scene.send(Button::Right, true, home),
        panel::RIGHT_COLUMN => scene.send(Button::Right, false, on),
        panel::DOUBLE_HOME => scene.send(Button::Left, true, home),
        panel::DOUBLE_COLUMN => scene.send(Button::Left, false, on),
        _ => scene.deal(usual),
    }
}
