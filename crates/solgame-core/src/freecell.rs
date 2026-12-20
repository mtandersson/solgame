//! FreeCell rules. Moves are atomic, and foundations never return cards.
use crate::{
    engine::{ColourRule, EmptyAccepts, Link, MaxRun, RankStep, SuitRule},
    Card, DealRng, Rank, Suit,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Classic,
    Bakers,
    EightOff,
    Seahaven,
}

impl Profile {
    pub(crate) const fn opening_height(self) -> Option<usize> {
        match self {
            Self::EightOff => Some(6),
            Self::Seahaven => Some(5),
            _ => None,
        }
    }

    pub const fn column_count(self) -> usize {
        if matches!(self, Self::Seahaven) {
            10
        } else {
            8
        }
    }

    pub const fn cell_count(self) -> usize {
        match self {
            Self::EightOff => 8,
            _ => 4,
        }
    }

    pub const fn can_move_runs(self) -> bool {
        !matches!(self, Self::EightOff | Self::Seahaven)
    }

    pub(crate) const fn max_tableau_run(self) -> MaxRun {
        if self.can_move_runs() {
            MaxRun::FreeCells
        } else {
            MaxRun::One
        }
    }

    pub const fn king_vacancy(self) -> bool {
        matches!(self, Self::EightOff | Self::Seahaven)
    }

    pub(crate) const fn vacancy(self) -> EmptyAccepts {
        if self.king_vacancy() {
            EmptyAccepts::Rank(Rank::King)
        } else {
            EmptyAccepts::Any
        }
    }

