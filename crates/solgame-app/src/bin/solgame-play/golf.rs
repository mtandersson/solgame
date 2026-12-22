use solgame_core::engine::{
    golf::GOLF_NON_WRAPPING, registry, Action, Game as _, IllegalMove, Outcome, RuleGame, ZoneId,
    ZoneRole,
};
use std::io::{self, BufRead, Write};

pub const HELP: &str = "Golf: play 1 (or 1), draw (D), legal, show, undo, redo, restart, quit. Columns are 1–7; the last card is exposed.";

fn deal(seed: u64) -> RuleGame {
    registry::lookup_str(GOLF_NON_WRAPPING)
        .and_then(|entry| entry.start(seed).ok())
        .expect("Golf is a registered game")
}

fn zone(game: &RuleGame, role: ZoneRole) -> ZoneId {
    game.spec().first_of(role).expect("Golf has this pile")
}

/// The move that plays the exposed card of a column.
fn play(game: &RuleGame, column: usize) -> Option<Action> {
    Some(Action::Move {
        from: *game.spec().zones_of(ZoneRole::Tableau).get(column)?,
        count: 1,
        to: zone(game, ZoneRole::Waste),
    })
}

fn legal(game: &RuleGame) -> String {
    let columns = game.spec().zones_of(ZoneRole::Tableau).len();
    (0..columns)
        .filter(|&column| play(game, column).is_some_and(|a| game.can_apply(a)))
        .map(|column| (column + 1).to_string())
        .chain(game.can_apply(Action::Draw).then(|| "D".into()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Why a move was refused, in Golf's words.
fn reason(error: IllegalMove, action: Action) -> &'static str {
    match error {
        IllegalMove::GameOver => "Won",
        IllegalMove::Empty if action == Action::Draw => "EmptyStock",
        IllegalMove::NoStock | IllegalMove::NoRedeals => "EmptyStock",
        IllegalMove::Empty => "EmptyColumn",
        IllegalMove::UnknownZone => "InvalidColumn",
        _ => "NotAdjacent",
    }
}

fn show(game: &RuleGame, mut out: impl Write) -> io::Result<()> {
    let suffix = match game.outcome() {
        Outcome::Playing => "",
        Outcome::Won => " · WON",
        Outcome::Stuck => " · STUCK",
    };
    writeln!(
        out,
        "Golf · Deal {} · Moves {}{suffix}",
        game.seed(),
        game.move_count()
    )?;
    let waste = game.zone(zone(game, ZoneRole::Waste));
    writeln!(
        out,
        "Stock: {} | Waste: {}",
        game.zone(zone(game, ZoneRole::Stock)).len(),
        waste
            .last()
            .map_or("-".into(), |c| super::card_name(c.card))
    )?;
    for (i, pile) in game.spec().zones_of(ZoneRole::Tableau).iter().enumerate() {
        write!(out, "{}:", i + 1)?;
        for card in game.zone(*pile) {
            write!(out, " {}", super::card_name(card.card))?;
        }
        writeln!(out)?;
    }
    Ok(())
}

pub fn run(seed: u64, input: impl BufRead, mut out: impl Write) -> io::Result<()> {
    let mut game = deal(seed);
    writeln!(out, "{HELP}")?;
    show(&game, &mut out)?;
    super::command_lines(input, out, |line, out| {
        match line {
            "HELP" => return writeln!(out, "{HELP}"),
            "SHOW" => return show(&game, out),
            "LEGAL" => return writeln!(out, "Legal: {}", legal(&game)),
            "UNDO" => {
                game.undo();
                return show(&game, out);
            }
            "REDO" => {
                game.redo();
                return show(&game, out);
            }
            "RESTART" => {
                game = deal(seed);
                return show(&game, out);
            }
            _ => {}
        }
        let action = match line {
            "D" | "DRAW" => Some(Action::Draw),
            line => {
                let Some(column) =
                    super::one_based(line.strip_prefix("PLAY ").unwrap_or(line).trim())
                else {
                    return writeln!(out, "Unknown command. Type help.");
                };
                play(&game, column)
            }
        };
        let Some(action) = action else {
            return writeln!(out, "Rejected: InvalidColumn");
        };
        match game.apply(action) {
            Ok(_) => show(&game, out),
            Err(error) => writeln!(out, "Rejected: {}", reason(error, action)),
        }
    })
}
