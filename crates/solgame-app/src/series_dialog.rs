//! Choose, make, follow and replay a series of games (#890).
use crate::screen_reader::scene;
use crate::toolkit::*;
use crate::{
    art::{plate, rgb, shortened, text_end, words},
    catalog::{self, Catalog, CatalogAction},
    deal_number::{from_source, random_deal, DealNumberSource, SystemDealNumbers},
    dialog_style,
    palette::palette,
    series::{self, How, Leg, Series, MAX_GAMES, MAX_SERIES},
    viewport::ModalFrame,
};
use solgame_app::{
    history::{History, Win},
    own_rules::MAX_NAME,
    spec_game::SpecGame,
};
use solgame_core::scoring::Mode as ScoringMode;

/// A deal to put on the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Play {
    pub game: SpecGame,
    pub seed: u64,
    /// The deal on the table was given up, so it need not be kept.
    pub given_up: bool,
    /// The scoring that belongs to the deal, if it was played before.
    pub scoring: Option<ScoringMode>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Open,
    Close,
    Play(Play),
}

const PANEL: Rect = Rect::new(170., 92., 660., 500.);
const FOOT: f32 = 546.;
const ROW: f32 = 27.;
const TOP: f32 = 196.;
const NAME: Rect = Rect::new(250., 142., 330., 30.);
const LESS: Rect = Rect::new(690., 142., 30., 30.);
const MORE: Rect = Rect::new(780., 142., 30., 30.);
/// What the numbers start with; two games are the fewest that make a series.
const GAMES: usize = 5;
const FEWEST: usize = 2;

fn frame() -> ModalFrame {
    ModalFrame::around(PANEL)
}

/// The first series on the page with `selected`: a restored backup can bring
/// more of them than fit.
const fn page(selected: usize) -> usize {
    selected / MAX_SERIES * MAX_SERIES
}

fn row(index: usize) -> Rect {
    Rect::new(190., TOP + ROW * index as f32, 620., ROW - 2.)
}

/// Foot buttons share the width; the main one stands to the right.
fn foot(index: usize, count: usize) -> Rect {
    let width = (620. - 10. * (count - 1) as f32) / count as f32;
    Rect::new(190. + (width + 10.) * index as f32, FOOT, width, 32.)
}

/// A series that is being put together.
struct Draft {
    name: String,
    games: Vec<SpecGame>,
    wanted: usize,
    selected: usize,
    /// Its current list is also what random games are drawn from.
    library: Box<Catalog>,
    browsing: bool,
}

enum Screen {
    List { selected: usize },
    Results { index: usize },
    Draft(Draft),
}

pub struct Dialog {
    screen: Screen,
    /// The deal on the table when the dialog opened, with its moves.
    table: Option<Win>,
    board: SpecGame,
    scoring: ScoringMode,
    history: std::io::Result<History>,
    /// What a second press will do, or what went wrong.
    notice: Option<&'static str>,
    armed: Option<Command>,
    given_up: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Main,
    New,
    Delete,
    Leave,
    Same,
    Fresh,
    Library,
    Draw,
    Back,
}

impl Command {
    fn key(self) -> &'static [KeyCode] {
        match self {
            Self::Main => &[KeyCode::Enter, KeyCode::KpEnter],
            Self::New => &[KeyCode::N],
            Self::Delete => &[KeyCode::Delete],
            Self::Leave => &[KeyCode::S],
            Self::Same => &[KeyCode::R],
            Self::Fresh => &[KeyCode::D],
            Self::Library => &[KeyCode::F2],
            Self::Draw => &[KeyCode::F6],
            Self::Back => &[KeyCode::Escape],
        }
    }
}

impl Dialog {
    /// `table` is the deal on the table, if it has been played.
    pub fn open(
        board: SpecGame,
        deal: solgame_app::history::Deal,
        table: Option<Win>,
        scoring: ScoringMode,
    ) -> Self {
        let screen = match series::find(deal) {
            Some((index, _)) => Screen::Results { index },
            None => Screen::List { selected: 0 },
        };
        Self {
            screen,
            table,
            board,
            scoring,
            history: History::for_user(),
            notice: None,
            armed: None,
            given_up: false,
        }
    }

