//! Several games in a row with one combined result.
//!
//! Every series keeps its own place, so one can wait while another is played.
//! They are lines in `series.conf`, one for each, with the last played first.
//! The normal history records the same games; a series only remembers how its
//! own deals ended.
use crate::appearance::{atomic_save, user_config};
use solgame_app::{
    history::{Deal, Win},
    own_rules::clean,
    spec_game::SpecGame,
};
use std::cell::RefCell;
use std::fmt::Write as _;
use std::io;

const FILE: &str = "series.conf";
const HEADER: &str = "solgame-series-v1";
/// How many games a series can have, and how many series are kept.
pub const MAX_GAMES: usize = 10;
pub const MAX_SERIES: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Won,
    /// Won after the hidden cards were shown, which gives no points.
    Helped,
    GivenUp,
    Skipped,
}

impl How {
    const ALL: [Self; 4] = [Self::Won, Self::Helped, Self::GivenUp, Self::Skipped];

    pub fn label(self) -> &'static str {
        match self {
            Self::Won => "Won",
            Self::Helped => "Won with help",
            Self::GivenUp => "Given up",
            Self::Skipped => "Skipped",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Self::Won => "won",
            Self::Helped => "helped",
            Self::GivenUp => "left",
            Self::Skipped => "skipped",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct End {
    pub how: How,
    pub elapsed_ms: u64,
    pub moves: u64,
    /// As counted in the overall score, so that different games can be added up.
    pub points: i64,
}

impl End {
    fn of(how: How, record: &Win) -> Self {
        let counts = record
            .score
            .filter(|score| how != How::Helped && score.ranks(how == How::Won));
        Self {
            how,
            elapsed_ms: record.elapsed_ms,
            moves: record.moves,
            points: counts.map_or(0, |score| score.overall()),
        }
    }

    const SKIPPED: Self = Self {
        how: How::Skipped,
        elapsed_ms: 0,
        moves: 0,
        points: 0,
    };
}

/// One game of a series.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leg {
    pub game: SpecGame,
    pub seed: u64,
    pub end: Option<End>,
}

impl Leg {
    pub fn is(&self, deal: Deal) -> bool {
        self.game == deal.variant && self.seed == deal.seed
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Series {
    pub name: String,
    pub legs: Vec<Leg>,
}

impl Series {
    /// The place of the game to play next. `None` once the series has ended.
    pub fn next(&self) -> Option<usize> {
        self.legs.iter().position(|leg| leg.end.is_none())
    }

    pub fn ended(&self) -> usize {
        self.legs.iter().filter(|leg| leg.end.is_some()).count()
    }

    pub fn won(&self) -> usize {
        let won = |leg: &&Leg| leg.end.is_some_and(|end| end.how == How::Won);
        self.legs.iter().filter(won).count()
    }

    /// Time, moves and points of all games so far.
    pub fn total(&self) -> (u64, u64, i64) {
        self.legs
            .iter()
            .filter_map(|leg| leg.end)
            .fold((0, 0, 0), |(time, moves, points), end| {
                (
                    time + end.elapsed_ms,
                    moves + end.moves,
                    points + end.points,
                )
            })
    }

    /// Note how the current game ended, if `record` is a deal of it.
    fn win(&mut self, record: &Win, helped: bool) -> bool {
        let Some(next) = self.next() else {
            return false;
        };
        let leg = &mut self.legs[next];
        let found = leg.is(record.deal);
        if found {
            let how = if helped { How::Helped } else { How::Won };
            leg.end = Some(End::of(how, record));
        }
        found
    }

    /// Go on without winning. `table` is the deal in play, with its moves.
    pub fn leave(&mut self, table: Option<&Win>) {
        if let Some(next) = self.next() {
            let leg = &mut self.legs[next];
            leg.end = Some(
                table
                    .filter(|record| leg.is(record.deal))
                    .map_or(End::SKIPPED, |record| End::of(How::GivenUp, record)),
            );
        }
    }

    pub fn restart(&mut self, mut deal: impl FnMut(u64) -> u64) {
        for leg in &mut self.legs {
            leg.seed = deal(leg.seed);
            leg.end = None;
        }
    }

    fn encode(&self) -> String {
        let mut line = self.name.replace('|', "/");
        for leg in &self.legs {
            write!(line, "|{} {}", leg.game.id(), leg.seed).expect("String write");
            if let Some(end) = leg.end {
                write!(
                    line,
                    " {} {} {} {}",
                    end.how.key(),
                    end.elapsed_ms,
                    end.moves,
                    end.points
                )
                .expect("String write");
            }
        }
        line
    }

    fn decode(line: &str) -> Option<Self> {
        let mut parts = line.split('|');
        let name = clean(parts.next()?);
        let legs = parts.map(decode_leg).collect::<Option<Vec<_>>>()?;
        (1..=MAX_GAMES)
            .contains(&legs.len())
            .then_some(Self { name, legs })
    }

    /// Whether these are the same games with the same deals.
    fn twin(&self, other: &Self) -> bool {
        let deals = |series: &Self| -> Vec<_> {
            series.legs.iter().map(|leg| (leg.game, leg.seed)).collect()
        };
        self.name == other.name && deals(self) == deals(other)
    }
}

fn decode_leg(text: &str) -> Option<Leg> {
    let mut words = text.split(' ');
    let game = SpecGame::from_id(words.next()?)?;
    let seed = words.next()?.parse().ok()?;
    let end = match words.next() {
        None => None,
        Some(key) => Some(End {
            how: How::ALL.into_iter().find(|how| how.key() == key)?,
            elapsed_ms: words.next()?.parse().ok()?,
            moves: words.next()?.parse().ok()?,
            points: words.next()?.parse().ok()?,
        }),
    };
    words.next().is_none().then_some(Leg { game, seed, end })
}

/// The series, and the lines that this build does not understand. They are
/// written back, since another build may.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Book {
    list: Vec<Series>,
    unknown: Vec<String>,
}

impl Book {
    fn decode(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if !matches!(lines.next(), None | Some(HEADER)) {
            return None;
        }
        let mut book = Self::default();
        for line in lines {
            let Some(series) = Series::decode(line) else {
                book.unknown.push(line.to_owned());
                continue;
            };
            // An imported backup may hold the same series at another place.
            match book.list.iter_mut().find(|known| known.twin(&series)) {
                Some(known) if known.ended() < series.ended() => *known = series,
                Some(_) => {}
                None => book.list.push(series),
            }
        }
        Some(book)
    }