    pub const fn tableau_link(self) -> Link {
        Link {
            rank: RankStep::Descending,
            colour: match self {
                Self::Classic => ColourRule::Alternating,
                Self::Bakers | Self::EightOff | Self::Seahaven => ColourRule::Any,
            },
            suit: match self {
                Self::Classic => SuitRule::Any,
                Self::Bakers | Self::EightOff | Self::Seahaven => SuitRule::Same,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pile {
    Column(usize),
    Cell(usize),
    Foundation(Suit),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: Pile,
    pub to: Pile,
    pub count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IllegalMove;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Board {
    columns: [Vec<Card>; 10],
    cells: [Option<Card>; 8],
    foundations: [Vec<Card>; 4],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    seed: u64,
    profile: Profile,
    board: Board,
    history: crate::History<Board>,
}

impl Game {
    pub const SHUFFLE_VERSION: u8 = 1;

    pub fn new(seed: u64) -> Self {
        Self::with_profile(seed, Profile::Classic)
    }

    pub fn with_profile(seed: u64, profile: Profile) -> Self {
        let mut deck: Vec<_> = Suit::ALL
            .into_iter()
            .flat_map(|suit| Rank::ALL.map(|rank| Card { suit, rank }))
            .collect();
        let mut rng = DealRng(seed);
        for i in (1..deck.len()).rev() {
            deck.swap(i, rng.below((i + 1) as u64));
        }
        let mut board = Board::default();
        let columns = profile.column_count();
        let tableau_len = profile.opening_height().map_or(deck.len(), |h| h * columns);
        let mut dealt = deck.into_iter().rev();
        for (i, card) in dealt.by_ref().take(tableau_len).enumerate() {
            board.columns[i % columns].push(card);
        }
        for (slot, card) in board.cells.iter_mut().zip(dealt) {
            *slot = Some(card);
        }
        Self {
            seed,
            profile,
            board,
            history: crate::History::new(),
        }
    }

    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub const fn profile(&self) -> Profile {
        self.profile
    }

    pub fn is_ordered_run(&self, cards: &[Card]) -> bool {
        !cards.is_empty()
            && cards
                .windows(2)
                .all(|pair| self.profile.tableau_link().holds(pair[1], pair[0]))
    }

    pub fn columns(&self) -> &[Vec<Card>] {
        &self.board.columns[..self.profile.column_count()]
    }
    pub fn cells(&self) -> &[Option<Card>] {
        &self.board.cells[..self.profile.cell_count()]
    }
    pub fn foundation(&self, suit: Suit) -> &[Card] {
        &self.board.foundations[suit as usize]
    }
    pub fn is_won(&self) -> bool {
        self.board.foundations.iter().all(|pile| pile.len() == 13)
    }

    /// Maximum transferable ordered suffix, assuming this destination is legal.
    /// An empty target cannot be used as temporary storage.
    pub fn sequence_capacity(&self, target_column: usize) -> Option<usize> {
        self.columns().get(target_column)?;
        if !self.profile.can_move_runs() {
            return Some(1);
        }
        let empty_cells = self.cells().iter().filter(|cell| cell.is_none()).count();
        let spare_columns = self
            .columns()
            .iter()
            .enumerate()
            .filter(|(index, column)| *index != target_column && column.is_empty())
            .count();
        Some((empty_cells + 1) << spare_columns)
    }

    pub fn can_apply(&self, mv: Move) -> bool {
        if mv.from == mv.to || mv.count == 0 {
            return false;
        }
        let cards = match mv.from {
            Pile::Column(column) => self
                .columns()
                .get(column)
                .and_then(|pile| pile.len().checked_sub(mv.count).map(|i| &pile[i..])),
            Pile::Cell(cell) if mv.count == 1 => self
                .cells()
                .get(cell)
                .and_then(|slot| slot.as_ref())
                .map(std::slice::from_ref),
            _ => None,
        };
        let Some(cards) = cards else {
            return false;
        };
        let bottom = cards[0];
        match mv.to {
            Pile::Column(column) => self.columns().get(column).is_some_and(|dest| {
                mv.count <= self.sequence_capacity(column).expect("known column")
                    && self.is_ordered_run(cards)
                    && dest.last().map_or_else(
                        || !self.profile.king_vacancy() || bottom.rank == Rank::King,
                        |&top| self.profile.tableau_link().holds(bottom, top),
                    )
            }),
            Pile::Cell(cell) => {
                mv.count == 1 && self.cells().get(cell).is_some_and(Option::is_none)
            }
            Pile::Foundation(suit) => {
                mv.count == 1
                    && bottom.suit == suit
                    && usize::from(bottom.rank.value()) == self.foundation(suit).len() + 1
            }
        }
    }

    /// One exposed card to its matching foundation, if legal.
    pub fn foundation_move(&self, from: Pile) -> Option<Move> {
        let card = match from {
            Pile::Column(column) => self.columns().get(column)?.last()?,
            Pile::Cell(cell) => self.cells().get(cell)?.as_ref()?,
            Pile::Foundation(_) => return None,
        };
        let mv = Move {
            from,
            to: Pile::Foundation(card.suit),
            count: 1,
        };
        self.can_apply(mv).then_some(mv)
    }

    /// Take only a legal foundation move whose possible tableau children are
    /// already home. Consider exposed column ends and occupied cells only.
    pub fn safe_foundation_move(&self) -> Option<Move> {
        (0..self.cells().len())
            .map(Pile::Cell)
            .chain((0..self.columns().len()).map(Pile::Column))
            .filter_map(|from| self.foundation_move(from))
            .find(|mv| {
                let Pile::Foundation(suit) = mv.to else {
                    return false;
                };
                // With suited building, only the previous rank of this suit can use the card as
                // a tableau parent, and a legal foundation move proves it is home.
                if self.profile != Profile::Classic {
                    return true;
                }
                let needed = self.foundation(suit).len();
                Suit::ALL
                    .into_iter()
                    .filter(|s| s.is_red() != suit.is_red())
                    .all(|s| self.foundation(s).len() >= needed)
            })
    }

    pub fn apply(&mut self, mv: Move) -> Result<(), IllegalMove> {
        if !self.can_apply(mv) {
            return Err(IllegalMove);
        }

        self.history.push(self.board.clone());
        let cards = match mv.from {
            Pile::Column(column) => {
                let pile = &mut self.board.columns[column];
                pile.split_off(pile.len() - mv.count)
            }
            Pile::Cell(cell) => vec![self.board.cells[cell].take().expect("validated cell")],
            Pile::Foundation(_) => unreachable!("foundations are destinations only"),
        };
        match mv.to {
            Pile::Column(column) => self.board.columns[column].extend(cards),
            Pile::Cell(cell) => self.board.cells[cell] = Some(cards[0]),
            Pile::Foundation(suit) => self.board.foundations[suit as usize].extend(cards),
        }
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        self.history.undo(&mut self.board)
    }
    pub fn legal_actions(&self) -> impl Iterator<Item = Move> + '_ {
        let columns = 0..self.columns().len();
        let cells = 0..self.cells().len();
        let sources = columns
            .clone()
            .flat_map(move |i| (1..=self.columns()[i].len()).map(move |n| (Pile::Column(i), n)))
            .chain(cells.clone().map(|i| (Pile::Cell(i), 1)));
        let targets = columns
            .map(Pile::Column)
            .chain(cells.map(Pile::Cell))
            .chain(Suit::ALL.map(Pile::Foundation));
        sources
            .flat_map(move |(from, count)| targets.clone().map(move |to| Move { from, to, count }))
            .filter(move |&m| self.can_apply(m))
    }
    pub fn has_legal_move(&self) -> bool {
        self.legal_actions().next().is_some()
    }
    pub fn is_stuck(&self) -> bool {
        !self.is_won() && !self.has_legal_move()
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
    use Pile::*;
    use Rank::*;
    use Suit::*;

    fn card(suit: Suit, rank: Rank) -> Card {
        Card { suit, rank }
    }
    fn mv(from: Pile, to: Pile, count: usize) -> Move {
        Move { from, to, count }
    }
    fn blank() -> Game {
        Game {
            seed: 0,
            profile: Profile::Classic,
            board: Board::default(),
            history: crate::History::new(),
        }
    }

    #[test]
    fn blocked_freecell_has_no_destination() {
        let mut g = Game::new(1);
        // Fill the cells and give each column an exposed card of a nonadjacent rank.
        let mut cards: Vec<_> = g
            .board
            .columns
            .iter_mut()
            .flat_map(|c| c.drain(..))
            .collect();
        let mut blocked = Vec::new();
        cards.retain(|c| {
            if matches!(c.rank, Four | Seven | Ten) {
                blocked.push(*c);
                false
            } else {
                true
            }
        });
        for (i, c) in cards.into_iter().enumerate() {
            g.board.columns[i % 8].push(c);
        }
        for col in &mut g.board.columns[..8] {
            col.push(blocked.pop().unwrap());
        }
        for cell in &mut g.board.cells[..4] {
            *cell = blocked.pop();
        }
        assert!(g.is_stuck());
        g.board.cells[0] = None;
        assert!(!g.is_stuck());
    }
    #[test]
    fn bakers_autoplay_uses_only_the_lower_rank_in_the_same_suit() {
        let mut game = blank();
        game.board.foundations[Clubs as usize].push(card(Clubs, Ace));
        game.board.columns[0].push(card(Clubs, Two));
        let home = mv(Column(0), Foundation(Clubs), 1);
        assert_eq!(game.foundation_move(Column(0)), Some(home));
        assert_eq!(game.safe_foundation_move(), None);
        game.profile = Profile::Bakers;
        assert_eq!(game.safe_foundation_move(), Some(home));
        assert!(game.apply(home).is_ok());
        assert_eq!(game.foundation(Clubs), [card(Clubs, Ace), card(Clubs, Two)]);
        assert!(game.undo());
        assert_eq!(game.safe_foundation_move(), Some(home));
    }

    #[test]
    fn foundation_assistance_requires_exposure_and_both_opposite_colors_lower() {
        let mut game = blank();
        game.board.columns[0] = vec![card(Diamonds, Ace), card(Clubs, Two)];
        game.board.foundations[Clubs as usize] = vec![card(Clubs, Ace)];
        let legal = mv(Column(0), Foundation(Clubs), 1);
        assert_eq!(game.foundation_move(Column(0)), Some(legal));
        assert_eq!(game.safe_foundation_move(), None);
        game.board.foundations[Hearts as usize] = vec![card(Hearts, Ace)];
        assert_eq!(game.safe_foundation_move(), None);
        game.board.columns[0].remove(0);
        game.board.foundations[Diamonds as usize] = vec![card(Diamonds, Ace)];
        assert_eq!(game.safe_foundation_move(), Some(legal));
        assert_eq!(game.foundation_move(Column(8)), None);
        assert_eq!(game.foundation_move(Cell(4)), None);
        assert_eq!(game.foundation_move(Foundation(Clubs)), None);
        game.board.columns[0].clear();
        game.board.cells[0] = Some(card(Spades, Ace));
        assert_eq!(
            game.safe_foundation_move(),
            Some(mv(Cell(0), Foundation(Spades), 1))
        );
    }

    #[test]
    fn seeded_deal_has_all_cards_and_correct_column_sizes() {
        let game = Game::new(42);
        assert_eq!(game, Game::new(42));
        assert_ne!(game.columns(), Game::new(43).columns());
        assert_eq!(
            game.columns().iter().map(Vec::len).collect::<Vec<_>>(),
            [7, 7, 7, 7, 6, 6, 6, 6]
        );
        assert_eq!(
            game.columns()
                .iter()
                .flatten()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            52
        );
        assert_eq!(game.cells(), &[None; 4]);
        assert!(Suit::ALL
            .into_iter()
            .all(|suit| game.foundation(suit).is_empty()));
    }

    #[test]
    fn capacity_excludes_empty_destination_and_rejects_without_mutation() {
        let mut game = blank();
        game.board.columns[0] = vec![card(Spades, Three), card(Hearts, Two), card(Clubs, Ace)];
        for column in &mut game.board.columns[2..8] {
            column.push(card(Spades, King));
        }
        game.board.cells[..4].fill(Some(card(Hearts, King)));
        game.board.cells[0] = None;
        assert_eq!(game.sequence_capacity(1), Some(2));
        assert_eq!(game.sequence_capacity(2), Some(4));
        let initial = game.clone();
        assert_eq!(game.apply(mv(Column(0), Column(1), 3)), Err(IllegalMove));
        assert_eq!(game, initial);
        assert!(!game.undo());
        game.apply(mv(Column(0), Column(1), 2)).unwrap();
        assert_eq!(game.columns()[1], [card(Hearts, Two), card(Clubs, Ace)]);
        assert!(game.undo());
        assert_eq!(game, initial);
    }

    #[test]
    fn final_foundation_move_transitions_to_win_and_undo_reverses_it() {
        let mut game = blank();
        for suit in Suit::ALL {
            game.board.foundations[suit as usize] =
                Rank::ALL.into_iter().map(|rank| card(suit, rank)).collect();
        }
        let last = game.board.foundations[Hearts as usize].pop().unwrap();
        game.board.cells[0] = Some(last);
        assert!(!game.is_won());
        let final_move = mv(Cell(0), Foundation(Hearts), 1);
        game.apply(final_move).unwrap();
        assert!(game.is_won());
        assert!(game.undo());
        assert!(!game.is_won());
        assert_eq!(game.cells()[0], Some(last));
        game.apply(final_move).unwrap();
        assert!(game.is_won());
    }

    #[test]
    fn cell_and_foundation_accept_only_accessible_single_cards() {
        let mut game = blank();
        game.board.columns[0] = vec![card(Hearts, Two), card(Hearts, Ace)];
        assert!(!game.can_apply(mv(Column(0), Cell(0), 2)));
        game.apply(mv(Column(0), Cell(0), 1)).unwrap();
        assert!(!game.can_apply(mv(Column(0), Cell(0), 1)));
        assert!(!game.can_apply(mv(Column(0), Foundation(Hearts), 1)));
        assert!(!game.can_apply(mv(Cell(0), Foundation(Clubs), 1)));
        game.apply(mv(Cell(0), Foundation(Hearts), 1)).unwrap();
        game.apply(mv(Column(0), Foundation(Hearts), 1)).unwrap();
        assert!(!game.can_apply(mv(Foundation(Hearts), Column(1), 1)));
        assert_eq!(
            game.foundation(Hearts),
            [card(Hearts, Ace), card(Hearts, Two)]
        );
        assert!(game.undo());
        assert_eq!(game.columns()[0], [card(Hearts, Two)]);
    }
}
