//! Draw-one or draw-three Klondike. Every pile is stored bottom-to-top.
//!
//! The seed identifies a deal in shuffle version 1. Drawing takes one or
//! up to three cards from the stock (depending on the profile) or, if empty,
//! turns the entire waste over without
//! drawing the first card. Whitehead has no redeals. Reveals are automatic and
//! undo together with the move that caused them.

pub mod engine;
mod finish;
pub mod freecell;
mod games;
pub mod golf;
pub mod pyramid;
pub mod scoring;
pub mod spider;

use std::{array, fmt};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

impl Suit {
    pub const ALL: [Self; 4] = [Self::Clubs, Self::Diamonds, Self::Hearts, Self::Spades];
    pub fn is_red(self) -> bool {
        matches!(self, Self::Diamonds | Self::Hearts)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Rank {
    Ace = 1,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
}

impl Rank {
    pub const ALL: [Self; 13] = [
        Self::Ace,
        Self::Two,
        Self::Three,
        Self::Four,
        Self::Five,
        Self::Six,
        Self::Seven,
        Self::Eight,
        Self::Nine,
        Self::Ten,
        Self::Jack,
        Self::Queen,
        Self::King,
    ];
    pub const fn value(self) -> u8 {
        self as u8
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableauCard {
    pub card: Card,
    pub face_up: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Waste,
    Foundation(Suit),
    /// A face-up sequence, starting at its bottom card.
    Tableau {
        column: usize,
        index: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    Tableau(usize),
    Foundation(Suit),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Draw,
    Transfer { from: Source, to: Destination },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveError {
    Empty,
    InvalidColumn,
    InvalidIndex,
    FaceDown,
    BrokenSequence,
    SamePile,
    CannotBuild,
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "no card is available",
            Self::InvalidColumn => "tableau column is out of range",
            Self::InvalidIndex => "tableau card is out of range",
            Self::FaceDown => "cannot move a face-down card",
            Self::BrokenSequence => "cards do not form a movable sequence",
            Self::SamePile => "source and destination are the same",
            Self::CannotBuild => "cards do not fit the destination",
        })
    }
}
impl std::error::Error for MoveError {}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Board {
    stock: Vec<Card>,
    waste: Vec<Card>,
    foundations: [Vec<Card>; 4],
    tableau: [Vec<TableauCard>; 7],
}

/// Stock rules for Klondike. Both profiles allow unlimited waste recycling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawProfile {
    #[default]
    One,
    Three,
}

impl DrawProfile {
    const fn count(self) -> usize {
        match self {
            Self::One => 1,
            Self::Three => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KlondikeLayout {
    Classic,
    Thoughtful,
    Whitehead,
    Easthaven,
    Yukon,
    Russian,
}

impl KlondikeLayout {
    pub const fn has_stock(self) -> bool {
        !self.is_yukon_family()
    }

    pub(crate) const fn is_yukon_family(self) -> bool {
        matches!(self, Self::Yukon | Self::Russian)
    }

    pub(crate) const fn is_easthaven(self) -> bool {
        matches!(self, Self::Easthaven)
    }

    pub(crate) const fn is_whitehead(self) -> bool {
        matches!(self, Self::Whitehead)
    }
}

#[derive(Debug, Clone)]
struct History<T> {
    past: Vec<T>,
    future: Vec<T>,
}

// Saves reproduce the played line. Unplayed redo choices are session-local.
impl<T: PartialEq> PartialEq for History<T> {
    fn eq(&self, other: &Self) -> bool {
        self.past == other.past
    }
}
impl<T: Eq> Eq for History<T> {}
impl<T> History<T> {
    fn new() -> Self {
        Self {
            past: vec![],
            future: vec![],
        }
    }
    fn push(&mut self, before: T) {
        self.future.clear();
        self.past.push(before);
    }
    fn undo(&mut self, current: &mut T) -> bool {
        let Some(previous) = self.past.pop() else {
            return false;
        };
        self.future.push(std::mem::replace(current, previous));
        true
    }
    fn redo(&mut self, current: &mut T) -> bool {
        let Some(next) = self.future.pop() else {
            return false;
        };
        self.past.push(std::mem::replace(current, next));
        true
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    seed: u64,
    draw_profile: DrawProfile,
    layout: KlondikeLayout,
    board: Board,
    /// Full snapshots make undo atomic, including flips and stock recycling.
    history: crate::History<Board>,
}

/// SplitMix64 for deterministic deals (not for security applications).
pub(crate) struct DealRng(pub(crate) u64);
impl DealRng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }
    pub(crate) fn below(&mut self, n: u64) -> usize {
        let threshold = n.wrapping_neg() % n;
        loop {
            let v = self.next();
            if v >= threshold {
                return (v % n) as usize;
            }
        }
    }
}

impl Game {
    pub const SHUFFLE_VERSION: u8 = 1;
    pub const COLUMN_COUNT: usize = 7;

    pub fn new(seed: u64) -> Self {
        Self::with_draw_profile(seed, DrawProfile::One)
    }

    pub fn with_draw_profile(seed: u64, draw_profile: DrawProfile) -> Self {
        Self::deal(seed, draw_profile, KlondikeLayout::Classic)
    }

    /// The public Thoughtful profile: Draw Three, unlimited redeals, open tableau.
    pub fn thoughtful(seed: u64) -> Self {
        Self::deal(seed, DrawProfile::Three, KlondikeLayout::Thoughtful)
    }

    /// Whitehead opens the tableau with a single pass through the stock.
    pub fn whitehead(seed: u64) -> Self {
        Self::deal(seed, DrawProfile::One, KlondikeLayout::Whitehead)
    }

    /// Easthaven always starts with two covered and one exposed card per column.
    pub fn easthaven(seed: u64) -> Self {
        Self::deal(seed, DrawProfile::One, KlondikeLayout::Easthaven)
    }

    /// Yukon deals the entire deck into the tableau before play begins.
    pub fn yukon(seed: u64) -> Self {
        Self::deal(seed, DrawProfile::One, KlondikeLayout::Yukon)
    }

    /// Russian Solitaire shares Yukon's deal and moves exposed groups in any order.
    pub fn russian(seed: u64) -> Self {
        Self::deal(seed, DrawProfile::One, KlondikeLayout::Russian)
    }

    fn deal(seed: u64, draw_profile: DrawProfile, layout: KlondikeLayout) -> Self {
        let mut stock: Vec<_> = Suit::ALL
            .into_iter()
            .flat_map(|suit| Rank::ALL.map(|rank| Card { suit, rank }))
            .collect();
        let mut rng = DealRng(seed);
        for i in (1..stock.len()).rev() {
            let j = rng.below((i + 1) as u64);
            stock.swap(i, j);
        }
        let mut tableau: [Vec<TableauCard>; 7] = array::from_fn(|_| Vec::new());
        let heights: [u8; Self::COLUMN_COUNT] =
            array::from_fn(|column| layout.opening_height(column as u8));
        let max_height = heights.into_iter().max().expect("seven columns");
        for row in 0..max_height {
            for (pile, height) in tableau.iter_mut().zip(heights) {
                if row < height {
                    pile.push(TableauCard {
                        card: stock.pop().expect("52 cards cover the opening deal"),
                        face_up: height - row <= layout.opening_face_up_tail(),
                    });
                }
            }
        }
        Self {
            seed,
            draw_profile,
            layout,
            board: Board {
                stock,
                waste: Vec::new(),
                tableau,
                foundations: array::from_fn(|_| Vec::new()),
            },
            history: crate::History::new(),
        }
    }

    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub const fn draw_profile(&self) -> DrawProfile {
        self.draw_profile
    }
    pub const fn is_thoughtful(&self) -> bool {
        matches!(self.layout, KlondikeLayout::Thoughtful)
    }
    pub const fn is_whitehead(&self) -> bool {
        self.layout.is_whitehead()
    }
    pub const fn is_easthaven(&self) -> bool {
        self.layout.is_easthaven()
    }
    pub const fn has_stock(&self) -> bool {
        self.layout.has_stock()
    }
    pub const fn has_waste(&self) -> bool {
        self.layout.has_waste()
    }
    pub const fn layout(&self) -> KlondikeLayout {
        self.layout
    }

    pub fn stock_len(&self) -> usize {
        self.board.stock.len()
    }
    pub fn waste(&self) -> &[Card] {
        &self.board.waste
    }
    pub fn foundation(&self, suit: Suit) -> &[Card] {
        &self.board.foundations[suit as usize]
    }
    /// The cards in tableau column 0..7; returns an empty slice outside the board.
    pub fn column(&self, col: usize) -> &[TableauCard] {
        self.board
            .tableau
            .get(col)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
    pub fn move_count(&self) -> usize {
        self.history.past.len()
    }
    pub fn is_won(&self) -> bool {
        self.board.foundations.iter().all(|p| p.len() == 13)
    }

    /// One exposed card to its matching foundation, if legal. Never draws.
    pub fn foundation_move(&self, from: Source) -> Option<Move> {
        let card = match from {
            Source::Waste => self.waste().last()?,
            Source::Tableau { column, index } => {
                let pile = self.column(column);
                if index != pile.len().checked_sub(1)? || !pile[index].face_up {
                    return None;
                }
                &pile[index].card
            }
            Source::Foundation(_) => return None,
        };
        let mv = Move::Transfer {
            from,
            to: Destination::Foundation(card.suit),
        };
        self.can_apply(mv).then_some(mv)
    }

    /// Conservative Klondike assistance: both cards that could use this card
    /// as a tableau parent are already home. Consider visible tops only.
    pub fn safe_foundation_move(&self) -> Option<Move> {
        let sources = std::iter::once(Source::Waste).chain((0..7).filter_map(|column| {
            Some(Source::Tableau {
                column,
                index: self.column(column).len().checked_sub(1)?,
            })
        }));
        sources
            .filter_map(|src| self.foundation_move(src))
            .find(|mv| {
                let Move::Transfer {
                    to: Destination::Foundation(suit),
                    ..
                } = *mv
                else {
                    unreachable!()
                };
                // Destination currently has rank r-1 (legal move). An ace requires zero.
                let needed = self.foundation(suit).len();
                Suit::ALL
                    .into_iter()
                    .filter(|s| (s.is_red() == suit.is_red()) == self.is_whitehead())
                    .all(|s| self.foundation(s).len() >= needed)
            })
    }

    /// Whether a tableau suffix can be picked up, before considering its destination.
    pub fn is_movable_run(&self, column: usize, index: usize) -> bool {
        self.column(column).get(index..).is_some_and(|run| {
            !run.is_empty() && run.iter().all(|card| card.face_up) && self.run_fits(run)
        })
    }

    fn run_fits(&self, run: &[TableauCard]) -> bool {
        run.windows(2)
            .all(|cards| self.layout.run().holds(cards[1].card, cards[0].card))
    }

    fn validate(&self, mv: Move) -> Result<(), MoveError> {
        use MoveError as E;
        let Move::Transfer { from, to } = mv else {
            return if !self.has_stock() {
                Err(E::Empty)
            } else if self.is_easthaven() {
                engine::klondike::EASTHAVEN_ROW_WIDTH
                    .count(self.stock_len(), Self::COLUMN_COUNT)
                    .map(|_| ())
                    .ok_or(E::Empty)
            } else if self.stock_len() == 0 && (self.is_whitehead() || self.waste().is_empty()) {
                Err(E::Empty)
            } else {
                Ok(())
            };
        };
        let (base, count) = match from {
            Source::Waste => (*self.waste().last().ok_or(E::Empty)?, 1),
            Source::Foundation(_) if self.is_whitehead() => return Err(E::CannotBuild),
            Source::Foundation(s) => (*self.foundation(s).last().ok_or(E::Empty)?, 1),
            Source::Tableau { column, index } => {
                let col = self.board.tableau.get(column).ok_or(E::InvalidColumn)?;
                let run = col.get(index..).ok_or(E::InvalidIndex)?;
                let first = run.first().ok_or(E::InvalidIndex)?;
                if run.iter().any(|c| !c.face_up) {
                    return Err(E::FaceDown);
                }
                if !self.run_fits(run) {
                    return Err(E::BrokenSequence);
                }
                (first.card, run.len())
            }
        };
        match to {
            Destination::Tableau(i) => {
                let pile = self.board.tableau.get(i).ok_or(E::InvalidColumn)?;
                if matches!(from,Source::Tableau{column,..} if column == i) {
                    return Err(E::SamePile);
                }
                let fits = match pile.last() {
                    None => match self.layout.vacancy() {
                        engine::EmptyAccepts::Any => true,
                        engine::EmptyAccepts::Rank(rank) => base.rank == rank,
                        engine::EmptyAccepts::None
                        | engine::EmptyAccepts::FoundationBase
                        | engine::EmptyAccepts::SharedFoundationBase
                        | engine::EmptyAccepts::InitialFoundationBase => false,
                    },
                    Some(c) => c.face_up && self.layout.onto().holds(base, c.card),
                };
                if !fits {
                    return Err(E::CannotBuild);
                }
            }
            Destination::Foundation(s) => {
                if matches!(from,Source::Foundation(src) if s == src) {
                    return Err(E::SamePile);
                }
                if count != 1
                    || base.suit != s
                    || base.rank.value() as usize != self.foundation(s).len() + 1
                {
                    return Err(E::CannotBuild);
                }
            }
        }
        Ok(())
    }

    pub fn can_apply(&self, mv: Move) -> bool {
        self.validate(mv).is_ok()
    }

    pub fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        self.validate(mv)?;

        self.history.push(self.board.clone());
        let b = &mut self.board;
        match mv {
            Move::Draw if self.layout.is_easthaven() => {
                let count = engine::klondike::EASTHAVEN_ROW_WIDTH
                    .count(b.stock.len(), Self::COLUMN_COUNT)
                    .expect("validated row");
                for column in b.tableau.iter_mut().take(count) {
                    column.push(TableauCard {
                        card: b.stock.pop().expect("validated stock card"),
                        face_up: true,
                    });
                }
            }
            Move::Draw => {
                if b.stock.is_empty() {
                    b.stock.extend(b.waste.drain(..).rev());
                } else {
                    for _ in 0..b.stock.len().min(self.draw_profile.count()) {
                        b.waste.push(b.stock.pop().expect("bounded by stock size"));
                    }
                }
            }
            Move::Transfer { from, to } => {
                let moved: Vec<Card> = match from {
                    Source::Waste => vec![b.waste.pop().expect("validated waste")],
                    Source::Foundation(s) => vec![b.foundations[s as usize]
                        .pop()
                        .expect("validated foundation")],
                    Source::Tableau { column, index } => {
                        let pile = &mut b.tableau[column];
                        let moved = pile.drain(index..).map(|c| c.card).collect();
                        if let Some(c) = pile.last_mut() {
                            c.face_up = true;
                        }
                        moved
                    }
                };
                match to {
                    Destination::Tableau(i) => {
                        b.tableau[i].extend(moved.into_iter().map(|card| TableauCard {
                            card,
                            face_up: true,
                        }))
                    }
                    Destination::Foundation(s) => b.foundations[s as usize].extend(moved),
                }
            }
        }
        Ok(())
    }

    /// Restore the previous board. A rejected move never consumes an undo step.
    pub fn undo(&mut self) -> bool {
        self.history.undo(&mut self.board)
    }
    pub fn has_legal_move(&self) -> bool {
        if self.is_won() {
            return false;
        }
        if self.can_apply(Move::Draw) {
            return true;
        }
        self.has_transfer()
    }
    fn has_transfer(&self) -> bool {
        let columns = 0..self.board.tableau.len();
        let mut sources = std::iter::once(Source::Waste)
            .chain(Suit::ALL.into_iter().map(Source::Foundation))
            .chain(columns.clone().flat_map(|column| {
                (0..self.column(column).len())
                    .rev()
                    .map(move |index| Source::Tableau { column, index })
            }));
        sources.any(|from| {
            self.foundation_move(from).is_some()
                || columns.clone().any(|i| {
                    self.can_apply(Move::Transfer {
                        from,
                        to: Destination::Tableau(i),
                    })
                })
        })
    }
    /// Only a complete unproductive cycle is a dead end. The current
    /// partial pass may expose different cards than the next full pass.
    pub fn is_stuck(&self) -> bool {
        if self.is_won() {
            return false;
        }
        if self.is_easthaven() || self.is_whitehead() || !self.can_apply(Move::Draw) {
            return !self.has_legal_move();
        }
        if self.has_transfer() {
            return false;
        }
        let mut probe = Self {
            seed: self.seed,
            layout: self.layout,
            draw_profile: self.draw_profile,
            board: self.board.clone(),
            history: History::new(),
        };
        let mut recycled = false;
        loop {
            if probe.stock_len() == 0 {
                if recycled {
                    return true;
                }
                recycled = true;
            }
            if probe.apply(Move::Draw).is_err() {
                return false;
            }
            if probe.foundation_move(Source::Waste).is_some()
                || (0..Self::COLUMN_COUNT).any(|i| {
                    probe.can_apply(Move::Transfer {
                        from: Source::Waste,
                        to: Destination::Tableau(i),
                    })
                })
            {
                return false;
            }
        }
    }
    pub fn can_redo(&self) -> bool {
        !self.history.future.is_empty()
    }
    pub fn redo(&mut self) -> bool {
        self.history.redo(&mut self.board)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Rank::*;
    use Suit::*;

    fn blank() -> Game {
        Game {
            seed: 0,
            draw_profile: DrawProfile::One,
            layout: KlondikeLayout::Classic,
            history: crate::History::new(),
            board: Board {
                stock: vec![],
                waste: vec![],
                foundations: Default::default(),
                tableau: Default::default(),
            },
        }
    }
    #[test]
    fn stock_cycle_checks_next_full_pass_without_mutation() {
        let mut game = blank();
        game.draw_profile = DrawProfile::Three;
        game.board.waste = vec![
            card(Clubs, Ten),
            card(Spades, Seven),
            card(Hearts, Ace),
            card(Clubs, Five),
        ];
        game.board.stock = vec![card(Spades, Nine)];
        let original = game.clone();
        assert!(!game.is_stuck());
        assert_eq!(game, original);
        game.board.waste[2] = card(Hearts, Four);
        assert!(game.is_stuck());
        assert_eq!(game.move_count(), 0);
    }
    #[test]
    fn draw_three_uses_waste_top_and_undoes_batch() {
        let mut game = blank();
        game.draw_profile = DrawProfile::Three;
        let first = card(Spades, Ace);
        let last = card(Hearts, Ace);
        game.board.stock = vec![last, card(Clubs, Ten), first];
        let before = game.clone();
        game.apply(Move::Draw).unwrap();
        assert_eq!(game.waste().last(), Some(&last));
        let transfer = |suit| Move::Transfer {
            from: Source::Waste,
            to: Destination::Foundation(suit),
        };
        assert!(!game.can_apply(transfer(Spades)));
        game.apply(transfer(Hearts)).unwrap();
        assert_eq!(game.waste().last(), Some(&card(Clubs, Ten)));
        assert!(game.undo());
        assert!(game.undo());
        assert_eq!(game, before);
    }

    #[test]
    fn draw_three_handles_short_stock_and_recycles_separately() {
        for size in [1, 2] {
            let mut game = blank();
            game.draw_profile = DrawProfile::Three;
            game.board.stock = vec![card(Hearts, Ace), card(Clubs, Ten)][..size].to_vec();
            let oldest = card(Diamonds, Ace);
            game.board.waste.push(oldest);
            let before = game.clone();
            game.apply(Move::Draw).unwrap();
            let mut expected = vec![oldest];
            expected.extend(before.board.stock.iter().rev());
            assert_eq!(game.waste(), expected);
            let after_draw = game.clone();
            game.apply(Move::Draw).unwrap();
            assert!(game.waste().is_empty());
            assert_eq!(game.stock_len(), size + 1);
            game.apply(Move::Draw).unwrap();
            assert_eq!(game.waste(), expected);
            assert!(game.undo());
            assert!(game.undo());
            assert_eq!(game, after_draw);
            assert!(game.undo());
            assert_eq!(game, before);
        }
    }

    #[test]
    fn draw_profile_does_not_change_seeded_deals() {
        let one = Game::new(42);
        let three = Game::with_draw_profile(42, DrawProfile::Three);
        assert_eq!(one.draw_profile(), DrawProfile::One);
        assert_eq!(three.draw_profile(), DrawProfile::Three);
        assert_eq!(one.board, three.board);
    }

    fn card(suit: Suit, rank: Rank) -> Card {
        Card { suit, rank }
    }
    fn up(s: Suit, r: Rank) -> TableauCard {
        TableauCard {
            card: card(s, r),
            face_up: true,
        }
    }
    fn tr(from: Source, to: Destination) -> Move {
        Move::Transfer { from, to }
    }
    fn src(column: usize, index: usize) -> Source {
        Source::Tableau { column, index }
    }
    #[test]
    fn auto_only_uses_safe_exposed_cards() {
        let mut g = blank();
        g.board.waste.push(card(Hearts, Three));
        g.board.foundations[Hearts as usize] = vec![card(Hearts, Ace), card(Hearts, Two)];
        assert!(g.foundation_move(Source::Waste).is_some());
        assert_eq!(g.safe_foundation_move(), None);
        for suit in [Clubs, Spades] {
            g.board.foundations[suit as usize] = vec![card(suit, Ace), card(suit, Two)];
        }
        assert_eq!(g.safe_foundation_move(), g.foundation_move(Source::Waste));
        g.board.waste.clear();
        g.board.stock.push(card(Diamonds, Ace));
        g.board.tableau[0].push(TableauCard {
            card: card(Diamonds, Ace),
            face_up: false,
        });
        assert_eq!(g.safe_foundation_move(), None);
    }

    #[test]
    fn seeded_deal_has_valid_shape_and_all_cards() {
        use std::collections::HashSet;
        for seed in [0, 1, 42, 99, u64::MAX] {
            let g = Game::new(seed);
            assert_eq!(g, Game::new(seed));
            assert_ne!(g.board, Game::new(seed.wrapping_add(1)).board);
            assert_eq!(g.seed(), seed);
            assert_eq!(g.stock_len(), 24);
            let mut cards: HashSet<_> = g.board.stock.iter().copied().collect();
            for c in 0..7 {
                let col = g.column(c);
                assert_eq!(col.len(), c + 1);
                for (i, t) in col.iter().enumerate() {
                    assert_eq!(t.face_up, i == c);
                    assert!(cards.insert(t.card));
                }
            }
            assert_eq!(cards.len(), 52);
        }
    }

    #[test]
    fn seed_42_is_a_stable_deal() {
        let mut g = Game::new(42);
        let tops = (0..7)
            .map(|i| g.column(i).last().unwrap().card)
            .collect::<Vec<_>>();
        assert_eq!(
            tops,
            vec![
                card(Clubs, Ten),
                card(Diamonds, Jack),
                card(Spades, Nine),
                card(Spades, Six),
                card(Diamonds, Three),
                card(Spades, King),
                card(Diamonds, Four)
            ]
        );
        g.apply(Move::Draw).unwrap();
        assert_eq!(g.waste(), [card(Clubs, Eight)]);
    }

    #[test]
    fn stock_recycles_in_order_and_can_be_completely_undone() {
        let mut g = Game::new(13);
        let original = g.clone();
        let mut order = vec![];
        for _ in 0..24 {
            g.apply(Move::Draw).unwrap();
            order.push(*g.waste().last().unwrap());
        }
        assert_eq!(g.stock_len(), 0);
        let exhausted = g.clone();
        g.apply(Move::Draw).unwrap();
        assert_eq!(g.stock_len(), 24);
        assert!(g.waste().is_empty());
        assert!(g.undo());
        assert_eq!(g, exhausted);
        g.apply(Move::Draw).unwrap();
        for card in order {
            g.apply(Move::Draw).unwrap();
            assert_eq!(g.waste().last(), Some(&card));
        }
        assert_eq!(g.move_count(), 49);
        while g.undo() {}
        assert_eq!(g, original);
        assert!(!g.undo());
    }

    #[test]
    fn transfer_and_reveal_are_a_single_undo_step() {
        let mut g = blank();
        g.board.tableau[0] = vec![
            TableauCard {
                card: card(Hearts, Two),
                face_up: false,
            },
            up(Diamonds, Six),
            up(Clubs, Five),
        ];
        g.board.tableau[1] = vec![up(Spades, Seven)];
        let original = g.clone();
        let mv = tr(src(0, 1), Destination::Tableau(1));
        assert!(g.can_apply(mv));
        g.apply(mv).unwrap();
        assert_eq!(g.column(0), [up(Hearts, Two)]);
        assert_eq!(
            g.column(1),
            [up(Spades, Seven), up(Diamonds, Six), up(Clubs, Five)]
        );
        assert!(g.undo());
        assert_eq!(g, original);
    }

    #[test]
    fn illegal_transfers_do_not_mutate_or_consume_history() {
        let mut g = blank();
        g.board.tableau[0] = vec![
            TableauCard {
                card: card(Hearts, Three),
                face_up: false,
            },
            up(Spades, Two),
            up(Clubs, Ace),
        ];
        g.board.tableau[1] = vec![up(Spades, Two)];
        g.board.waste.push(card(Spades, Queen));
        let original = g.clone();
        for mv in [
            tr(src(0, 0), Destination::Tableau(1)),
            tr(src(0, 1), Destination::Tableau(1)),
            tr(src(0, 2), Destination::Tableau(1)),
            tr(src(0, 2), Destination::Tableau(0)),
            tr(src(0, 10), Destination::Tableau(1)),
            tr(src(100, 0), Destination::Tableau(1)),
            tr(Source::Waste, Destination::Tableau(9)),
            tr(Source::Waste, Destination::Tableau(2)),
            tr(src(0, 2), Destination::Foundation(Hearts)),
            tr(Source::Waste, Destination::Foundation(Spades)),
            tr(Source::Foundation(Spades), Destination::Tableau(0)),
        ] {
            assert!(!g.can_apply(mv), "{mv:?}");
            assert!(g.apply(mv).is_err());
            assert_eq!(g, original);
        }
    }

    #[test]
    fn only_a_king_or_king_led_run_can_fill_an_empty_column() {
        let mut g = blank();
        g.board.tableau[0] = vec![up(Hearts, King), up(Spades, Queen)];
        assert!(!g.can_apply(tr(src(0, 1), Destination::Tableau(1))));
        g.apply(tr(src(0, 0), Destination::Tableau(1))).unwrap();
        assert_eq!(g.column(1), [up(Hearts, King), up(Spades, Queen)]);
        assert!(g.column(0).is_empty());
    }

    #[test]
    fn foundations_take_one_card_in_order_and_allow_legal_return() {
        let mut g = blank();
        g.board.waste = vec![card(Hearts, Two), card(Hearts, Ace)];
        g.board.tableau[0] = vec![up(Clubs, Three)];
        let mv = tr(Source::Waste, Destination::Foundation(Hearts));
        g.apply(mv).unwrap();
        g.apply(mv).unwrap();
        g.apply(tr(Source::Foundation(Hearts), Destination::Tableau(0)))
            .unwrap();
        assert_eq!(g.foundation(Hearts), [card(Hearts, Ace)]);
        assert_eq!(g.column(0), [up(Clubs, Three), up(Hearts, Two)]);
        assert_eq!(g.apply(Move::Draw), Err(MoveError::Empty));
    }

    #[test]
    fn scripted_full_game_and_undo_reports_win_correctly() {
        let mut g = blank();
        // An artificial but complete stock arranged for a deterministic winning path.
        for suit in Suit::ALL.into_iter().rev() {
            for rank in Rank::ALL.into_iter().rev() {
                g.board.stock.push(card(suit, rank));
            }
        }
        let initial = g.clone();
        for suit in Suit::ALL {
            for rank in Rank::ALL {
                assert!(!g.is_won());
                g.apply(Move::Draw).unwrap();
                assert_eq!(g.waste().last(), Some(&card(suit, rank)));
                g.apply(tr(Source::Waste, Destination::Foundation(suit)))
                    .unwrap();
            }
        }
        assert!(g.is_won());
        assert!(g.undo());
        assert!(!g.is_won());
        while g.undo() {}
        assert_eq!(g, initial);
    }
}