    /// Ask for a second press before a deal in progress is lost.
    pub fn confirm(&mut self) -> bool {
        let sure = self.armed == Some(Command::Main) || !crate::appearance::confirm_abandon();
        if !sure {
            self.armed = Some(Command::Main);
            self.notice = Some("This replaces your unfinished deal of that game. Press again.");
        }
        sure
    }

    fn commands(&self) -> Vec<(Command, String, bool)> {
        let text = |command, label: &str| (command, label.to_owned(), true);
        match &self.screen {
            Screen::List { .. } => {
                let any = !series::list().is_empty();
                vec![
                    text(Command::Back, "Close (Esc)"),
                    (Command::Delete, "Delete (Del)".to_owned(), any),
                    text(Command::New, "New series (N)"),
                    (Command::Main, "Open (Enter)".to_owned(), any),
                ]
            }
            Screen::Results { index } => {
                let list = series::list();
                let Some(series) = list.get(*index) else {
                    return vec![text(Command::Back, "Back (Esc)")];
                };
                let mut commands = vec![text(Command::Back, "Back (Esc)")];
                if series.ended() > 0 {
                    commands.push(text(Command::Same, "Same deals (R)"));
                    commands.push(text(Command::Fresh, "New deals (D)"));
                }
                if let Some(next) = series.next() {
                    let leg = series.legs[next];
                    let started = self.table.is_some_and(|table| leg.is(table.deal));
                    let leave = if started { "Give up (S)" } else { "Skip (S)" };
                    commands.push(text(Command::Leave, leave));
                    let label = if started {
                        "Go on (Enter)".to_owned()
                    } else {
                        format!("Play {} (Enter)", next + 1)
                    };
                    commands.push((Command::Main, label, true));
                }
                commands
            }
            Screen::Draft(draft) => {
                let room = draft.games.len() < draft.wanted;
                vec![
                    text(Command::Back, "Back (Esc)"),
                    (Command::Library, "Library… (F2)".to_owned(), room),
                    (Command::Draw, "Random (F6)".to_owned(), room),
                    (
                        Command::Main,
                        "Start (Enter)".to_owned(),
                        draft.games.len() >= FEWEST,
                    ),
                ]
            }
        }
    }

    pub fn input(&mut self, click: bool) -> Outcome {
        if let Screen::Draft(draft) = &mut self.screen {
            if draft.browsing {
                draft.browse(click, &self.history);
                return Outcome::Open;
            }
            let typed = keys::typed();
            draft.type_text(&typed, is_key_pressed(KeyCode::Backspace));
        }
        let mouse = frame().cursor();
        let commands = self.commands();
        let count = commands.len();
        let chosen = commands
            .into_iter()
            .enumerate()
            .find_map(|(i, (command, _, enabled))| {
                let pressed = command.key().iter().any(|&key| is_key_pressed(key))
                    || click && foot(i, count).contains(mouse);
                (enabled && pressed).then_some(command)
            });
        if let Some(command) = chosen {
            return self.run(command);
        }
        let step = isize::from(is_key_pressed(KeyCode::Down) || mouse_wheel().1 < 0.)
            - isize::from(is_key_pressed(KeyCode::Up) || mouse_wheel().1 > 0.);
        let turn = isize::from(is_key_pressed(KeyCode::Right) || click && MORE.contains(mouse))
            - isize::from(is_key_pressed(KeyCode::Left) || click && LESS.contains(mouse));
        let mut clicked = click
            .then(|| (0..MAX_GAMES).find(|&i| row(i).contains(mouse)))
            .flatten();
        let moved = |clicked: Option<usize>, selected: &mut usize, count: usize| {
            let to = clicked
                .filter(|&row| row < count)
                .unwrap_or_else(|| selected.saturating_add_signed(step))
                .min(count.saturating_sub(1));
            std::mem::replace(selected, to) != to
        };
        let changed = match &mut self.screen {
            Screen::List { selected } => {
                clicked = clicked.map(|row| page(*selected) + row);
                let again = clicked == Some(*selected) && *selected < series::list().len();
                if again {
                    return self.run(Command::Main);
                }
                moved(clicked, selected, series::list().len())
            }
            Screen::Results { .. } => false,
            Screen::Draft(draft) => {
                draft.wanted = draft
                    .wanted
                    .saturating_add_signed(turn)
                    .clamp(FEWEST.max(draft.games.len()), MAX_GAMES);
                moved(clicked, &mut draft.selected, draft.games.len());
                if is_key_pressed(KeyCode::Delete) && draft.selected < draft.games.len() {
                    draft.games.remove(draft.selected);
                    draft.selected = draft.selected.min(draft.games.len().saturating_sub(1));
                }
                false
            }
        };
        if changed {
            self.disarm();
        }
        Outcome::Open
    }

