//! Typed, renderer-free access to Klondike.
//! A snapshot contains only information a player may see on the board.
use crate::generic_table::GenericTable;
use solgame_core::engine::{
    assist,
    klondike::{KLONDIKE_DRAW1, KLONDIKE_DRAW3},
    Action, Game as _, ZoneId, ZoneRole,
};
pub use solgame_core::{Card, Destination, DrawProfile, Source, Suit};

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
    pub columns: [Vec<VisibleCard>; COLUMNS],
    pub moves: usize,
    pub can_redo: bool,
    pub won: bool,
}

const COLUMNS: usize = 7;

pub struct Session {
    table: GenericTable,
    draw: DrawProfile,
}

fn deal(seed: u64, draw: DrawProfile) -> GenericTable {
    let id = match draw {
        DrawProfile::One => KLONDIKE_DRAW1,
        DrawProfile::Three => KLONDIKE_DRAW3,
    };
    GenericTable::new(id, seed).expect("Klondike is a registered game")
}

impl Session {
    pub fn new(seed: u64, draw_profile: DrawProfile) -> Self {
        Self {
            table: deal(seed, draw_profile),
            draw: draw_profile,
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        snapshot_of(&self.table, self.draw)
    }

    /// The same legality check the rules engine uses. No speculation, hidden
    /// cards or unreachable moves are reported.
    pub fn legal_actions(&self) -> Vec<Command> {
        let game = &self.table.game;
        if game.is_won() {
            return Vec::new();
        }
        let mut actions = Vec::new();
        if game.can_apply(Action::Draw) {
            actions.push(Command::Draw);
        }
        let columns = self.zones(ZoneRole::Tableau);
        let sources = std::iter::once(Source::Waste)
            .chain(Suit::ALL.map(Source::Foundation))
            .chain(columns.iter().enumerate().flat_map(|(column, &zone)| {
                game.zone(zone)
                    .iter()
                    .enumerate()
                    .filter(|(_, entry)| entry.face_up)
                    .map(move |(index, _)| Source::Tableau { column, index })
            }));
        for from in sources {
            for to in Suit::ALL
                .map(Destination::Foundation)
                .into_iter()
                .chain((0..COLUMNS).map(Destination::Tableau))
            {
                if self.transfer(from, to).is_some_and(|a| game.can_apply(a)) {
                    actions.push(Command::Move { from, to });
                }
            }
        }
        actions
    }

    /// Rejected commands leave the board and history untouched.
    pub fn execute(&mut self, command: Command) -> Result<Snapshot, CommandError> {
        let action = match command {
            Command::Draw => Some(Action::Draw),
            Command::Move { from, to } => self.transfer(from, to),
            Command::QuickMove(from) => self.quick(from),
            Command::Undo => {
                if self.table.game.move_count() == 0 {
                    return Err(CommandError::NothingToUndo);
                }
                self.table.undo();
                return Ok(self.snapshot());
            }
            Command::Redo => {
                if !self.table.can_redo() {
                    return Err(CommandError::NothingToRedo);
                }
                self.table.redo();
                return Ok(self.snapshot());
            }
            Command::Restart => {
                self.table = deal(self.table.game.seed(), self.draw);
                return Ok(self.snapshot());
            }
        };
        // A won deal takes no card back.
        match action {
            Some(action) if !self.table.game.is_won() && self.table.execute(action).is_ok() => {
                Ok(self.snapshot())
            }
            _ => Err(CommandError::IllegalMove),
        }
    }

    fn zones(&self, role: ZoneRole) -> Vec<ZoneId> {
        self.table.game.spec().zones_of(role)
    }

    /// The foundations stand in the order of [`Suit::ALL`].
    fn home(&self, suit: Suit) -> Option<ZoneId> {
        self.zones(ZoneRole::Foundation).get(suit as usize).copied()
    }

    /// The engine move between two named places, if both hold that much.
    fn transfer(&self, from: Source, to: Destination) -> Option<Action> {
        let (from, count) = match from {
            Source::Waste => (self.zones(ZoneRole::Waste).pop()?, 1),
            Source::Foundation(suit) => (self.home(suit)?, 1),
            Source::Tableau { column, index } => {
                let zone = *self.zones(ZoneRole::Tableau).get(column)?;
                (zone, self.table.game.zone(zone).len().checked_sub(index)?)
            }
        };
        let to = match to {
            Destination::Tableau(column) => *self.zones(ZoneRole::Tableau).get(column)?,
            Destination::Foundation(suit) => self.home(suit)?,
        };
        Some(Action::Move {
            from,
            count: u8::try_from(count).ok().filter(|&c| c > 0)?,
            to,
        })
    }

    /// One exposed card to its foundation.
    fn quick(&self, from: Source) -> Option<Action> {
        let zone = match from {
            Source::Waste => self.zones(ZoneRole::Waste).pop()?,
            Source::Tableau { column, index } => {
                let zone = *self.zones(ZoneRole::Tableau).get(column)?;
                let exposed = self.table.game.zone(zone).len().checked_sub(1)?;
                (index == exposed).then_some(zone)?
            }
            Source::Foundation(_) => return None,
        };
        assist::foundation_action(&self.table.game, zone)
    }
}

fn snapshot_of(table: &GenericTable, draw_profile: DrawProfile) -> Snapshot {
    let game = &table.game;
    let spec = game.spec();
    let draw = match draw_profile {
        DrawProfile::One => 1,
        DrawProfile::Three => 3,
    };
    let cards = |zone: ZoneId| game.zone(zone).iter().map(|c| c.card);
    let first = |role| spec.first_of(role).expect("Klondike has this pile");
    let waste: Vec<_> = cards(first(ZoneRole::Waste)).collect();
    let homes = spec.zones_of(ZoneRole::Foundation);
    let columns = spec.zones_of(ZoneRole::Tableau);
    Snapshot {
        seed: game.seed(),
        draw_profile,
        stock_count: game.zone(first(ZoneRole::Stock)).len(),
        waste_visible: waste[waste.len().saturating_sub(draw)..].to_vec(),
        foundations: std::array::from_fn(|i| Foundation {
            count: game.zone(homes[i]).len(),
            top: cards(homes[i]).next_back(),
        }),
        columns: std::array::from_fn(|i| {
            game.zone(columns[i])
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
        can_redo: table.can_redo(),
        won: game.is_won(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generic_table::Spot;
    const REPLAY: &str = include_str!("../../solgame-core/tests/fixtures/seed-5.replay");

    /// The same token as a command here and as two clicks on the shared table.
    fn play(token: &str, window: &mut GenericTable) -> Command {
        if token == "D" {
            window.draw();
            return Command::Draw;
        }
        let spec = window.game.spec();
        let columns = spec.zones_of(ZoneRole::Tableau);
        let homes = spec.zones_of(ZoneRole::Foundation);
        let waste = spec.first_of(ZoneRole::Waste).unwrap();
        let home = |suit: Suit| {
            *homes
                .iter()
                .find(|zone| spec.zones[zone.index()].fixed_suit == Some(suit))
                .unwrap()
        };
        let parse = |name: &str| {
            let (pile, index) = name
                .split_once('.')
                .map_or((name, None), |(c, i)| (c, Some(i)));
            let index = index.map(|i| i.parse::<usize>().unwrap() - 1);
            let suit = match pile {
                "C" => Some(Suit::Clubs),
                "D" => Some(Suit::Diamonds),
                "H" => Some(Suit::Hearts),
                "S" => Some(Suit::Spades),
                _ => None,
            };
            match (pile, suit) {
                ("W", _) => (waste, 0, Source::Waste, None),
                (_, Some(suit)) => (
                    home(suit),
                    0,
                    Source::Foundation(suit),
                    Some(Destination::Foundation(suit)),
                ),
                _ => {
                    let column = pile.parse::<usize>().unwrap() - 1;
                    let zone = columns[column];
                    let top = window.game.zone(zone).len().saturating_sub(1);
                    let index = index.unwrap_or(top);
                    (
                        zone,
                        index,
                        Source::Tableau { column, index },
                        Some(Destination::Tableau(column)),
                    )
                }
            }
        };
        let (from, to) = token.split_once('>').unwrap();
        let (from_zone, from_index, source, _) = parse(from);
        let (to_zone, to_index, _, destination) = parse(to);
        window.activate(Spot {
            zone: from_zone,
            index: from_index,
        });
        window.activate(Spot {
            zone: to_zone,
            index: to_index,
        });
        Command::Move {
            from: source,
            to: destination.unwrap(),
        }
    }

    fn shown(window: &GenericTable) -> Snapshot {
        snapshot_of(window, DrawProfile::One)
    }

    #[test]
    fn seeded_complete_replay_matches_the_window_after_every_action_and_undo() {
        let mut session = Session::new(5, DrawProfile::One);
        let mut window = GenericTable::new("klondike-draw1", 5).unwrap();
        let start = session.snapshot();
        for token in REPLAY.split_whitespace() {
            let cmd = play(token, &mut window);
            assert!(session.legal_actions().contains(&cmd), "{token}");
            assert_eq!(session.execute(cmd).unwrap(), shown(&window), "{token}");
        }
        assert!(session.snapshot().won);
        assert!(window.game.is_won());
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
        while window.game.move_count() > 0 {
            window.undo();
            assert_eq!(session.execute(Command::Undo).unwrap(), shown(&window));
        }
        let rewound = session.snapshot();
        assert_eq!(
            rewound,
            Snapshot {
                can_redo: true,
                ..start.clone()
            }
        );
        while window.can_redo() {
            window.redo();
            assert_eq!(session.execute(Command::Redo).unwrap(), shown(&window));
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