    fn encode(&self) -> String {
        let mut text = format!("{HEADER}\n");
        let known = self.list.iter().map(Series::encode);
        for line in known.chain(self.unknown.iter().cloned()) {
            text.push_str(&line);
            text.push('\n');
        }
        text
    }
}

thread_local! {
    static BOOK: RefCell<Book> = RefCell::default();
}

/// Read the saved series when the app starts.
pub fn load() {
    let read = || {
        let text = solgame_app::files::read_to_string(user_config(FILE)?).ok()?;
        Book::decode(&text)
    };
    if let Some(book) = read() {
        BOOK.set(book);
    }
}

pub fn list() -> Vec<Series> {
    BOOK.with_borrow(|book| book.list.clone())
}

/// Change the list and save it. A file of another kind is left alone.
pub fn change(edit: impl FnOnce(&mut Vec<Series>)) -> io::Result<()> {
    BOOK.with_borrow_mut(|book| {
        edit(&mut book.list);
        let path = user_config(FILE).ok_or_else(|| io::Error::other("no config directory"))?;
        match solgame_app::files::read_to_string(&path) {
            Ok(text) if Book::decode(&text).is_none() => {
                return Err(io::Error::other("series.conf has an unknown format"));
            }
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        atomic_save(&path, book.encode().as_bytes())
    })
}

/// Note a win in the series whose turn it was, if any.
pub fn note_win(win: &Win, helped: bool) -> bool {
    let waiting = |series: &Series| {
        series
            .next()
            .is_some_and(|next| series.legs[next].is(win.deal))
    };
    if !BOOK.with_borrow(|book| book.list.iter().any(waiting)) {
        return false;
    }
    let mut noted = false;
    let saved = change(|list| noted = list.iter_mut().any(|series| series.win(win, helped)));
    if let Err(error) = saved {
        eprintln!("Could not save the series: {error}");
    }
    noted
}

/// Which series `deal` belongs to, and its place there.
pub fn find(deal: Deal) -> Option<(usize, usize)> {
    BOOK.with_borrow(|book| {
        book.list.iter().enumerate().find_map(|(index, series)| {
            let leg = series.legs.iter().position(|leg| leg.is(deal))?;
            Some((index, leg))
        })
    })
}

/// Where in a series the deal on the table is, for the status bar.
pub fn caption(deal: Deal) -> Option<String> {
    let (series, leg) = find(deal)?;
    let games = BOOK.with_borrow(|book| book.list[series].legs.len());
    Some(format!("Game {} of {games}", leg + 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_app::history::{Attempt, RecordedScore};

    fn leg(id: &str, seed: u64) -> Leg {
        Leg {
            game: SpecGame::from_id(id).unwrap(),
            seed,
            end: None,
        }
    }

    fn series() -> Series {
        Series {
            name: "Evening | three".into(),
            legs: vec![
                leg("klondike-draw1", 7),
                leg("freecell", 8),
                leg("spider-1suit", 9),
            ],
        }
    }

    fn table(leg: Leg) -> Attempt {
        Attempt::start(Deal {
            variant: leg.game,
            shuffle_version: 1,
            seed: leg.seed,
        })
    }

    #[test]
    fn games_are_taken_in_order_and_added_up() {
        let mut series = series();
        let mut first = table(series.legs[0]).won(50);
        first.score = Some(RecordedScore::Standard(120));
        // A deal that is not next does not count.
        assert!(!series.win(&table(series.legs[1]).won(3), false));
        assert!(series.win(&first, false));
        assert!(!series.win(&first, false), "a win counts once");
        let left = table(series.legs[1]).progress(12);
        series.leave(Some(&left));
        assert_eq!(series.next(), Some(2));
        // The deal on the table belongs to another game, so nothing was played.
        series.leave(Some(&left));
        assert_eq!(series.next(), None);
        let ends: Vec<_> = series.legs.iter().map(|leg| leg.end.unwrap().how).collect();
        assert_eq!(ends, [How::Won, How::GivenUp, How::Skipped]);
        assert_eq!((series.won(), series.ended()), (1, 3));
        let (_, moves, points) = series.total();
        assert_eq!((moves, points), (62, 120));
        series.restart(|seed| seed + 1);
        assert_eq!(series.next(), Some(0));
        assert_eq!(series.legs[0].seed, 8);
    }

    #[test]
    fn a_series_is_the_same_after_saving_and_unknown_lines_stay() {
        let mut played = series();
        played.win(&table(played.legs[0]).won(50), true);
        played.leave(None);
        let line = played.encode();
        let text = format!("{HEADER}\n{line}\nLater|unheard-of 4\n");
        let book = Book::decode(&text).unwrap();
        assert_eq!(book.encode(), text);
        assert_eq!(book.list[0].name, "Evening / three");
        assert_eq!(book.list[0].legs, played.legs);
        assert_eq!(book.unknown.len(), 1);
        // The copy that got further is the one that is kept.
        let start = series().encode();
        for lines in [[&start, &line], [&line, &start]] {
            let text = format!("{HEADER}\n{}\n{}\n", lines[0], lines[1]);
            assert_eq!(Book::decode(&text).unwrap().list, book.list);
        }
        assert_eq!(Book::decode("something else\n"), None);
        for damaged in [
            "Name",
            "Name|freecell",
            "Name|freecell 4 won 3",
            "Name|golf x",
        ] {
            assert_eq!(Series::decode(damaged), None, "{damaged}");
        }
    }

    #[test]
    fn series_are_loaded_changed_and_saved() -> io::Result<()> {
        let folder = crate::appearance::TestFolder::new("series");
        let file = folder.0.join(FILE);
        let restart = || {
            BOOK.take();
            load();
        };
        restart();
        assert_eq!(list(), []);
        change(|list| list.push(series()))?;
        let [first, second] = [0, 1].map(|leg| table(series().legs[leg]));
        assert_eq!(caption(second.deal()).as_deref(), Some("Game 2 of 3"));
        assert_eq!(find(table(leg("freecell", 9)).deal()), None);
        assert!(!note_win(&second.progress(4), false), "not its turn yet");
        let mut win = first;
        assert!(note_win(&win.won(50), false));
        restart();
        assert_eq!(list()[0].won(), 1);
        assert_eq!(find(second.deal()), Some((0, 1)));
        // A file from another build stays as it is.
        std::fs::write(&file, "solgame-series-v9\n")?;
        assert!(change(Vec::clear).is_err());
        assert_eq!(std::fs::read_to_string(&file)?, "solgame-series-v9\n");
        BOOK.take();
        Ok(())
    }
}