    fn disarm(&mut self) {
        self.armed = None;
        self.notice = None;
    }

    /// Whether `command` was pressed a second time after `question` was shown.
    fn sure(&mut self, command: Command, question: &'static str) -> bool {
        let sure = self.armed == Some(command);
        self.disarm();
        if !sure {
            self.armed = Some(command);
            self.notice = Some(question);
        }
        sure
    }

    fn change(&mut self, edit: impl FnOnce(&mut Vec<Series>)) {
        if let Err(error) = series::change(edit) {
            eprintln!("Could not save the series: {error}");
            self.notice = Some("The series could not be saved.");
        }
    }

    fn run(&mut self, command: Command) -> Outcome {
        match (&mut self.screen, command) {
            (Screen::List { .. }, Command::Back) => return Outcome::Close,
            (Screen::List { selected }, Command::Main) => {
                let index = *selected;
                self.disarm();
                self.screen = Screen::Results { index };
            }
            (Screen::List { .. }, Command::New) => {
                self.disarm();
                if series::list().len() >= MAX_SERIES {
                    self.notice = Some("Ten series are kept. Delete one to make room.");
                } else {
                    keys::discard_typed();
                    self.screen = Screen::Draft(Draft::new(self.board, self.scoring));
                }
            }
            (Screen::List { selected }, Command::Delete) => {
                let index = *selected;
                if self.sure(
                    command,
                    "Delete this series? Your statistics stay. Press again.",
                ) {
                    self.change(|list| {
                        list.remove(index);
                    });
                    self.screen = Screen::List {
                        selected: index.min(series::list().len().saturating_sub(1)),
                    };
                }
            }
            (Screen::Results { index }, Command::Back) => {
                let selected = *index;
                self.disarm();
                self.screen = Screen::List { selected };
            }
            (Screen::Results { index }, Command::Main) => {
                let index = *index;
                let list = series::list();
                let next = list
                    .get(index)
                    .and_then(|series| Some(series.legs[series.next()?]));
                if let Some(leg) = next {
                    // The last played comes first.
                    self.change(|list| list[..=index].rotate_right(1));
                    self.screen = Screen::Results { index: 0 };
                    return Outcome::Play(Play {
                        game: leg.game,
                        seed: leg.seed,
                        given_up: self.given_up,
                        scoring: None,
                    });
                }
            }
            (Screen::Results { index }, Command::Leave) => {
                let index = *index;
                let table = self.table;
                let started = self
                    .commands()
                    .iter()
                    .any(|(_, label, _)| label == "Give up (S)");
                let question = if started {
                    "Give up this game? It counts as not won. Press again."
                } else {
                    "Skip this game? It counts as not won. Press again."
                };
                if self.sure(command, question) {
                    self.disarm();
                    self.given_up |= started;
                    self.change(|list| list[index].leave(table.as_ref()));
                }
            }
            (Screen::Results { index }, Command::Same | Command::Fresh) => {
                let index = *index;
                if self.sure(
                    command,
                    "Start over? The results above are cleared. Press again.",
                ) {
                    self.change(|list| {
                        list[index].restart(|seed| {
                            if command == Command::Same {
                                seed
                            } else {
                                random_deal(Some(seed))
                            }
                        });
                    });
                }
            }
            (Screen::Draft(_), Command::Back) => self.screen = Screen::List { selected: 0 },
            (Screen::Draft(draft), Command::Library) => {
                keys::discard_typed();
                draft.browsing = true;
            }
            (Screen::Draft(draft), Command::Draw) => draft.fill(solgame_app::platform::random),
            (Screen::Draft(draft), Command::Main) => {
                let made = draft.finish(&series::list());
                self.change(|list| list.insert(0, made));
                self.screen = Screen::Results { index: 0 };
                return self.run(Command::Main);
            }
            _ => {}
        }
        Outcome::Open
    }

