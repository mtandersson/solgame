//! Plays the current game by itself on a deal of its own (#897). The table here
//! never meets autosave, history or the player's own table, which waits behind it.
use crate::{
    animate_table,
    art::{self, centered, rgb, shortened, words},
    card_flight,
    deal_number::{from_source, DealNumberSource, SystemDealNumbers},
    dialog_style, draw_hint, generic_layout, motion_speed,
    palette::palette,
    run_clear,
    ui::table::board::{render_generic, shell},
    viewport, Appearance, DealMotion,
};
use macroquad::prelude::*;
use solgame_app::generic_table::GenericTable;
use solgame_core::engine::{
    demo::{caption, Search},
    Action,
};

/// Work per frame while a deal is chosen, in seconds.
const SLICE: f64 = 0.012;
/// After this much work the best deal so far will do.
const ENOUGH: f64 = 0.6;
/// The largest games may take this long before their first deal is played through.
const LIMIT: f64 = 3.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pace {
    Slow,
    Normal,
    Fast,
}

impl Pace {
    /// How long a caption stays before its move is made.
    const fn seconds(self) -> f32 {
        match self {
            Self::Slow => 5.,
            Self::Normal => 2.6,
            Self::Fast => 0.9,
        }
    }

    const fn next(self) -> (Self, &'static str) {
        match self {
            Self::Slow => (Self::Normal, "Speed: slow (S)"),
            Self::Normal => (Self::Fast, "Speed: normal (S)"),
            Self::Fast => (Self::Slow, "Speed: fast (S)"),
        }
    }
}

/// The search for a deal that shows the game well.
struct Choice {
    table: GenericTable,
    search: Search,
    best: Option<(GenericTable, Search)>,
    spent: f64,
}

impl Choice {
    fn new(table: GenericTable) -> Self {
        Self {
            search: Search::new(&table.game),
            table,
            best: None,
            spent: 0.,
        }
    }

    /// Whether a deal has been chosen, which is then in `best`.
    fn work(
        &mut self,
        deal: &dyn Fn(u64) -> Option<GenericTable>,
        numbers: &dyn DealNumberSource,
    ) -> bool {
        let start = solgame_app::platform::Instant::now();
        loop {
            self.search.step();
            let now = self.spent + start.elapsed().as_secs_f64();
            if self.search.is_done() || now > LIMIT {
                let last = self.table.progress().deal.seed;
                let next = deal(from_source(numbers, Some(last)));
                let no_more = next.is_none();
                // The same deal again if there is no other: it is shown as it is.
                let Some(table) = next.or_else(|| deal(last)) else {
                    return self.best.is_some();
                };
                let search = Search::new(&table.game);
                let table = std::mem::replace(&mut self.table, table);
                let search = std::mem::replace(&mut self.search, search);
                if self.best.as_ref().is_none_or(|best| search.beats(&best.1)) {
                    self.best = Some((table, search));
                }
                let won = self.best.as_ref().is_some_and(|best| best.1.is_won());
                if won || no_more || now > ENOUGH {
                    return true;
                }
            }
            if start.elapsed().as_secs_f64() > SLICE {
                self.spent = now;
                return false;
            }
        }
    }
}

struct Show {
    table: GenericTable,
    moves: Vec<Action>,
    next: usize,
    /// What the next move is, or how the demo ended.
    line: String,
    waited: f32,
    motion: DealMotion,
}

impl Show {
    fn new(table: GenericTable, moves: Vec<Action>) -> Self {
        let mut show = Self {
            table,
            moves,
            next: 0,
            line: String::new(),
            waited: 0.,
            motion: DealMotion::default(),
        };
        show.tell();
        show
    }

    fn action(&self) -> Option<Action> {
        self.moves.get(self.next).copied()
    }

    fn tell(&mut self) {
        self.waited = 0.;
        self.line = match self.action() {
            Some(action) => caption(&self.table.game, action),
            None if self.table.game.is_won() => {
                format!("The demo won this deal in {} moves.", self.moves.len())
            }
            None => "The demo is stuck: it found no way to win from here. Press N for a new deal."
                .into(),
        };
    }

    fn play(&mut self) {
        if let Some(action) = self.action() {
            if let Err(error) = self.table.execute(action) {
                // The moves were found on this very deal.
                eprintln!("Demo: {error:?}");
                self.moves.truncate(self.next);
            } else {
                self.next += 1;
            }
            self.tell();
        }
    }
}

enum Stage {
    Choosing(Box<Choice>),
    Showing(Box<Show>),
}

