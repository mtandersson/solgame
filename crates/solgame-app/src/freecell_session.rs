//! Standard FreeCell on the shared table, in the names a FreeCell player uses.
use crate::{
    generic_table::{GenericTable, Spot},
    session::CommandError,
};
use solgame_core::{
    engine::{freecell::FREECELL, Action, Game as _, ZoneId, ZoneRole},
    Card, Suit,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pile {
    Column(usize),
    Cell(usize),
    Foundation(Suit),
}

/// `count` cards from the top of `from`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: Pile,
    pub to: Pile,
    pub count: usize,
}

#[derive(Debug, Clone, Copy)]
pub enum Command {
    Transfer(Move),
    Quick(Pile),
    Undo,
    Redo,
    Restart,
}

pub struct Session(GenericTable);

fn deal(seed: u64) -> GenericTable {
    GenericTable::new(FREECELL, seed).expect("FreeCell is a registered game")
}

impl Session {
    pub fn new(seed: u64) -> Self {
        Self(deal(seed))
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

    fn zones(&self, role: ZoneRole) -> Vec<ZoneId> {
        self.0.game.spec().zones_of(role)
    }
    fn cards(&self, zone: ZoneId) -> Vec<Card> {
        self.0.game.zone(zone).iter().map(|c| c.card).collect()
    }
    pub fn columns(&self) -> Vec<Vec<Card>> {
        let columns = self.zones(ZoneRole::Tableau);
        columns.into_iter().map(|zone| self.cards(zone)).collect()
    }
    pub fn cells(&self) -> Vec<Option<Card>> {
        let cells = self.zones(ZoneRole::Cell);
        cells
            .into_iter()
            .map(|zone| self.cards(zone).first().copied())
            .collect()
    }
    pub fn foundation(&self, suit: Suit) -> Option<Card> {
        let zone = self.zone(Pile::Foundation(suit))?;
        self.cards(zone).last().copied()
    }

    /// The foundations stand in the order of [`Suit::ALL`].
    fn zone(&self, pile: Pile) -> Option<ZoneId> {
        match pile {
            Pile::Column(i) => self.zones(ZoneRole::Tableau).get(i).copied(),
            Pile::Cell(i) => self.zones(ZoneRole::Cell).get(i).copied(),
            Pile::Foundation(suit) => self.zones(ZoneRole::Foundation).get(suit as usize).copied(),
        }
    }
    fn pile(&self, zone: ZoneId) -> Option<Pile> {
        let at = |role| self.zones(role).iter().position(|&z| z == zone);
        at(ZoneRole::Tableau)
            .map(Pile::Column)
            .or_else(|| at(ZoneRole::Cell).map(Pile::Cell))
            .or_else(|| {
                let suit = *Suit::ALL.get(at(ZoneRole::Foundation)?)?;
                Some(Pile::Foundation(suit))
            })
    }

    pub fn legal_actions(&self) -> Vec<Move> {
        self.0
            .game
            .legal_actions()
            .into_iter()
            .filter_map(|action| match action {
                Action::Move { from, count, to } => Some(Move {
                    from: self.pile(from)?,
                    to: self.pile(to)?,
                    count: count.into(),
                }),
                _ => None,
            })
            .collect()
    }

    pub fn execute(&mut self, command: Command) -> Result<(), CommandError> {
        use CommandError::*;
        match command {
            Command::Transfer(m) => {
                let action = Action::Move {
                    from: self.zone(m.from).ok_or(IllegalMove)?,
                    to: self.zone(m.to).ok_or(IllegalMove)?,
                    count: u8::try_from(m.count).map_err(|_| IllegalMove)?,
                };
                self.0.execute(action).map_err(|_| IllegalMove)?;
            }
            Command::Quick(pile) => {
                let zone = match pile {
                    Pile::Foundation(_) => return Err(IllegalMove),
                    _ => self.zone(pile).ok_or(IllegalMove)?,
                };
                let index = self.cards(zone).len().checked_sub(1).ok_or(IllegalMove)?;
                if !self.0.quick_move_at(Spot { zone, index }, true, false) {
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
            Command::Restart => self.0 = deal(self.seed()),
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