    /// Whether closing the page now would lose typed text.
    #[cfg(target_arch = "wasm32")]
    pub fn unsaved(&self) -> bool {
        matches!(&self.screen, Screen::Draft(draft) if !draft.games.is_empty())
    }

    pub fn draw(&mut self) {
        if let Screen::Draft(draft) = &mut self.screen {
            if draft.browsing {
                let notice = draft.progress();
                draft.library.draw_with_notice(
                    catalog::Frame::new(vec2(screen_width(), screen_height())),
                    Vec2::from(mouse_position()),
                    Some(&notice),
                );
                return;
            }
        }
        frame().show(|mouse| {
            self.paint(mouse);
        });
    }

    fn paint(&self, mouse: Vec2) {
        let [ink, muted] = [palette().ink, palette().muted].map(rgb);
        dialog_style::panel(PANEL);
        let hint = match &self.screen {
            Screen::List { selected } => {
                paint_list(*selected, mouse);
                "Each series keeps its place until you come back to it."
            }
            Screen::Results { index } => {
                if let Some(series) = series::list().get(*index) {
                    paint_results(series);
                }
                "Every game also counts in the normal statistics."
            }
            Screen::Draft(draft) => {
                draft.paint(mouse);
                "Type a name    ← →: how many games    ↑ ↓ and Del: remove one"
            }
        };
        let (text, color) = match self.notice {
            Some(notice) => (notice, ink),
            None => (hint, muted),
        };
        words(text, 190., 530., 15., color);
        let commands = self.commands();
        let count = commands.len();
        for (i, (command, label, enabled)) in commands.into_iter().enumerate() {
            let r = foot(i, count);
            let main = command == Command::Main;
            if enabled {
                dialog_style::button(r, &label, 15., main, self.armed == Some(command), mouse);
            } else {
                plate(r, 4., rgb(palette().bar));
                crate::art::centered(&label, r.center().x, r.center().y + 5., 15., muted);
            }
        }
    }
}

fn title(text: &str, below: &str) {
    words(text, 190., 128., 26., rgb(palette().ink));
    words(below, 190., 160., 16., rgb(palette().muted));
}

