//! One- and two-suit Spider. Piles are bottom-to-top. Placement uses rank;
//! moving a sequence and collecting king-to-ace both require one suit.
//! Empty columns accept any legal run. Dealing requires all ten columns occupied.

use crate::{Card, DealRng, Rank, Suit};
use std::array;

pub const COLUMN_COUNT: usize = 10;
const RUN_LENGTH: usize = Rank::ALL.len();
const RUN_COUNT: u8 = 8;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Profile {
    #[default]
    OneSuit,
    TwoSuit,
}

impl Profile {
    fn suits(self) -> [Suit; RUN_COUNT as usize] {
        match self {
            Self::OneSuit => [Suit::Spades; RUN_COUNT as usize],
            Self::TwoSuit => [
                Suit::Hearts,
                Suit::Hearts,
                Suit::Hearts,
                Suit::Hearts,
                Suit::Spades,
                Suit::Spades,
                Suit::Spades,
                Suit::Spades,
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableauCard {
    pub rank: Rank,
    pub suit: Suit,
    pub face_up: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Move {
        from: usize,
        index: usize,
        to: usize,
    },
    DealRow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveError {
    Won,
    InvalidColumn,
    SameColumn,
    InvalidRun,
    RankMismatch,
    EmptyStock,
    EmptyColumn,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Board {
    tableau: [Vec<TableauCard>; COLUMN_COUNT],
    stock: Vec<Card>,
    completed: u8,
}

#[derive(Debug, Clone)]
pub struct Game {
    seed: u64,
    profile: Profile,
    board: Board,
    history: crate::History<Board>,
}

fn descends(lower: Rank, upper: Rank) -> bool {
    lower.value() == upper.value() + 1
}

fn is_run(cards: &[TableauCard]) -> bool {
    !cards.is_empty()
        && cards.iter().all(|card| card.face_up)
        && cards
            .windows(2)
            .all(|pair| pair[0].suit == pair[1].suit && descends(pair[0].rank, pair[1].rank))
}

impl Game {
    pub const SHUFFLE_VERSION: u8 = 1;

    /// Original Spider deal: the single suit is spades.
    pub fn new(seed: u64) -> Self {
        Self::with_profile(seed, Profile::OneSuit)
    }

    pub fn with_profile(seed: u64, profile: Profile) -> Self {
        let mut stock: Vec<_> = profile
            .suits()
            .into_iter()
            .flat_map(|suit| Rank::ALL.map(|rank| Card { suit, rank }))
            .collect();
        let mut rng = DealRng(seed);
        for i in (1..stock.len()).rev() {
            let j = rng.below((i + 1) as u64);
            stock.swap(i, j);
        }
        let mut tableau: [Vec<_>; COLUMN_COUNT] = array::from_fn(|_| Vec::new());
        for row in 0..6 {
            for (col, pile) in tableau.iter_mut().enumerate() {
                let height = if col < 4 { 6 } else { 5 };
                if row < height {
                    let Card { rank, suit } = stock.pop().expect("stock covers opening deal");
                    pile.push(TableauCard {
                        rank,
                        suit,
                        face_up: row + 1 == height,
                    });
                }
            }
        }
        Self {
            seed,
            profile,
            board: Board {
                tableau,
                stock,
                completed: 0,
            },
            history: crate::History::new(),
        }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub const fn profile(&self) -> Profile {
        self.profile
    }

    pub fn columns(&self) -> &[Vec<TableauCard>; COLUMN_COUNT] {
        &self.board.tableau
    }

    pub fn stock_len(&self) -> usize {
        self.board.stock.len()
    }

    pub fn completed_runs(&self) -> u8 {
        self.board.completed
    }

    pub fn is_won(&self) -> bool {
        self.completed_runs() == RUN_COUNT
    }

    pub fn can_undo(&self) -> bool {
        !self.history.past.is_empty()
    }

    pub fn validate(&self, action: Action) -> Result<(), MoveError> {
        if self.is_won() {
            return Err(MoveError::Won);
        }
        match action {
            Action::DealRow => {
                if self.board.stock.is_empty() {
                    return Err(MoveError::EmptyStock);
                }
                if self.columns().iter().any(Vec::is_empty) {
                    return Err(MoveError::EmptyColumn);
                }
            }
            Action::Move { from, index, to } => {
                let source = self.columns().get(from).ok_or(MoveError::InvalidColumn)?;
                let dest = self.columns().get(to).ok_or(MoveError::InvalidColumn)?;
                if from == to {
                    return Err(MoveError::SameColumn);
                }
                let run = source
                    .get(index..)
                    .filter(|run| is_run(run))
                    .ok_or(MoveError::InvalidRun)?;
                if dest
                    .last()
                    .is_some_and(|card| !descends(card.rank, run[0].rank))
                {
                    return Err(MoveError::RankMismatch);
                }
            }
        }
        Ok(())
    }

    pub fn legal_actions(&self) -> impl Iterator<Item = Action> + '_ {
        std::iter::once(Action::DealRow)
            .chain(self.columns().iter().enumerate().flat_map(|(from, pile)| {
                (0..pile.len()).flat_map(move |index| {
                    (0..COLUMN_COUNT).map(move |to| Action::Move { from, index, to })
                })
            }))
            .filter(|&action| self.validate(action).is_ok())
    }

    /// Moving/dealing, exposure, and collection are one undo transaction.
    pub fn apply(&mut self, action: Action) -> Result<(), MoveError> {
        self.validate(action)?;

        self.history.push(self.board.clone());
        match action {
            Action::DealRow => {
                for pile in &mut self.board.tableau {
                    let Card { rank, suit } =
                        self.board.stock.pop().expect("stock holds full rows");
                    pile.push(TableauCard {
                        rank,
                        suit,
                        face_up: true,
                    });
                }
            }
            Action::Move { from, index, to } => {
                let run = self.board.tableau[from].split_off(index);
                self.board.tableau[to].extend(run);
            }
        }
        for pile in &mut self.board.tableau {
            loop {
                if let Some(top) = pile.last_mut() {
                    top.face_up = true;
                }
                let Some(start) = pile.len().checked_sub(RUN_LENGTH) else {
                    break;
                };
                if !is_run(&pile[start..]) {
                    break;
                }
                pile.truncate(start);
                self.board.completed += 1;
            }
        }
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        self.history.undo(&mut self.board)
    }
    pub fn is_stuck(&self) -> bool {
        !self.is_won() && self.legal_actions().next().is_none()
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

    fn assert_invariants(game: &Game) {
        let mut counts = [game.completed_runs(); RUN_LENGTH];
        for card in &game.board.stock {
            counts[usize::from(card.rank.value() - 1)] += 1;
        }
        for pile in game.columns() {
            for card in pile {
                counts[usize::from(card.rank.value() - 1)] += 1;
            }
            assert!(pile.last().is_none_or(|card| card.face_up));
            assert!(pile.windows(2).all(|p| !p[0].face_up || p[1].face_up));
            assert!(!pile
                .len()
                .checked_sub(RUN_LENGTH)
                .is_some_and(|i| is_run(&pile[i..])));
        }
        assert_eq!(counts, [RUN_COUNT; RUN_LENGTH]);
        assert_eq!(game.stock_len() % COLUMN_COUNT, 0);
    }

    fn up(rank: Rank) -> TableauCard {
        TableauCard {
            rank,
            suit: Suit::Spades,
            face_up: true,
        }
    }

    #[test]
    fn one_suit_v1_seed_42_matches_the_published_rank_trace() {
        let one = Game::new(42);
        assert_eq!(one.profile(), Profile::OneSuit);
        assert_eq!(one.board, Game::with_profile(42, Profile::OneSuit).board);
        let mut deal = Vec::new();
        for row in 0..6 {
            for pile in one.columns() {
                if let Some(card) = pile.get(row) {
                    assert_eq!(card.suit, Suit::Spades);
                    deal.push(card.rank);
                }
            }
        }
        deal.extend(one.board.stock.iter().rev().map(|card| {
            assert_eq!(card.suit, Suit::Spades);
            card.rank
        }));
        let ranks: Vec<_> = deal
            .into_iter()
            .map(|rank| b"A23456789TJQK"[rank.value() as usize - 1])
            .collect();
        assert_eq!(&ranks[..], b"T776Q4KA8QQ3A9647AT6TJ9K7645AJ2258K5T3293864J5QAK926472K22K7K3T83J2T73Q9J68J4459AT39KJ75QAQ8J38548TA596Q");
    }

    #[test]
    fn two_suit_deals_four_of_each_rank_and_preserves_suits_on_stock_and_undo() {
        let mut game = Game::with_profile(42, Profile::TwoSuit);
        assert_eq!(game.profile(), Profile::TwoSuit);
        let initial = game.board.clone();
        assert_eq!(initial, Game::with_profile(42, Profile::TwoSuit).board);
        assert_ne!(initial, Game::new(42).board);
        assert_ne!(initial, Game::with_profile(43, Profile::TwoSuit).board);
        for suit in [Suit::Hearts, Suit::Spades] {
            for rank in Rank::ALL {
                let stock = initial
                    .stock
                    .iter()
                    .filter(|card| card.suit == suit && card.rank == rank)
                    .count();
                let tableau = initial
                    .tableau
                    .iter()
                    .flatten()
                    .filter(|card| card.suit == suit && card.rank == rank)
                    .count();
                assert_eq!(stock + tableau, 4);
            }
        }
        let one = Game::new(42);
        assert!(game.columns().iter().zip(one.columns()).all(|(two, one)| {
            two.iter()
                .map(|c| (c.rank, c.face_up))
                .eq(one.iter().map(|c| (c.rank, c.face_up)))
        }));
        game.apply(Action::DealRow).unwrap();
        for (index, pile) in game.columns().iter().enumerate() {
            let card = initial.stock[49 - index];
            assert_eq!(
                pile.last(),
                Some(&TableauCard {
                    rank: card.rank,
                    suit: card.suit,
                    face_up: true
                })
            );
        }
        assert_invariants(&game);
        assert!(game.undo());
        assert_eq!(game.board, initial);
    }

    #[test]
    fn mixed_placement_can_neither_move_as_a_run_nor_collect() {
        let mut game = Game::with_profile(42, Profile::TwoSuit);
        let hearts = |rank| TableauCard {
            rank,
            suit: Suit::Hearts,
            face_up: true,
        };
        let mut tableau: [Vec<_>; COLUMN_COUNT] = array::from_fn(|_| Vec::new());
        tableau[0] = Rank::ALL[1..].iter().rev().copied().map(hearts).collect();
        tableau[1].push(up(Rank::Ace));
        tableau[2].push(hearts(Rank::Ace));
        game.board = Board {
            tableau,
            stock: Vec::new(),
            completed: 0,
        };
        let mixed = Action::Move {
            from: 1,
            index: 0,
            to: 0,
        };
        assert!(game.legal_actions().any(|a| a == mixed));
        game.apply(mixed).unwrap();
        assert_eq!(game.completed_runs(), 0);
        assert_eq!(game.columns()[0].len(), RUN_LENGTH);
        let before_invalid = game.board.clone();
        let immovable = Action::Move {
            from: 0,
            index: 0,
            to: 3,
        };
        assert!(!game.legal_actions().any(|a| a == immovable));
        assert_eq!(game.apply(immovable), Err(MoveError::InvalidRun));
        assert_eq!(game.board, before_invalid);
        game.apply(Action::Move {
            from: 0,
            index: 12,
            to: 1,
        })
        .unwrap();
        let before_gather = game.board.clone();
        game.apply(Action::Move {
            from: 0,
            index: 0,
            to: 3,
        })
        .unwrap(); // same-suit sequence
        game.apply(Action::Move {
            from: 2,
            index: 0,
            to: 3,
        })
        .unwrap(); // completes hearts K-A
        assert_eq!(game.completed_runs(), 1);
        assert!(game.columns()[3].is_empty());
        assert!(game.undo());
        assert!(game.undo());
        assert_eq!(game.board, before_gather);
    }

    #[test]
    fn seeded_deal_schedule_and_stock_rows_replay() {
        let mut game = Game::new(42);
        let initial = game.board.clone();
        assert_eq!(initial, Game::new(42).board);
        assert_ne!(initial, Game::new(43).board);
        assert_eq!(game.stock_len(), 50);
        assert_eq!(
            game.columns().each_ref().map(Vec::len),
            [6, 6, 6, 6, 5, 5, 5, 5, 5, 5]
        );
        for pile in game.columns() {
            assert_eq!(pile.iter().filter(|c| c.face_up).count(), 1);
        }
        for row in 0..5 {
            game.apply(Action::DealRow).unwrap();
            assert_eq!(game.stock_len(), 40 - row * 10);
            for (column, pile) in game.columns().iter().enumerate() {
                assert_eq!(
                    pile.last().unwrap().rank,
                    initial.stock[49 - row * 10 - column].rank
                );
            }
            assert_invariants(&game);
        }
        let last = game.board.clone();
        assert_eq!(game.apply(Action::DealRow), Err(MoveError::EmptyStock));
        assert_eq!(game.board, last);
        for _ in 0..5 {
            assert!(game.undo());
        }
        assert!(!game.undo());
        assert_eq!(game.board, initial);
    }

    #[test]
    fn invalid_actions_are_atomic_and_omitted_from_legal_actions() {
        let mut game = Game::new(42);
        let initial = game.board.clone();
        let hidden = Action::Move {
            from: 0,
            index: 0,
            to: 1,
        };
        assert_eq!(game.apply(hidden), Err(MoveError::InvalidRun));
        assert!(!game.legal_actions().any(|a| a == hidden));
        assert!(!game.can_undo());
        assert_eq!(game.board, initial);
        // Transfer one whole face-up pile into an empty slot, leaving an empty column.
        game.board.tableau.swap(0, 1);
        let displaced = std::mem::take(&mut game.board.tableau[0]);
        game.board.tableau[1].extend(displaced.into_iter().map(|mut card| {
            card.face_up = true;
            card
        }));
        let board = game.board.clone();
        assert_eq!(game.apply(Action::DealRow), Err(MoveError::EmptyColumn));
        assert_eq!(game.board, board);
        assert!(!game.can_undo());
    }

    #[test]
    fn collects_eighth_run_and_undo_reinstates_it_atomically() {
        let mut game = Game::new(1);
        let mut tableau: [Vec<_>; COLUMN_COUNT] = array::from_fn(|_| Vec::new());
        tableau[3] = Rank::ALL[1..].iter().rev().copied().map(up).collect();
        tableau[4].push(up(Rank::Ace));
        game.board = Board {
            tableau,
            stock: Vec::new(),
            completed: 7,
        };
        let before = game.board.clone();
        assert_invariants(&game);
        let finish = Action::Move {
            from: 4,
            index: 0,
            to: 3,
        };
        assert!(game.legal_actions().any(|a| a == finish));
        game.apply(finish).unwrap();
        assert!(game.is_won());
        assert_eq!(game.legal_actions().count(), 0);
        assert!(game.columns().iter().all(Vec::is_empty));
        assert_invariants(&game);
        assert!(game.undo());
        assert_eq!(game.board, before);
        assert!(!game.is_won());
        assert!(game.redo());
        assert!(game.is_won());
        assert!(game.undo());
        game.apply(finish).unwrap();
        assert!(game.is_won());
    }

    #[test]
    fn collection_reveals_next_card_and_moves_complete_suffix() {
        let mut game = Game::new(1);
        let mut tableau: [Vec<_>; COLUMN_COUNT] = array::from_fn(|_| Vec::new());
        tableau[0] = Rank::ALL[..2].iter().rev().copied().map(up).collect();
        tableau[1].push(TableauCard {
            rank: Rank::Jack,
            suit: Suit::Spades,
            face_up: false,
        });
        tableau[1].extend(Rank::ALL[2..].iter().rev().copied().map(up));
        game.board = Board {
            tableau,
            stock: Vec::new(),
            completed: 0,
        };
        let before = game.board.clone();
        game.apply(Action::Move {
            from: 0,
            index: 0,
            to: 1,
        })
        .unwrap();
        assert_eq!(game.completed_runs(), 1);
        assert_eq!(game.columns()[1], [up(Rank::Jack)]);
        assert!(game.undo());
        assert_eq!(game.board, before);
    }
}
