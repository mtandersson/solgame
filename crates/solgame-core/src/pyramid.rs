//! Pyramid pairing, distinct from ordered stock/tableau building games.
//! See the rules profile in docs/pyramid-rules.md.

use crate::{Card, DealRng, Rank, Suit};
use std::fmt;

pub const ROWS: usize = 7;
pub const CELLS: usize = ROWS * (ROWS + 1) / 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Profile {
    #[default]
    SinglePass,
}

/// An immutable pyramid location, indexed left-to-right from the apex.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position(usize);

impl Position {
    /// Stable row-major position within the 28-card layout.
    pub const fn from_index(index: usize) -> Option<Self> {
        if index < CELLS {
            Some(Self(index))
        } else {
            None
        }
    }

    pub const fn index(self) -> usize {
        self.0
    }

    pub fn new(row: usize, column: usize) -> Option<Self> {
        (row < ROWS && column <= row).then(|| Self(row * (row + 1) / 2 + column))
    }

    fn children(self) -> Option<(Self, Self)> {
        let row = (0..ROWS).rfind(|row| row * (row + 1) / 2 <= self.0)?;
        let column = self.0 - row * (row + 1) / 2;
        Some((Self::new(row + 1, column)?, Self::new(row + 1, column + 1)?))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Pyramid(Position),
    Waste,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Draw,
    RemoveKing(Source),
    RemovePair(Source, Source),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveError {
    Won,
    EmptyStock,
    Unavailable,
    SameSource,
    NotThirteen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    InProgress,
    Won,
    Stuck,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pyramid: [Option<Card>; CELLS],
    pub stock_count: usize,
    pub waste_top: Option<Card>,
    pub waste_count: usize,
    pub removed_count: usize,
}

impl View {
    /// A view assembled from an external position, such as the shared engine's.
    pub fn new(
        pyramid: [Option<Card>; CELLS],
        stock_count: usize,
        waste_top: Option<Card>,
        waste_count: usize,
        removed_count: usize,
    ) -> Self {
        Self {
            pyramid,
            stock_count,
            waste_top,
            waste_count,
            removed_count,
        }
    }

    /// Covered pyramid cards are face up in this profile, but unplayable.
    pub fn card(&self, position: Position) -> Option<Card> {
        self.pyramid[position.0]
    }

    pub fn is_exposed(&self, position: Position) -> bool {
        self.card(position).is_some()
            && position
                .children()
                .is_none_or(|(left, right)| self.card(left).is_none() && self.card(right).is_none())
    }

    fn available(&self, source: Source) -> Option<Card> {
        match source {
            Source::Pyramid(pos) if self.is_exposed(pos) => self.card(pos),
            Source::Pyramid(_) => None,
            Source::Waste => self.waste_top,
        }
    }

    fn sources(&self) -> impl Iterator<Item = (Source, Card)> + '_ {
        (0..CELLS)
            .map(|index| Source::Pyramid(Position(index)))
            .chain(std::iter::once(Source::Waste))
            .filter_map(|source| self.available(source).map(|card| (source, card)))
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Board {
    pyramid: [Option<Card>; CELLS],
    stock: Vec<Card>,
    waste: Vec<Card>,
    removed: Vec<Card>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Game {
    seed: u64,
    profile: Profile,
    board: Board,
    history: crate::History<Board>,
}

// Do not accidentally include the stock or buried waste cards in logs.
impl fmt::Debug for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pyramid")
            .field("profile", &self.profile)
            .field("view", &self.view())
            .field("move_count", &self.move_count())
            .finish()
    }
}

impl Game {
    pub const SHUFFLE_VERSION: u8 = 1;

    pub fn new(seed: u64, profile: Profile) -> Self {
        let mut stock: Vec<_> = Suit::ALL
            .into_iter()
            .flat_map(|suit| Rank::ALL.map(|rank| Card { suit, rank }))
            .collect();
        let mut rng = DealRng(seed);
        for i in (1..stock.len()).rev() {
            stock.swap(i, rng.below((i + 1) as u64));
        }
        let pyramid = std::array::from_fn(|_| stock.pop());
        Self {
            seed,
            profile,
            board: Board {
                pyramid,
                stock,
                waste: Vec::new(),
                removed: Vec::new(),
            },
            history: crate::History::new(),
        }
    }

    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub const fn profile(&self) -> Profile {
        self.profile
    }
    pub fn move_count(&self) -> usize {
        self.history.past.len()
    }

    pub fn view(&self) -> View {
        View {
            pyramid: self.board.pyramid,
            stock_count: self.board.stock.len(),
            waste_top: self.board.waste.last().copied(),
            waste_count: self.board.waste.len(),
            removed_count: self.board.removed.len(),
        }
    }

    fn is_won(&self) -> bool {
        self.board.pyramid.iter().all(Option::is_none)
    }

    pub fn outcome(&self) -> Outcome {
        if self.is_won() {
            Outcome::Won
        } else if self.legal_actions().is_empty() {
            Outcome::Stuck
        } else {
            Outcome::InProgress
        }
    }

    pub fn legal_actions(&self) -> Vec<Action> {
        if self.is_won() {
            return Vec::new();
        }
        let mut legal = Vec::new();
        let view = self.view();
        match self.profile {
            Profile::SinglePass if view.stock_count != 0 => legal.push(Action::Draw),
            Profile::SinglePass => {}
        }
        let sources: Vec<_> = view.sources().collect();
        for (index, &(source, card)) in sources.iter().enumerate() {
            if card.rank == Rank::King {
                legal.push(Action::RemoveKing(source));
            }
            for &(other, second) in &sources[index + 1..] {
                if card.rank.value() + second.rank.value() == 13 {
                    legal.push(Action::RemovePair(source, other));
                }
            }
        }
        legal
    }

    pub fn apply(&mut self, action: Action) -> Result<(), MoveError> {
        if self.is_won() {
            return Err(MoveError::Won);
        }
        let view = self.view();
        let available = |source| view.available(source).ok_or(MoveError::Unavailable);
        match action {
            Action::Draw if view.stock_count == 0 => return Err(MoveError::EmptyStock),
            Action::Draw => {}
            Action::RemoveKing(source) => {
                if available(source)?.rank != Rank::King {
                    return Err(MoveError::NotThirteen);
                }
            }
            Action::RemovePair(first, second) => {
                if first == second {
                    return Err(MoveError::SameSource);
                }
                if available(first)?.rank.value() + available(second)?.rank.value() != 13 {
                    return Err(MoveError::NotThirteen);
                }
            }
        }

        self.history.push(self.board.clone());
        match action {
            Action::Draw => self
                .board
                .waste
                .push(self.board.stock.pop().expect("nonempty stock")),
            Action::RemoveKing(source) => self.remove(source),
            Action::RemovePair(first, second) => {
                self.remove(first);
                self.remove(second);
            }
        }
        Ok(())
    }

    fn remove(&mut self, source: Source) {
        let card = match source {
            Source::Pyramid(pos) => self.board.pyramid[pos.0].take(),
            Source::Waste => self.board.waste.pop(),
        };
        self.board
            .removed
            .push(card.expect("validated distinct sources"));
    }

    pub fn undo(&mut self) -> bool {
        self.history.undo(&mut self.board)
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
    use std::collections::HashSet;

    fn at(row: usize, column: usize) -> Source {
        Source::Pyramid(Position::new(row, column).unwrap())
    }

    fn put(game: &mut Game, source: Source, rank: Rank) {
        let Source::Pyramid(pos) = source else {
            panic!("pyramid only")
        };
        game.board.pyramid[pos.0] = Some(Card {
            suit: Suit::Clubs,
            rank,
        });
    }

    fn blank() -> Game {
        let mut game = Game::new(1, Profile::SinglePass);
        game.board.pyramid.fill(None);
        game.board.stock.clear();
        game
    }

    fn conserves_deck(game: &Game) {
        let cards: Vec<_> = game
            .board
            .pyramid
            .iter()
            .flatten()
            .chain(&game.board.stock)
            .chain(&game.board.waste)
            .chain(&game.board.removed)
            .collect();
        assert_eq!(cards.len(), 52);
        assert_eq!(cards.into_iter().collect::<HashSet<_>>().len(), 52);
    }

    #[test]
    fn seeded_deal_is_deterministic_with_seven_initially_exposed_cards() {
        let game = Game::new(42, Profile::SinglePass);
        assert_eq!(game, Game::new(42, Profile::SinglePass));
        assert_ne!(game, Game::new(43, Profile::SinglePass));
        let v = game.view();
        assert_eq!(v.pyramid.iter().flatten().count(), 28);
        assert_eq!((0..CELLS).filter(|&i| v.is_exposed(Position(i))).count(), 7);
        assert_eq!(v.stock_count, 24);
        assert!(v.waste_top.is_none());
        assert!(Position::new(usize::MAX, usize::MAX).is_none());
        conserves_deck(&game);
    }

    #[test]
    fn pairs_must_be_exposed_and_remove_atomically_with_undo() {
        let mut game = blank();
        let king = at(0, 0);
        let right = at(1, 1);
        let left = at(1, 0);
        put(&mut game, king, Rank::King);
        put(&mut game, left, Rank::Six);
        put(&mut game, right, Rank::Seven);
        let initial = game.clone();
        assert_eq!(
            game.apply(Action::RemoveKing(king)),
            Err(MoveError::Unavailable)
        );
        assert_eq!(
            game.apply(Action::RemovePair(left, left)),
            Err(MoveError::SameSource)
        );
        assert_eq!(
            game.apply(Action::RemoveKing(left)),
            Err(MoveError::NotThirteen)
        );
        assert_eq!(game, initial);
        assert!(game
            .legal_actions()
            .contains(&Action::RemovePair(left, right)));
        game.apply(Action::RemovePair(right, left)).unwrap();
        assert_eq!(game.legal_actions(), vec![Action::RemoveKing(king)]);
        game.apply(Action::RemoveKing(king)).unwrap();
        assert_eq!(game.outcome(), Outcome::Won);
        assert_eq!(game.apply(Action::Draw), Err(MoveError::Won));
        assert!(game.undo());
        assert!(game.undo());
        assert_eq!(game, initial);
    }

    #[test]
    fn waste_top_play_can_reveal_older_waste_but_stock_never_recycles() {
        let mut game = blank();
        put(&mut game, at(0, 0), Rank::Queen);
        game.board.stock = vec![
            Card {
                suit: Suit::Spades,
                rank: Rank::Ace,
            },
            Card {
                suit: Suit::Hearts,
                rank: Rank::King,
            },
        ];
        game.apply(Action::Draw).unwrap();
        game.apply(Action::Draw).unwrap();
        assert_eq!(game.view().waste_top.unwrap().rank, Rank::Ace);
        assert_eq!(
            game.apply(Action::RemoveKing(Source::Waste)),
            Err(MoveError::NotThirteen)
        );
        assert_eq!(game.apply(Action::Draw), Err(MoveError::EmptyStock));
        assert_eq!(game.outcome(), Outcome::InProgress);
        game.apply(Action::RemovePair(Source::Waste, at(0, 0)))
            .unwrap();
        assert_eq!(game.outcome(), Outcome::Won);
        assert_eq!(game.view().waste_top.unwrap().rank, Rank::King);
        assert!(game.undo());
        assert_eq!(game.view().waste_top.unwrap().rank, Rank::Ace);
    }

    #[test]
    fn exhausting_stock_with_no_matching_source_is_stuck_not_a_win() {
        let mut game = blank();
        put(&mut game, at(0, 0), Rank::Five);
        assert_eq!(game.outcome(), Outcome::Stuck);
        assert!(game.legal_actions().is_empty());
    }

    #[test]
    fn legal_seeded_trajectories_conserve_all_cards_and_rewind() {
        for seed in 0..32 {
            let initial = Game::new(seed, Profile::SinglePass);
            let mut game = initial.clone();
            for _ in 0..52 {
                let legal = game.legal_actions();
                let Some(&action) = legal.last() else { break };
                game.apply(action).unwrap();
                conserves_deck(&game);
            }
            assert_ne!(game.outcome(), Outcome::InProgress);
            while game.undo() {
                conserves_deck(&game);
            }
            assert_eq!(game, initial);
        }
    }
}