fn clock(ms: u64) -> String {
    let seconds = ms / 1000;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn state(series: &Series) -> String {
    let (won, ended, games) = (series.won(), series.ended(), series.legs.len());
    match ended {
        0 => format!("{games} games, not started"),
        _ if ended == games => format!("Finished, {won} of {games} won"),
        _ => format!("{ended} of {games} done, {won} won"),
    }
}

fn paint_list(selected: usize, mouse: Vec2) {
    let list = series::list();
    let first = page(selected);
    let about = "Several games in a row with one combined result";
    if list.len() > MAX_SERIES {
        let last = list.len().min(first + MAX_SERIES);
        let shown = format!("{about} · {}–{last} of {}", first + 1, list.len());
        title("Series", &shown);
    } else {
        title("Series", about);
    }
    if list.is_empty() {
        let ink = rgb(palette().ink);
        words("No series yet. Press N to make one.", 190., 216., 18., ink);
    }
    for (i, series) in list.iter().enumerate().skip(first).take(MAX_SERIES) {
        let r = row(i - first);
        paint_row(r, i == selected, mouse);
        let ink = rgb(palette().ink);
        words(
            &shortened(&series.name, 17., 330.),
            r.x + 8.,
            r.y + 18.,
            17.,
            ink,
        );
        words(
            &state(series),
            r.x + 360.,
            r.y + 18.,
            16.,
            rgb(palette().muted),
        );
    }
}

fn paint_row(r: Rect, selected: bool, mouse: Vec2) {
    scene::row(r, selected);
    if selected || r.contains(mouse) {
        let color = if selected {
            palette().selected
        } else {
            palette().bar
        };
        plate(r, 4., rgb(color));
    }
}

/// Left edges of the columns, from the row's own left edge.
const COLUMNS: [f32; 5] = [8., 290., 390., 470., 550.];

fn paint_results(series: &Series) {
    title(&shortened(&series.name, 26., 600.), &state(series));
    let [ink, accent] = [palette().ink, palette().accent].map(rgb);
    let line = |y: f32, cells: [&str; 5], color: Color| {
        for (text, x) in cells.into_iter().zip(COLUMNS) {
            words(text, 190. + x, y, 16., color);
        }
    };
    line(
        TOP - 8.,
        ["Game", "Result", "Time", "Moves", "Points"],
        accent,
    );
    let next = series.next();
    for (i, leg) in series.legs.iter().enumerate() {
        let r = row(i);
        if next == Some(i) {
            plate(r, 4., rgb(palette().selected));
        }
        let game = format!("{}. {}", i + 1, leg.game.title());
        let game = shortened(&game, 16., 270.);
        let y = r.y + 18.;
        match leg.end {
            Some(end) if end.how == How::Skipped => {
                line(y, [&game, end.how.label(), "—", "—", "—"], ink);
            }
            Some(end) => line(
                y,
                [
                    &game,
                    end.how.label(),
                    &clock(end.elapsed_ms),
                    &end.moves.to_string(),
                    &end.points.to_string(),
                ],
                ink,
            ),
            None if next == Some(i) => line(y, [&game, "Next", "", "", ""], ink),
            None => line(y, [&game, "", "", "", ""], ink),
        }
    }
    let y = row(series.legs.len()).y + 6.;
    dialog_style::rule(190., y, 620.);
    let (time, moves, points) = series.total();
    line(
        y + 22.,
        [
            "Total",
            &format!("{} won", series.won()),
            &clock(time),
            &moves.to_string(),
            &points.to_string(),
        ],
        accent,
    );
}

impl Draft {
    fn new(board: SpecGame, scoring: ScoringMode) -> Self {
        let mut library = Box::new(Catalog::opening(board));
        library.pick_for_series(scoring);
        Self {
            name: String::new(),
            games: Vec::new(),
            wanted: GAMES,
            selected: 0,
            library,
            browsing: false,
        }
    }

    fn type_text(&mut self, typed: &str, backspace: bool) {
        if backspace {
            self.name.pop();
        }
        let room = MAX_NAME.saturating_sub(self.name.chars().count());
        self.name.extend(typed.chars().take(room));
    }

    fn browse(&mut self, click: bool, history: &std::io::Result<History>) {
        let frame = catalog::Frame::new(vec2(screen_width(), screen_height()));
        let cursor = Vec2::from(mouse_position());
        match self.library.input(frame, cursor, click, history) {
            CatalogAction::KeepOpen => {}
            CatalogAction::Close => self.browsing = false,
            CatalogAction::Replace(game) => {
                self.games.push(game);
                self.browsing = self.games.len() < self.wanted;
            }
        }
    }

    fn progress(&self) -> String {
        let last = self
            .games
            .last()
            .map_or_else(String::new, |game| format!("Added {}. ", game.title()));
        format!(
            "{last}{} of {} games chosen. Enter adds a game, Esc goes back.",
            self.games.len(),
            self.wanted
        )
    }

    /// Fill the empty places from the library's list, each game once as long
    /// as there are enough of them.
    fn fill(&mut self, mut random: impl FnMut() -> u64) {
        let listed = self.library.listed();
        while self.games.len() < self.wanted && !listed.is_empty() {
            let mut pool: Vec<_> = listed
                .iter()
                .filter(|game| !self.games.contains(game))
                .collect();
            if pool.is_empty() {
                pool = listed.iter().collect();
            }
            self.games
                .push(*pool[(random() % pool.len() as u64) as usize]);
        }
    }

    fn finish(&self, others: &[Series]) -> Series {
        self.finish_with(others, &SystemDealNumbers)
    }

    fn finish_with(&self, others: &[Series], numbers: &dyn DealNumberSource) -> Series {
        let mut name = solgame_app::own_rules::clean(&self.name);
        if name.is_empty() {
            name = (1..)
                .map(|number| format!("Series {number}"))
                .find(|name| others.iter().all(|other| other.name != *name))
                .expect("some number is free");
        }
        let legs = self
            .games
            .iter()
            .map(|game| Leg {
                game: *game,
                seed: from_source(numbers, None),
                end: None,
            })
            .collect();
        Series { name, legs }
    }

    fn paint(&self, mouse: Vec2) {
        let [ink, muted] = [palette().ink, palette().muted].map(rgb);
        words("New series", 190., 128., 26., ink);
        words("Name", 190., 163., 16., ink);
        plate(NAME, 4., rgb(palette().bar));
        let name = shortened(&self.name, 16., NAME.w - 24.);
        if self.name.is_empty() {
            words("Named by number", NAME.x + 14., NAME.y + 20., 16., muted);
        } else {
            words(&name, NAME.x + 10., NAME.y + 20., 16., ink);
        }
        let caret = NAME.x + 11. + text_end(&name, 16.);
        draw_line(caret, NAME.y + 6., caret, NAME.bottom() - 6., 1.5, ink);
        words("Games", 610., 163., 16., ink);
        for (r, sign) in [(LESS, "◀"), (MORE, "▶")] {
            dialog_style::button(r, sign, 15., false, false, mouse);
        }
        let count = self.wanted.to_string();
        crate::art::centered(&count, 750., 163., 18., ink);
        for i in 0..self.wanted {
            let r = row(i);
            let game = self.games.get(i);
            paint_row(r, i == self.selected && game.is_some(), mouse);
            let text = match game {
                Some(game) => format!("{}. {}", i + 1, game.title()),
                None => format!("{}.", i + 1),
            };
            let color = if game.is_some() { ink } else { muted };
            words(
                &shortened(&text, 16., 600.),
                r.x + 8.,
                r.y + 18.,
                16.,
                color,
            );
        }
        let pool = format!(
            "Random games come from the list shown in the library, now {} games.",
            self.library.listed().len()
        );
        words(&pool, 190., 508., 15., muted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controls_fit_and_do_not_overlap() {
        let mut parts = vec![NAME, LESS, MORE];
        parts.extend((0..MAX_GAMES).map(row));
        for count in 1..=5 {
            let mut all = parts.clone();
            all.extend((0..count).map(|i| foot(i, count)));
            for (i, part) in all.iter().enumerate() {
                assert!(PANEL.contains(part.point()) && PANEL.contains(part.point() + part.size()));
                assert!(all[..i].iter().all(|other| !part.overlaps(other)));
            }
        }
        // The total stands between the last game and the hint.
        assert!(row(MAX_GAMES).y + 28. < 530. - 15.);
    }

    #[test]
    fn random_games_fill_the_empty_places_once_each() {
        let mut draft = Draft::new(SpecGame::DRAW_ONE, ScoringMode::Standard);
        draft.games.push(SpecGame::DRAW_ONE);
        draft.wanted = MAX_GAMES;
        let mut count = 0;
        draft.fill(|| {
            count += 1;
            count * 3
        });
        assert_eq!(draft.games.len(), MAX_GAMES);
        assert_eq!(draft.games[0], SpecGame::DRAW_ONE);
        for (i, game) in draft.games.iter().enumerate() {
            assert!(!draft.games[..i].contains(game));
        }
        let numbers = crate::deal_number::ScriptedDealNumbers::new(0..MAX_GAMES as u64);
        let first = draft.finish_with(&[], &numbers);
        assert_eq!(first.name, "Series 1");
        assert_eq!(
            first.legs.iter().map(|leg| leg.seed).collect::<Vec<_>>(),
            (1..=MAX_GAMES as u64).collect::<Vec<_>>()
        );
        assert_eq!(draft.finish(&[first]).name, "Series 2");
        draft.type_text("Kväll", false);
        draft.type_text("!", true);
        assert_eq!(draft.finish(&[]).name, "Kväl!");
    }
}
