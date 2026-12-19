//! Non-wrapping Golf. See docs/golf-rules.md for the selected profile.

use crate::{Card, DealRng, Rank, Suit};
use std::fmt;

pub const COLUMNS: usize = 7;
pub const CARDS_PER_COLUMN: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Profile {
    #[default]
    NonWrapping,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Draw,
    Play { column: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveError {
    Won,
    EmptyStock,
    InvalidColumn,
    EmptyColumn,
    NotAdjacent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    InProgress,
    Won,
    Stuck,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View<'a> {
    pub columns: &'a [Vec<Card>; COLUMNS],
    pub stock_count: usize,
    pub waste_top: Card,
    pub waste_count: usize,
}

#[derive(Clone, PartialEq, Eq)]
struct Board {
    columns: [Vec<Card>; COLUMNS],
    stock: Vec<Card>,
    waste: Vec<Card>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Game {
    seed: u64,
    profile: Profile,
    board: Board,
    history: crate::History<Board>,
}

// Do not expose hidden stock and old waste identities through Debug.
impl fmt::Debug for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Golf")
            .field("profile", &self.profile)
            .field("view", &self.view())
            .field("move_count", &self.move_count())
            .finish()
    }
}

impl Profile {
    fn adjacent(self, a: Rank, b: Rank) -> bool {
        match self {
            Self::NonWrapping => a.value().abs_diff(b.value()) == 1,
        }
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
        let columns = std::array::from_fn(|_| {
            (0..CARDS_PER_COLUMN)
                .map(|_| stock.pop().expect("52 cards cover the 35-card deal"))
                .collect()
        });
        let waste = vec![stock.pop().expect("the deal leaves an initial waste card")];
        Self {
            seed,
            profile,
            board: Board {
                columns,
                stock,
                waste,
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

    pub fn view(&self) -> View<'_> {
        View {
            columns: &self.board.columns,
            stock_count: self.board.stock.len(),
            waste_top: *self.board.waste.last().expect("waste never empties"),
            waste_count: self.board.waste.len(),
        }
    }

    fn is_won(&self) -> bool {
        self.board.columns.iter().all(Vec::is_empty)
    }

    pub fn outcome(&self) -> Outcome {
        if self.is_won() {
            Outcome::Won
        } else if self.board.stock.is_empty()
            && !(0..COLUMNS).any(|column| self.validate(Action::Play { column }).is_ok())
        {
            Outcome::Stuck
        } else {
            Outcome::InProgress
        }
    }

    pub fn legal_actions(&self) -> Vec<Action> {
        (0..COLUMNS)
            .map(|column| Action::Play { column })
            .chain(std::iter::once(Action::Draw))
            .filter(|&action| self.validate(action).is_ok())
            .collect()
    }

    fn validate(&self, action: Action) -> Result<(), MoveError> {
        if self.is_won() {
            return Err(MoveError::Won);
        }
        match action {
            Action::Draw if self.board.stock.is_empty() => Err(MoveError::EmptyStock),
            Action::Draw => Ok(()),
            Action::Play { column } => {
                let card = self
                    .board
                    .columns
                    .get(column)
                    .ok_or(MoveError::InvalidColumn)?
                    .last()
                    .ok_or(MoveError::EmptyColumn)?;
                self.profile
                    .adjacent(card.rank, self.view().waste_top.rank)
                    .then_some(())
                    .ok_or(MoveError::NotAdjacent)
            }
        }
    }

    pub fn apply(&mut self, action: Action) -> Result<(), MoveError> {
        self.validate(action)?;

        self.history.push(self.board.clone());
        let card = match action {
            Action::Draw => self.board.stock.pop(),
            Action::Play { column } => self.board.columns[column].pop(),
        };
        self.board
            .waste
            .push(card.expect("validated nonempty source"));
        Ok(())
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

    fn cards(rank: Rank) -> Card {
        Card {
            suit: Suit::Hearts,
            rank,
        }
    }

    fn fixture(waste: Rank, choices: &[Rank]) -> Game {
        let mut game = Game::new(0, Profile::NonWrapping);
        game.board.columns = std::array::from_fn(|column| {
            choices
                .get(column)
                .copied()
                .map(cards)
                .into_iter()
                .collect()
        });
        game.board.stock.clear();
        game.board.waste = vec![cards(waste)];
        game
    }

    fn conserved(game: &Game) {
        let all: Vec<_> = game
            .board
            .columns
            .iter()
            .flatten()
            .chain(&game.board.stock)
            .chain(&game.board.waste)
            .collect();
        assert_eq!(all.len(), 52);
        assert_eq!(all.into_iter().collect::<HashSet<_>>().len(), 52);
    }

    #[test]
    fn seeded_deal_shape_and_hidden_stock_view() {
        let game = Game::new(42, Profile::NonWrapping);
        assert_eq!(game, Game::new(42, Profile::NonWrapping));
        assert_ne!(game, Game::new(43, Profile::NonWrapping));
        assert_eq!(game.view().columns.each_ref().map(Vec::len), [5; 7]);
        assert_eq!(game.view().stock_count, 16);
        assert_eq!(game.view().waste_count, 1);
        let mut reordered = game.clone();
        reordered.board.stock.reverse();
        assert_eq!(game.view(), reordered.view());
        assert_eq!(game.legal_actions(), reordered.legal_actions());
        assert_eq!(format!("{game:?}"), format!("{reordered:?}"));
        conserved(&game);
    }

    #[test]
    fn both_directions_and_suits_are_supported_but_rank_endpoints_do_not_wrap() {
        let mut game = fixture(Rank::Ace, &[Rank::King, Rank::Two, Rank::Three]);
        game.board.columns[1][0].suit = Suit::Clubs;
        assert_eq!(game.legal_actions(), vec![Action::Play { column: 1 }]);
        let before = game.clone();
        assert_eq!(
            game.apply(Action::Play { column: 0 }),
            Err(MoveError::NotAdjacent)
        );
        assert_eq!(
            game.apply(Action::Play { column: usize::MAX }),
            Err(MoveError::InvalidColumn)
        );
        assert_eq!(game, before);
        game.apply(Action::Play { column: 1 }).unwrap();
        assert_eq!(game.view().waste_top.suit, Suit::Clubs);
        assert_eq!(
            game.apply(Action::Play { column: 1 }),
            Err(MoveError::EmptyColumn)
        );
        game.apply(Action::Play { column: 2 }).unwrap();
        assert!(game.undo());
        assert!(game.undo());
        assert_eq!(game, before);

        let mut game = fixture(Rank::King, &[Rank::Ace, Rank::Queen]);
        assert_eq!(game.legal_actions(), vec![Action::Play { column: 1 }]);
        game.apply(Action::Play { column: 1 }).unwrap(); // King to Queen is allowed.
        assert_eq!(game.outcome(), Outcome::Stuck);
    }

    #[test]
    fn only_column_end_can_be_played_and_stock_never_redeals() {
        let mut game = fixture(Rank::Six, &[Rank::Queen]);
        game.board.columns[0].insert(0, cards(Rank::Seven));
        game.board.stock = vec![cards(Rank::King)];
        assert_eq!(game.legal_actions(), vec![Action::Draw]);
        game.apply(Action::Draw).unwrap();
        assert_eq!(game.apply(Action::Draw), Err(MoveError::EmptyStock));
        assert_eq!(game.outcome(), Outcome::InProgress);
        game.apply(Action::Play { column: 0 }).unwrap();
        assert_eq!(game.outcome(), Outcome::Stuck);
        assert_eq!(game.view().columns[0], [cards(Rank::Seven)]);
        assert!(game.undo());
        assert!(game.undo());
        assert_eq!(game.view().stock_count, 1);
        assert_eq!(game.view().waste_top.rank, Rank::Six);
    }

    #[test]
    fn complete_seeded_win_replays_and_rewinds() {
        let initial = Game::new(0, Profile::NonWrapping);
        let mut game = initial.clone();
        let replay = include_str!("../tests/fixtures/golf-seed-0.replay");
        for token in replay.split_whitespace() {
            let action = if token == "D" {
                Action::Draw
            } else {
                Action::Play {
                    column: token.parse().unwrap(),
                }
            };
            assert!(game.legal_actions().contains(&action), "{token}");
            game.apply(action).unwrap();
            conserved(&game);
        }
        assert_eq!(game.move_count(), 51);
        assert_eq!(game.outcome(), Outcome::Won);
        assert_eq!(game.view().waste_count, 52);
        assert!(game.legal_actions().is_empty());
        assert_eq!(game.apply(Action::Draw), Err(MoveError::Won));
        assert!(game.undo());
        assert_eq!(game.outcome(), Outcome::InProgress);
        while game.undo() {
            conserved(&game);
        }
        assert_eq!(game, initial);
    }
}