pub struct Demo {
    stage: Stage,
    title: String,
    deal: Box<dyn Fn(u64) -> Option<GenericTable>>,
    numbers: Box<dyn DealNumberSource>,
    playing: bool,
    pace: Pace,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Press {
    toggle: bool,
    step: bool,
    pace: bool,
    fresh: bool,
}

impl Demo {
    /// `deal` lays out the game to show.
    pub fn new(
        title: String,
        deal: impl Fn(u64) -> Option<GenericTable> + 'static,
    ) -> Option<Self> {
        Self::with_numbers(title, deal, Box::new(SystemDealNumbers))
    }

    fn with_numbers(
        title: String,
        deal: impl Fn(u64) -> Option<GenericTable> + 'static,
        numbers: Box<dyn DealNumberSource>,
    ) -> Option<Self> {
        settle();
        let first = deal(from_source(numbers.as_ref(), None))?;
        Some(Self {
            stage: Stage::Choosing(Box::new(Choice::new(first))),
            title,
            deal: Box::new(deal),
            numbers,
            playing: true,
            pace: Pace::Normal,
        })
    }

    fn update(&mut self, press: Press, dt: f32, reduced: bool) {
        if press.pace {
            self.pace = self.pace.next().0;
        }
        if press.fresh {
            settle();
            let current = match &self.stage {
                Stage::Choosing(choice) => choice.table.game.seed(),
                Stage::Showing(show) => show.table.game.seed(),
            };
            if let Some(first) = (self.deal)(from_source(self.numbers.as_ref(), Some(current))) {
                self.stage = Stage::Choosing(Box::new(Choice::new(first)));
            }
            self.playing = true;
        }
        match &mut self.stage {
            Stage::Choosing(choice) => {
                self.playing ^= press.toggle;
                if choice.work(&self.deal, self.numbers.as_ref()) {
                    if let Some((table, search)) = choice.best.take() {
                        let mut show = Show::new(table, search.moves());
                        show.motion.begin(reduced);
                        self.stage = Stage::Showing(Box::new(show));
                    }
                }
            }
            Stage::Showing(show) => {
                if press.step {
                    self.playing = false;
                } else {
                    self.playing ^= press.toggle;
                }
                show.table
                    .set_supermove_speed(if reduced { 0. } else { motion_speed::scale() });
                let moving = show.motion.active() || show.table.supermove_frame().is_some();
                show.motion.advance(dt, press.step || reduced);
                show.table.advance_supermove(dt, press.step || reduced);
                if moving && !press.step {
                    return;
                }
                if self.playing {
                    show.waited += dt;
                }
                if press.step || (self.playing && show.waited >= self.pace.seconds()) {
                    show.play();
                }
                animate_table(&mut show.table, &mut show.motion, reduced);
            }
        }
    }

