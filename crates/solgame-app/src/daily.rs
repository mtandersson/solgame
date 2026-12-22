//! A different reproducible patience each day, with a local calendar (#504).
//!
//! Everything is offline: the game and deal number come from the date alone, so
//! any day can be replayed later and two players see the same deal. The date is
//! the UTC calendar date, so it never depends on the time-zone setting.
//! Attempts are one line per started day in `daily.conf`; a win is read back
//! from the normal local history (the same patience and deal number, however
//! it was started), so nothing else is stored.
use crate::{
    appearance::{atomic_save, user_config},
    art::{centered, plate, rgb, words},
    dialog_style,
    palette::palette,
    variant::Variant,
};
use macroquad::prelude::*;
use solgame_app::history::Variant as HistoryVariant;
use std::path::Path;

/// Frozen list of patiences the daily challenge draws from, version 1.
/// Never reorder or edit it: that would change the game of every past day.
/// A later list must start from a cut-over day instead.
pub const POOL_V1: [&str; 16] = [
    "klondike-one",
    "klondike-three",
    "freecell",
    "spider-one",
    "spider-two",
    "pyramid",
    "golf",
    "yukon",
    "russian",
    "bakers",
    "eight-off",
    "seahaven-towers",
    "thoughtful",
    "whitehead",
    "easthaven",
    "spiderette",
];

/// A calendar day as days since 1970-01-01 (UTC).
pub type Day = i64;

pub fn today() -> Day {
    solgame_app::platform::wall_clock()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| (since.as_secs() / 86_400) as Day)
}

/// Proleptic Gregorian date of a day number.
pub fn civil(day: Day) -> (i64, u32, u32) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

pub fn from_civil(year: i64, month: u32, day: u32) -> Day {
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (i64::from(month) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Monday is 0.
pub fn weekday(day: Day) -> usize {
    (day + 3).rem_euclid(7) as usize
}

pub fn days_in_month(year: i64, month: u32) -> u32 {
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    (from_civil(ny, nm, 1) - from_civil(year, month, 1)) as u32
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// The patience and deal number for a day.
pub fn challenge(day: Day) -> (Variant, u64) {
    let key = POOL_V1[(mix(day as u64 ^ 0x5eed) % POOL_V1.len() as u64) as usize];
    let variant = Variant::from_favorite_key(key).expect("the daily pool lists real patiences");
    (variant, mix(day as u64) % 4_000_000_000)
}

/// What the calendar shows for a day.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    NotPlayed,
    Attempted,
    Won,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::NotPlayed => "not played yet",
            Self::Attempted => "started, not won yet",
            Self::Won => "won",
        }
    }
}

pub struct Record {
    attempted: Vec<Day>,
    wins: Vec<(HistoryVariant, u64)>,
}

impl Record {
    pub fn new(attempted: Vec<Day>, wins: Vec<(HistoryVariant, u64)>) -> Self {
        Self { attempted, wins }
    }

    pub fn status(&self, day: Day) -> Status {
        let (variant, seed) = challenge(day);
        if self
            .wins
            .iter()
            .any(|&(won, s)| won == variant.history_variant() && s == seed)
        {
            Status::Won
        } else if self.attempted.contains(&day) {
            Status::Attempted
        } else {
            Status::NotPlayed
        }
    }
}

const HEADER: &str = "solgame-daily-v1";
const MAX_DAYS: usize = 4_000;

pub fn load_attempts() -> Vec<Day> {
    user_config("daily.conf")
        .and_then(|path| read(&path).ok())
        .unwrap_or_default()
}

/// Note that `day` was started. Malformed files are left alone.
pub fn note_attempt(day: Day) {
    let Some(path) = user_config("daily.conf") else {
        return;
    };
    if let Err(error) = record(&path, day) {
        eprintln!("Could not record the daily patience: {error}");
    }
}

fn read(path: &Path) -> std::io::Result<Vec<Day>> {
    let invalid = || std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid daily file");
    let text = match solgame_app::files::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return Err(invalid());
    }
    lines
        .map(|line| line.parse().map_err(|_| invalid()))
        .collect()
}

