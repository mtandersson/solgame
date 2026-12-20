use solgame_app::golf_game::GolfGame;
use solgame_core::golf::{Action, Outcome, Profile};
use std::io::{self, BufRead, Write};

pub const HELP: &str = "Golf: play 1 (or 1), draw (D), legal, show, undo, redo, restart, quit. Columns are 1–7; the last card is exposed.";

fn name(action: Action) -> String {
    match action {
        Action::Draw => "D".into(),
        Action::Play { column } => (column + 1).to_string(),
    }
}

fn show(game: &GolfGame, mut out: impl Write) -> io::Result<()> {
    let suffix = match game.outcome() {
        Outcome::InProgress => "",
        Outcome::Won => " · WON",
        Outcome::Stuck => " · STUCK",
    };
    let view = game.view();
    writeln!(
        out,
        "Golf · Deal {} · Moves {}{suffix}",
        game.seed(),
        game.move_count()
    )?;
    writeln!(
        out,
        "Stock: {} | Waste: {}",
        view.stock_count,
        super::card_name(view.waste_top)
    )?;
    for (i, pile) in view.columns.iter().enumerate() {
        write!(out, "{}:", i + 1)?;
        for &card in pile {
            write!(out, " {}", super::card_name(card))?;
        }
        writeln!(out)?;
    }
    Ok(())
}

pub fn run(seed: u64, input: impl BufRead, mut out: impl Write) -> io::Result<()> {
    let mut table = GolfGame::new(seed, Profile::NonWrapping);
    writeln!(out, "{HELP}")?;
    show(&table, &mut out)?;
    super::command_lines(input, out, |line, out| {
        match line {
            "HELP" => return writeln!(out, "{HELP}"),
            "SHOW" => return show(&table, out),
            "LEGAL" => {
                return writeln!(
                    out,
                    "Legal: {}",
                    table
                        .legal_actions()
                        .into_iter()
                        .map(name)
                        .collect::<Vec<_>>()
                        .join(" ")
                )
            }
            "UNDO" => {
                table.undo();
                return show(&table, out);
            }
            "REDO" => {
                table.redo();
                return show(&table, out);
            }
            "RESTART" => {
                table = GolfGame::new(table.seed(), Profile::NonWrapping);
                return show(&table, out);
            }
            _ => {}
        }
        let action = match line {
            "D" | "DRAW" => Action::Draw,
            line => {
                let Some(column) =
                    super::one_based(line.strip_prefix("PLAY ").unwrap_or(line).trim())
                else {
                    return writeln!(out, "Unknown command. Type help.");
                };
                Action::Play { column }
            }
        };
        match table.apply(action) {
            Ok(()) => show(&table, out),
            Err(error) => writeln!(out, "Rejected: {error:?}"),
        }
    })
}