    /// One frame, on the board's own camera. Returns whether the demo is over.
    pub fn frame(&mut self, look: Appearance, mouse: Vec2, focused: bool, reduced: bool) -> bool {
        let view = viewport::visible();
        let top = Rect::new(
            view.x,
            view.y,
            view.w,
            (crate::chrome::HEADER - view.y).max(40.),
        );
        let buttons: [Rect; 5] = std::array::from_fn(|i| button(top, i));
        let ended = matches!(&self.stage, Stage::Showing(show) if show.action().is_none());
        let ready = matches!(self.stage, Stage::Showing(_)) && !ended;
        let pressed = |i: usize, key: KeyCode| {
            focused
                && (is_key_pressed(key)
                    || is_mouse_button_pressed(MouseButton::Left) && buttons[i].contains(mouse))
        };
        if pressed(4, KeyCode::Escape) {
            settle();
            return true;
        }
        let press = Press {
            toggle: !ended && pressed(0, KeyCode::Space),
            step: ready && pressed(1, KeyCode::Right),
            pace: pressed(2, KeyCode::S),
            fresh: pressed(3, KeyCode::N),
        };
        let dt = if focused {
            crate::ui_time::delta().min(0.1)
        } else {
            0.
        };
        self.update(press, dt, reduced);

        let (count, line) = match &self.stage {
            Stage::Choosing(_) => {
                shell(look, "");
                let line = "Looking for a deal that shows the game well…";
                (String::new(), line)
            }
            Stage::Showing(show) => {
                draw_show(show, look, reduced);
                let count = format!("Move {} of {}", show.next, show.moves.len());
                (count, show.line.as_str())
            }
        };
        draw_rectangle(top.x, top.y, top.w, top.h, rgb(palette().surface));
        let ink = rgb(palette().ink);
        let title = format!("Demo · {}", self.title);
        let title = shortened(&title, 18., top.w * 0.24);
        let middle = top.center().y;
        words(&title, top.x + 14., middle - 1., 18., ink);
        words(&count, top.x + 14., middle + 17., 14., rgb(palette().muted));
        let labels = [
            if self.playing {
                "Pause (Space)"
            } else {
                "Play (Space)"
            },
            "Step (→)",
            self.pace.next().1,
            "New deal (N)",
            "Stop (Esc)",
        ];
        for (i, (rect, label)) in buttons.into_iter().zip(labels).enumerate() {
            let usable = match i {
                0 => !ended,
                1 => ready,
                _ => true,
            };
            if usable {
                let primary = i == 3 && ended;
                dialog_style::button(rect, label, 14., primary, false, mouse);
            } else {
                centered(
                    label,
                    rect.center().x,
                    rect.center().y + 5.,
                    14.,
                    rgb(palette().muted),
                );
            }
        }
        let band = Rect::new(view.x, view.bottom() - 48., view.w, 48.);
        draw_rectangle(band.x, band.y, band.w, band.h, rgb(palette().surface));
        let lines = crate::rules_help::wrap(line, band.w - 40., |text| art::text_width(text, 17.));
        let first = band.y + if lines.len() > 1 { 20. } else { 30. };
        for (i, line) in lines.iter().enumerate() {
            centered(line, band.center().x, first + 20. * i as f32, 17., ink);
        }
        false
    }
}

/// Neither board's cards may glide from where they lay on the other.
fn settle() {
    card_flight::with(|flights| flights.reset());
    run_clear::clear();
}

fn draw_show(show: &Show, look: Appearance, reduced: bool) {
    let staged = show.table.supermove_frame().is_some();
    let dealing = show.motion.active();
    card_flight::with(|flights| {
        if staged {
            flights.reset();
        }
        flights.set_back(look.visual.back);
        flights.begin(crate::ui_time::seconds(), !(staged || reduced || dealing));
    });
    render_generic(&show.table, false, None, look, show.motion);
    art::draw_flights(look.visual.face);
    let flying = card_flight::with(|flights| flights.active());
    if let Some(action) = show.action().filter(|_| !(staged || dealing || flying)) {
        draw_hint(&show.table.game, generic_layout(&show.table), None, action);
    }
}

fn button(band: Rect, index: usize) -> Rect {
    let left = band.x + band.w * 0.26;
    let width = (band.right() - 10. - left) / 5.;
    let height = 30.;
    Rect::new(
        left + width * index as f32,
        band.center().y - height / 2.,
        width - 6.,
        height,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo(id: &'static str) -> Demo {
        Demo::with_numbers(
            "Test".into(),
            move |seed| GenericTable::new(id, seed).ok(),
            Box::new(crate::deal_number::ScriptedDealNumbers::new(0..100_000)),
        )
        .expect("the game is registered")
    }

    fn show(demo: &mut Demo) -> &mut Show {
        while matches!(demo.stage, Stage::Choosing(_)) {
            demo.update(Press::default(), 0., true);
        }
        match &mut demo.stage {
            Stage::Showing(show) => show,
            Stage::Choosing(_) => unreachable!(),
        }
    }

    #[test]
    fn it_plays_by_itself_until_it_is_paused_or_stepped() {
        let mut demo = demo("yukon");
        let total = show(&mut demo).moves.len();
        assert!(total > 2);
        let wait = Pace::Normal.seconds();
        demo.update(Press::default(), wait, true);
        assert_eq!(show(&mut demo).next, 1);
        let step = Press {
            step: true,
            ..Press::default()
        };
        demo.update(step, 0., true);
        demo.update(Press::default(), 10. * wait, true);
        assert_eq!(show(&mut demo).next, 2);
        let toggle = Press {
            toggle: true,
            ..Press::default()
        };
        demo.update(toggle, wait, true);
        assert_eq!(show(&mut demo).next, 3);
    }

    #[test]
    fn the_end_says_how_it_went_and_a_new_deal_starts_over() {
        let mut demo = demo("golf-rush");
        let play = show(&mut demo);
        while play.action().is_some() {
            play.play();
        }
        let won = play.table.game.is_won();
        assert_eq!(play.line.contains("won"), won);
        assert_eq!(play.line.contains("stuck"), !won);
        assert_eq!(play.next, play.moves.len());
        let fresh = Press {
            fresh: true,
            ..Press::default()
        };
        demo.update(fresh, 0., true);
        assert_eq!(show(&mut demo).next, 0);
    }

    #[test]
    fn buttons_do_not_overlap() {
        let band = Rect::new(0., 0., 1000., 74.);
        for i in 0..5 {
            let here = button(band, i);
            assert!(band.contains(here.point()) && band.contains(here.point() + here.size()));
            assert!(i == 0 || !here.overlaps(&button(band, i - 1)));
        }
    }
}