fn record(path: &Path, day: Day) -> std::io::Result<()> {
    let mut days = read(path)?;
    if days.contains(&day) {
        return Ok(());
    }
    days.push(day);
    days.sort_unstable();
    let skip = days.len().saturating_sub(MAX_DAYS);
    let mut text = format!("{HEADER}\n");
    for day in &days[skip..] {
        text.push_str(&format!("{day}\n"));
    }
    if let Some(parent) = path.parent() {
        solgame_app::files::create_dir_all(parent)?;
    }
    atomic_save(path, text.as_bytes())
}

pub enum Outcome {
    Waiting,
    Close,
    /// Start this day's deal.
    Play(Day),
}

const PANEL: Rect = Rect::new(250., 90., 500., 510.);

/// The panel is centred in the window at its design size and shrinks to
/// fit a small one, with its own pointer mapping (#578).
fn frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::for_window(PANEL.size(), PANEL.h, PANEL.point())
}
const PREV: Rect = Rect::new(270., 144., 40., 30.);
const NEXT: Rect = Rect::new(690., 144., 40., 30.);
const GRID_X: f32 = 269.;
const GRID_Y: f32 = 214.;
const CELL_W: f32 = 66.;
const CELL_H: f32 = 40.;
const PLAY: Rect = Rect::new(270., 524., 170., 34.);
const CLOSE: Rect = Rect::new(560., 524., 170., 34.);

pub struct Daily {
    today: Day,
    selected: Day,
    record: Record,
}

impl Daily {
    pub fn new(today: Day, record: Record) -> Self {
        Self {
            today,
            selected: today,
            record,
        }
    }

    fn cell(index: usize) -> Rect {
        Rect::new(
            GRID_X + (index % 7) as f32 * CELL_W,
            GRID_Y + (index / 7) as f32 * CELL_H,
            CELL_W - 4.,
            CELL_H - 4.,
        )
    }

    /// The Monday that starts the grid showing the selected day's month.
    fn grid_start(&self) -> Day {
        let (year, month, _) = civil(self.selected);
        let first = from_civil(year, month, 1);
        first - weekday(first) as Day
    }

    fn move_to(&mut self, day: Day) {
        self.selected = day.clamp(0, self.today);
    }

    fn shift_month(&mut self, by: i64) {
        let (year, month, day) = civil(self.selected);
        let index = year * 12 + i64::from(month) - 1 + by;
        let (year, month) = (index.div_euclid(12), (index.rem_euclid(12) + 1) as u32);
        self.move_to(from_civil(year, month, day.min(days_in_month(year, month))));
    }

    pub fn input(&mut self, clicked: bool) -> Outcome {
        use KeyCode::*;
        let mouse = frame().cursor();
        let step = |key| is_key_pressed(key) as i64;
        if is_key_pressed(Escape) {
            return Outcome::Close;
        }
        self.move_to(self.selected + step(Right) - step(Left) + 7 * (step(Down) - step(Up)));
        self.shift_month(step(PageDown) - step(PageUp));
        if is_key_pressed(Home) {
            self.selected = self.today;
        }
        if is_key_pressed(Enter) {
            return Outcome::Play(self.selected);
        }
        if clicked {
            if PLAY.contains(mouse) {
                return Outcome::Play(self.selected);
            }
            if CLOSE.contains(mouse) || !PANEL.contains(mouse) {
                return Outcome::Close;
            }
            if PREV.contains(mouse) {
                self.shift_month(-1);
            } else if NEXT.contains(mouse) {
                self.shift_month(1);
            } else {
                let start = self.grid_start();
                let (_, month, _) = civil(self.selected);
                for index in 0..42 {
                    let day = start + index as Day;
                    if Self::cell(index).contains(mouse)
                        && civil(day).1 == month
                        && day <= self.today
                    {
                        self.selected = day;
                    }
                }
            }
        }
        Outcome::Waiting
    }

    pub fn draw(&self) {
        let frame = frame();
        let mouse = frame.cursor();
        frame.paint(|| self.paint(mouse, frame));
    }

