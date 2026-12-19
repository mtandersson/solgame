//! Typed, renderer-free access to the native Klondike controller.
//! A snapshot contains only information a player may see on the board.
use crate::table::{Spot, Table};

pub use solgame_core::{Card, Destination, DrawProfile, Source, Suit};
use solgame_core::{Game, Move};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Draw,
    Move { from: Source, to: Destination },
    QuickMove(Source),
    Undo,
    Redo,
    Restart,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandError {
    IllegalMove,
    NothingToUndo,
    NothingToRedo,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VisibleCard {
    Hidden,
    FaceUp(Card),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Foundation {
    pub count: usize,
    pub top: Option<Card>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Snapshot {
    pub seed: u64,
    pub draw_profile: DrawProfile,
    pub stock_count: usize,
    pub waste_visible: Vec<Card>,
    pub foundations: [Foundation; 4],
    pub columns: [Vec<VisibleCard>; Game::COLUMN_COUNT],
    pub moves: usize,
    pub can_redo: bool,
    pub won: bool,
}

pub struct Session {
    table: Table,
}

impl Session {
    pub fn new(seed: u64, draw_profile: DrawProfile) -> Self {
        Self {
            table: Table::with_draw_profile(seed, draw_profile),
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        snapshot_of(&self.table.game)
    }

    /// The same legality check used by the native rules controller. No
    /// speculation, hidden cards or unreachable moves are reported.
    pub fn legal_actions(&self) -> Vec<Command> {
        if !self.table.accepts_moves() {
            return Vec::new();
        }
        let mut actions = Vec::new();
        if self.table.game.can_apply(Move::Draw) {
            actions.push(Command::Draw);
        }
        let sources = std::iter::once(Source::Waste)
            .chain(Suit::ALL.map(Source::Foundation))
            .chain((0..Game::COLUMN_COUNT).flat_map(|column| {
                self.table
                    .game
                    .column(column)
                    .iter()
                    .enumerate()
                    .filter(|(_, entry)| entry.face_up)
                    .map(move |(index, _)| Source::Tableau { column, index })
            }));
        for from in sources {
            for to in Suit::ALL
                .map(Destination::Foundation)
                .into_iter()
                .chain((0..Game::COLUMN_COUNT).map(Destination::Tableau))
            {
                if self.table.game.can_apply(Move::Transfer { from, to }) {
                    actions.push(Command::Move { from, to });
                }
            }
        }
        actions
    }

    /// Rejected commands leave the board, history and controller untouched.
    pub fn execute(&mut self, command: Command) -> Result<Snapshot, CommandError> {
        dispatch(&mut self.table, command)?;
        // Keep the native attempt lifecycle, without file I/O in this client.
        self.table.observe_win();
        Ok(self.snapshot())
    }
}

/// Execute a renderer-independent command using the native table controller.
pub fn dispatch(table: &mut Table, command: Command) -> Result<(), CommandError> {
    match command {
        Command::Draw => {
            if !table.try_draw() {
                return Err(CommandError::IllegalMove);
            }
        }
        Command::Move { from, to } => {
            if !valid_source(from) || !valid_destination(to) || !table.try_transfer(from, to) {
                return Err(CommandError::IllegalMove);
            }
        }
        Command::QuickMove(from) => {
            if !valid_source(from) || !table.quick_move_at(source_spot(from)) {
                return Err(CommandError::IllegalMove);
            }
        }
        Command::Undo => {
            if table.game.move_count() == 0 {
                return Err(CommandError::NothingToUndo);
            }
            table.undo();
        }
        Command::Redo => {
            if !table.can_redo() {
                return Err(CommandError::NothingToRedo);
            }
            table.redo();
        }
        Command::Restart => table.replace_deal(table.game.seed(), table.game.draw_profile()),
    }
    Ok(())
}

fn snapshot_of(game: &Game) -> Snapshot {
    let draw = match game.draw_profile() {
        DrawProfile::One => 1,
        DrawProfile::Three => 3,
    };
    let waste = game.waste();
    Snapshot {
        seed: game.seed(),
        draw_profile: game.draw_profile(),
        stock_count: game.stock_len(),
        waste_visible: waste[waste.len().saturating_sub(draw)..].to_vec(),
        foundations: Suit::ALL.map(|suit| {
            let pile = game.foundation(suit);
            Foundation {
                count: pile.len(),
                top: pile.last().copied(),
            }
        }),
        columns: std::array::from_fn(|col| {
            game.column(col)
                .iter()
                .map(|card| {
                    if card.face_up {
                        VisibleCard::FaceUp(card.card)
                    } else {
                        VisibleCard::Hidden
                    }
                })
                .collect()
        }),
        moves: game.move_count(),
        can_redo: game.can_redo(),
        won: game.is_won(),
    }
}

fn valid_source(from: Source) -> bool {
    !matches!(from, Source::Tableau { column, .. } if column >= Game::COLUMN_COUNT)
}

fn valid_destination(to: Destination) -> bool {
    !matches!(to, Destination::Tableau(column) if column >= Game::COLUMN_COUNT)
}

fn source_spot(from: Source) -> Spot {
    match from {
        Source::Waste => Spot::Waste,
        Source::Foundation(suit) => Spot::Base(suit),
        Source::Tableau { column, index } => Spot::Column(column, index),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const REPLAY: &str = include_str!("../../solgame-core/tests/fixtures/seed-5.replay");

    fn parse_pile(raw: &str) -> Spot {
        let (raw, index) = raw
            .split_once('.')
            .map_or((raw, None), |(c, i)| (c, Some(i)));
        match raw {
            "W" => Spot::Waste,
            "C" => Spot::Base(Suit::Clubs),
            "D" => Spot::Base(Suit::Diamonds),
            "H" => Spot::Base(Suit::Hearts),
            "S" => Spot::Base(Suit::Spades),
            _ => Spot::Column(
                raw.parse::<usize>().unwrap() - 1,
                index.map_or(0, |i| i.parse::<usize>().unwrap() - 1),
            ),
        }
    }

    #[test]
    fn seeded_complete_replay_matches_native_controller_after_every_action_and_undo() {
        let mut session = Session::new(5, DrawProfile::One);
        let mut native = Table::new(5);
        let start = session.snapshot();
        for token in REPLAY.split_whitespace() {
            let cmd = if token == "D" {
                native.draw();
                Command::Draw
            } else {
                let (from, to) = token.split_once('>').unwrap();
                let from = match parse_pile(from) {
                    Spot::Column(column, _) if !from.contains('.') => {
                        Spot::Column(column, native.game.column(column).len() - 1)
                    }
                    from => from,
                };
                let to = parse_pile(to);
                let src = match from {
                    Spot::Waste => Source::Waste,
                    Spot::Base(suit) => Source::Foundation(suit),
                    Spot::Column(column, index) => Source::Tableau { column, index },
                    Spot::Stock => unreachable!(),
                };
                let dst = match to {
                    Spot::Base(suit) => Destination::Foundation(suit),
                    Spot::Column(col, _) => Destination::Tableau(col),
                    _ => unreachable!(),
                };
                native.activate(from);
                native.activate(to);
                Command::Move { from: src, to: dst }
            };
            assert!(session.legal_actions().contains(&cmd), "{token}");
            assert_eq!(
                session.execute(cmd).unwrap(),
                snapshot_of(&native.game),
                "{token}"
            );
        }
        assert!(session.snapshot().won);
        assert!(native.game.is_won());
        let won = session.snapshot();
        assert!(session.legal_actions().is_empty());
        for command in [
            Command::Draw,
            Command::QuickMove(Source::Foundation(Suit::Clubs)),
            Command::Move {
                from: Source::Foundation(Suit::Clubs),
                to: Destination::Tableau(0),
            },
        ] {
            assert_eq!(session.execute(command), Err(CommandError::IllegalMove));
            assert_eq!(session.snapshot(), won);
        }
        while native.game.move_count() > 0 {
            native.undo();
            assert_eq!(
                session.execute(Command::Undo).unwrap(),
                snapshot_of(&native.game)
            );
        }
        let rewound = session.snapshot();
        assert_eq!(
            rewound,
            Snapshot {
                can_redo: true,
                ..start.clone()
            }
        );
        while native.can_redo() {
            native.redo();
            assert_eq!(
                session.execute(Command::Redo).unwrap(),
                snapshot_of(&native.game)
            );
        }
        assert!(session.snapshot().won);
        assert!(session.legal_actions().is_empty());
        assert_eq!(session.execute(Command::Restart).unwrap(), start);
    }

    #[test]
    fn rejected_actions_are_atomic_and_covered_cards_have_no_identity() {
        let mut session = Session::new(5, DrawProfile::Three);
        let start = session.snapshot();
        assert_eq!(start.columns[6][0..6], [VisibleCard::Hidden; 6]);
        for cmd in [
            Command::Move {
                from: Source::Tableau {
                    column: 6,
                    index: 0,
                },
                to: Destination::Tableau(0),
            },
            Command::Move {
                from: Source::Waste,
                to: Destination::Tableau(usize::MAX),
            },
            Command::QuickMove(Source::Tableau {
                column: 9999,
                index: 0,
            }),
            Command::Undo,
            Command::Redo,
        ] {
            assert!(session.execute(cmd).is_err());
            assert_eq!(session.snapshot(), start);
        }
        session.execute(Command::Draw).unwrap();
        let next = session.execute(Command::Draw).unwrap();
        assert_eq!(next.waste_visible.len(), 3);
        assert!(session.legal_actions().contains(&Command::Draw));
        assert_eq!(session.execute(Command::Restart).unwrap(), start);
    }
}
