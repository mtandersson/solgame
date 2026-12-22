//! Typed, renderer-free access to Klondike.
//! A snapshot contains only information a player may see on the board.
use crate::klondike_game::KlondikeGame as Game;

use solgame_core::Move;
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
    pub columns: [Vec<VisibleCard>; Game::COLUMN_COUNT],
    pub moves: usize,
    pub can_redo: bool,
    pub won: bool,
}

pub struct Session {
    game: Game,
}

impl Session {
    pub fn new(seed: u64, draw_profile: DrawProfile) -> Self {
        Self {
            game: Game::with_draw_profile(seed, draw_profile),
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        snapshot_of(&self.game)
    }

    /// The same legality check the rules engine uses. No speculation, hidden
    /// cards or unreachable moves are reported.
    pub fn legal_actions(&self) -> Vec<Command> {
        if self.game.is_won() {
            return Vec::new();
        }
        let mut actions = Vec::new();
        if self.game.can_apply(Move::Draw) {
            actions.push(Command::Draw);
        }
        let sources = std::iter::once(Source::Waste)
            .chain(Suit::ALL.map(Source::Foundation))
            .chain((0..Game::COLUMN_COUNT).flat_map(|column| {
                self.game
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
                if self.game.can_apply(Move::Transfer { from, to }) {
                    actions.push(Command::Move { from, to });
                }
            }
        }
        actions
    }

    /// Rejected commands leave the board and history untouched.
    pub fn execute(&mut self, command: Command) -> Result<Snapshot, CommandError> {
        dispatch(&mut self.game, command)?;
        Ok(self.snapshot())
    }
}

fn dispatch(game: &mut Game, command: Command) -> Result<(), CommandError> {
    let mv = match command {
        Command::Draw => game.has_stock().then_some(Move::Draw),
        Command::Move { from, to } => {
            (valid_source(from) && valid_destination(to)).then_some(Move::Transfer { from, to })
        }
        Command::QuickMove(from) => valid_source(from)
            .then(|| game.foundation_move(from))
            .flatten(),
        Command::Undo => return game.undo().then_some(()).ok_or(CommandError::NothingToUndo),
        Command::Redo => return game.redo().then_some(()).ok_or(CommandError::NothingToRedo),
        Command::Restart => {
            *game = Game::with_draw_profile(game.seed(), game.draw_profile());
            return Ok(());
        }
    };
    // A won deal takes no card back.
    match mv {
        Some(mv) if !game.is_won() && game.apply(mv).is_ok() => Ok(()),
        _ => Err(CommandError::IllegalMove),
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generic_table::{GenericTable, Spot};
    use solgame_core::engine::{Game as _, ZoneRole};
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
        snapshot_of(&Game::from_rules(window.game.clone()).unwrap())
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