    fn paint(&self, mouse: Vec2, frame: crate::viewport::ModalFrame) {
        let p = palette();
        frame.scrim(dialog_style::SCRIM);
        dialog_style::panel(PANEL);
        words("Daily patience", 270., 122., 24., rgb(p.ink));
        words(
            "The same deal for everyone, by UTC date",
            270.,
            140.,
            13.,
            rgb(p.muted),
        );
        let (year, month, _) = civil(self.selected);
        for (rect, arrow) in [(PREV, "<"), (NEXT, ">")] {
            plate(
                rect,
                4.,
                rgb(if rect.contains(mouse) {
                    p.selected
                } else {
                    p.bar
                }),
            );
            centered(arrow, rect.x + rect.w / 2., rect.y + 21., 18., rgb(p.ink));
        }
        centered(
            &format!("{} {year}", MONTHS[month as usize - 1]),
            500.,
            166.,
            18.,
            rgb(p.ink),
        );
        for (index, name) in WEEKDAYS.iter().enumerate() {
            centered(
                &name[..3],
                GRID_X + index as f32 * CELL_W + (CELL_W - 4.) / 2.,
                204.,
                13.,
                rgb(p.muted),
            );
        }
        let start = self.grid_start();
        for index in 0..42 {
            let day = start + index as Day;
            let (_, m, d) = civil(day);
            if m != month {
                continue;
            }
            let r = Self::cell(index);
            let future = day > self.today;
            let fill = if day == self.selected {
                p.selected
            } else {
                p.bar
            };
            plate(r, 4., rgb(fill));
            if day == self.today {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2., rgb(p.accent));
            }
            let ink = if future { p.muted } else { p.ink };
            words(&d.to_string(), r.x + 7., r.y + 17., 16., rgb(ink));
            match self.record.status(day) {
                Status::Won => {
                    draw_circle(r.x + r.w - 13., r.y + r.h - 12., 7., rgb(0x2e8b57));
                    centered("W", r.x + r.w - 13., r.y + r.h - 8., 11., WHITE);
                }
                Status::Attempted => {
                    draw_circle_lines(r.x + r.w - 13., r.y + r.h - 12., 6., 2., rgb(0xb7791f));
                }
                Status::NotPlayed => {}
            }
        }
        let (variant, seed) = challenge(self.selected);
        let (y, m, d) = civil(self.selected);
        words(
            &format!(
                "{}, {d} {} {y}",
                WEEKDAYS[weekday(self.selected)],
                MONTHS[m as usize - 1]
            ),
            270.,
            478.,
            16.,
            rgb(p.ink),
        );
        words(
            &format!(
                "{} · deal #{seed} · {}",
                variant.title(),
                self.record.status(self.selected).label()
            ),
            270.,
            498.,
            15.,
            rgb(p.accent),
        );
        words(
            &fit(variant.details(), 460., 13.),
            270.,
            516.,
            13.,
            rgb(p.muted),
        );
        dialog_style::button(PLAY, "Play this day", 18., true, false, mouse);
        dialog_style::button(CLOSE, "Close", 18., false, false, mouse);
        words(
            "Arrows: pick a day · PgUp/PgDn: month · Home: today · Enter: play",
            270.,
            583.,
            12.,
            rgb(p.muted),
        );
    }
}

