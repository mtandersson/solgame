//! Standard FreeCell with the desktop controller and a fully visible board.
use crate::{
    board::Zone,
    freecell_table::{FreeTable, Spot},
    session::CommandError,
};
pub use solgame_core::freecell::{Move, Pile};
use solgame_core::{Card, Suit};

#[derive(Debug, Clone, Copy)]
pub enum Command {
    Transfer(Move),
    Quick(Pile),
    Undo,
    Redo,
    Restart,
}

pub struct Session(FreeTable);

impl Session {
    pub fn new(seed: u64) -> Self {
        Self(FreeTable::new(seed))
    }
    pub fn seed(&self) -> u64 {
        self.0.game.seed()
    }
    pub fn moves(&self) -> u64 {
        self.0.progress().moves
    }
    pub fn won(&self) -> bool {
        self.0.game.is_won()
    }
    pub fn columns(&self) -> &[Vec<Card>] {
        self.0.game.columns()
    }
    pub fn cells(&self) -> &[Option<Card>] {
        self.0.game.cells()
    }
    pub fn foundation(&self, suit: Suit) -> Option<Card> {
        self.0.game.foundation(suit).last().copied()
    }

    pub fn legal_actions(&self) -> Vec<Move> {
        self.0.game.legal_actions().collect()
    }

    pub fn execute(&mut self, command: Command) -> Result<(), CommandError> {
        use CommandError::*;
        match command {
            Command::Transfer(m) => {
                if !self.0.try_move(m) {
                    return Err(IllegalMove);
                }
            }
            Command::Quick(pile) => {
                let spot = match pile {
                    Pile::Column(i) => Spot(
                        Zone::Column(i),
                        self.columns()
                            .get(i)
                            .and_then(|col| col.len().checked_sub(1))
                            .ok_or(IllegalMove)?,
                    ),
                    Pile::Cell(i) => Spot(Zone::Cell(i), 0),
                    Pile::Foundation(_) => return Err(IllegalMove),
                };
                if !self.0.quick_move_at(spot) {
                    return Err(IllegalMove);
                }
            }
            Command::Undo => {
                if self.moves() == 0 {
                    return Err(NothingToUndo);
                }
                self.0.undo();
            }
            Command::Redo => {
                if !self.0.can_redo() {
                    return Err(NothingToRedo);
                }
                self.0.redo();
            }
            Command::Restart => self.0.replace_deal(self.seed()),
        }
        self.0.observe_win();
        Ok(())
    }
}

#[test]
fn full_cells_limit_run_transfers_and_invalid_actions_preserve_state() {
    let mut s = Session::new(42);
    for i in 0..4 {
        s.execute(Command::Transfer(Move {
            from: Pile::Column(i),
            to: Pile::Cell(i),
            count: 1,
        }))
        .unwrap();
    }
    let before = s.legal_actions();
    assert_eq!(before.len(), 4);
    assert!(before
        .iter()
        .all(|m| m.count == 1 && !matches!(m.to, Pile::Cell(_))));
    let game = s.0.game.clone();
    for cmd in [
        Command::Quick(Pile::Cell(usize::MAX)),
        Command::Transfer(Move {
            from: Pile::Column(0),
            to: Pile::Column(1),
            count: usize::MAX,
        }),
        Command::Transfer(Move {
            from: Pile::Column(1),
            to: Pile::Cell(2),
            count: 1,
        }),
    ] {
        assert_eq!(s.execute(cmd), Err(CommandError::IllegalMove));
        assert_eq!(s.0.game, game);
        assert_eq!(s.moves(), 4);
    }
    s.execute(Command::Undo).unwrap();
    s.execute(Command::Redo).unwrap();
    assert_eq!(s.legal_actions(), before);
}