/// `text` cut with an ellipsis so it fits `width` at `size`.
fn fit(text: &str, width: f32, size: f32) -> String {
    if crate::art::text_width(text, size) <= width {
        return text.to_string();
    }
    let mut cut: Vec<char> = text.chars().collect();
    while !cut.is_empty() {
        cut.pop();
        let line: String = cut.iter().collect::<String>() + "…";
        if crate::art::text_width(&line, size) <= width {
            return line;
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates_round_trip_and_match_known_days() {
        assert_eq!(from_civil(1970, 1, 1), 0);
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(from_civil(2000, 3, 1), 11_017);
        assert_eq!(civil(20_807), (2026, 12, 20));
        for day in (-800..60_000).step_by(37) {
            let (y, m, d) = civil(day);
            assert_eq!(from_civil(y, m, d), day);
        }
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2026, 12), 31);
    }

    #[test]
    fn weekdays_start_on_monday() {
        assert_eq!(WEEKDAYS[weekday(from_civil(2026, 12, 20))], "Sunday");
        assert_eq!(WEEKDAYS[weekday(from_civil(1970, 1, 1))], "Thursday");
        assert_eq!(WEEKDAYS[weekday(from_civil(2024, 2, 29))], "Thursday");
    }

    #[test]
    fn the_pool_lists_real_patiences_and_the_pick_is_frozen() {
        for key in POOL_V1 {
            assert!(Variant::from_favorite_key(key).is_some(), "{key}");
        }
        // Frozen values: if these change, past days would play something else.
        let day = from_civil(2026, 12, 20);
        let (variant, seed) = challenge(day);
        assert_eq!(challenge(day).1, seed);
        assert_eq!(
            (Some(variant), seed),
            (Variant::from_favorite_key(FROZEN_SAMPLE.0), FROZEN_SAMPLE.1)
        );
        let games: std::collections::HashSet<_> = (0..60)
            .map(|offset| challenge(day + offset).0.favorite_key())
            .collect();
        assert!(games.len() >= 8, "the daily games should vary: {games:?}");
    }

    const FROZEN_SAMPLE: (&str, u64) = ("klondike-three", 3_324_610_741);

    #[test]
    fn status_prefers_a_win_over_an_attempt() {
        let day = from_civil(2026, 12, 20);
        let (variant, seed) = challenge(day);
        let none = Record::new(vec![], vec![]);
        assert_eq!(none.status(day), Status::NotPlayed);
        let started = Record::new(vec![day], vec![]);
        assert_eq!(started.status(day), Status::Attempted);
        let won = Record::new(vec![day], vec![(variant.history_variant(), seed)]);
        assert_eq!(won.status(day), Status::Won);
        // The same game on another deal number is not that day's win.
        let other = Record::new(vec![], vec![(variant.history_variant(), seed + 1)]);
        assert_eq!(other.status(day), Status::NotPlayed);
    }

    #[test]
    fn attempts_persist_sorted_and_refuse_unknown_files() -> std::io::Result<()> {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("solgame-daily-{}-{nonce}", std::process::id()));
        let path = dir.join("daily.conf");
        let result = (|| {
            assert_eq!(read(&path)?, vec![]);
            record(&path, 20_000)?;
            record(&path, 19_000)?;
            record(&path, 20_000)?;
            assert_eq!(read(&path)?, vec![19_000, 20_000]);
            std::fs::write(&path, "not ours\n")?;
            assert!(record(&path, 5).is_err());
            assert_eq!(std::fs::read_to_string(&path)?, "not ours\n");
            Ok(())
        })();
        let _ = std::fs::remove_dir_all(&dir);
        result
    }

    #[test]
    fn selection_never_passes_today_and_months_follow() {
        let today = from_civil(2026, 12, 20);
        let mut daily = Daily::new(today, Record::new(vec![], vec![]));
        daily.move_to(today + 5);
        assert_eq!(daily.selected, today);
        daily.shift_month(1);
        assert_eq!(daily.selected, today);
        daily.shift_month(-1);
        assert_eq!(civil(daily.selected), (2026, 11, 20));
        daily.selected = from_civil(2026, 3, 31);
        daily.shift_month(-1);
        assert_eq!(civil(daily.selected), (2026, 2, 28));
        assert_eq!(weekday(daily.grid_start()), 0);
    }

    #[test]
    fn panel_and_buttons_fit_every_window_shape() {
        crate::viewport::assert_modal_fits(
            |client| crate::viewport::ModalFrame::at(client, PANEL.size(), PANEL.h, PANEL.point()),
            &[
                PANEL,
                PREV,
                NEXT,
                PLAY,
                CLOSE,
                Daily::cell(0),
                Daily::cell(41),
            ],
        );
    }

    #[test]
    fn grid_cells_stay_inside_the_panel() {
        for index in 0..42 {
            let r = Daily::cell(index);
            assert!(r.x >= PANEL.x && r.right() <= PANEL.right());
            assert!(r.y >= PANEL.y && r.bottom() <= PLAY.y);
        }
    }
}
