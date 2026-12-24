use solgame_core::engine::{registry, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole};
use std::io::{self, BufRead, Write};

pub const HELP: &str = "Registry mode: legal lists numbered moves, play N applies a listed move, show, undo, redo, restart, help, quit. Re-list after every board change.";

pub fn list(mut out: impl Write) -> io::Result<()> {
    for entry in registry::entries() {
        writeln!(out, "{}\t{}", entry.id().as_str(), entry.metadata().name)?;
    }
    Ok(())
}

fn show(game: &RuleGame, mut out: impl Write) -> io::Result<()> {
    let suffix = match game.outcome() {
        Outcome::Playing => "",
        Outcome::Won => " · WON",
        Outcome::Stuck => " · STUCK",
    };
    writeln!(
        out,
        "{} · Deal {} · Moves {}{suffix}",
        game.spec().id.as_str(),
        game.seed(),
        game.move_count()
    )?;
    for zone in game.view().zones {
        write!(
            out,
            "Z{} {} [{}]",
            zone.id.index(),
            zone.name,
            zone.cards.len()
        )?;
        if zone.role != ZoneRole::Stock {
            for card in zone.cards {
                if card.face_up {
                    write!(out, " {}", super::card_name(card.card))?;
                } else {
                    write!(out, " ##")?;
                }
            }
        }
        writeln!(out)?;
    }
    Ok(())
}

fn label(game: &RuleGame, action: Action) -> String {
    let zone = |id: ZoneId| format!("Z{}", id.index());
    match action {
        Action::Draw => "draw".into(),
        Action::TurnLastReserve(z) => format!("turn last reserve card at {}", zone(z)),
        Action::TurnUp(z) => format!("turn up {}", zone(z)),
        Action::Fill => "fill grid".into(),
        Action::Redeal => "redeal loose cards".into(),
        Action::DealRow => "deal row".into(),
        // A forced Clock move contains the as-yet-hidden rank in its target.
        // Leave the actual typed action in the numbered list, not in the text.
        Action::Move { .. } if game.spec().clock.is_some() => "reveal current Clock card".into(),
        Action::Move { from, to, count } => format!("move {} > {} ({count})", zone(from), zone(to)),
        Action::CompoundMove { from, to, count } => {
            format!("compound move {} > {} ({count})", zone(from), zone(to))
        }
        Action::ExtractBuried { from, index, to } => {
            format!(
                "buried draw {} card {} > {}",
                zone(from),
                index + 1,
                zone(to)
            )
        }
        Action::Remove(z) => format!("remove {}", zone(z)),
        Action::Pair(a, b) => format!("pair {} + {}", zone(a), zone(b)),
        Action::RemoveGroup(group) => format!(
            "remove group {}",
            group
                .as_slice()
                .iter()
                .map(|&id| zone(id))
                .collect::<Vec<_>>()
                .join(" + ")
        ),
    }
}

pub fn run(id: &str, seed: u64, input: impl BufRead, mut out: impl Write) -> io::Result<()> {
    let entry = registry::lookup_str(id).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Unknown registry game ID; run --list-games.",
        )
    })?;
    let start = || entry.start(seed).map_err(io::Error::other);
    let mut game = start()?;
    // The last explicitly printed choices; never silently renumber a user's action.
    let mut choices = Vec::new();
    writeln!(out, "{HELP}")?;
    show(&game, &mut out)?;
    super::command_lines(input, out, |line, out| {
        match line {
            "HELP" => return writeln!(out, "{HELP}"),
            "SHOW" => return show(&game, out),
            "LEGAL" => {
                choices = game.legal_actions();
                writeln!(out, "Legal:")?;
                for (i, &action) in choices.iter().enumerate() {
                    writeln!(out, "{}: {}", i + 1, label(&game, action))?;
                }
                return Ok(());
            }
            "UNDO" if game.undo() => {
                choices.clear();
                return show(&game, out);
            }
            "UNDO" => return writeln!(out, "Rejected: Nothing to undo."),
            "REDO" if game.redo() => {
                choices.clear();
                return show(&game, out);
            }
            "REDO" => return writeln!(out, "Rejected: Nothing to redo."),
            "RESTART" => {
                game = start()?;
                choices.clear();
                return show(&game, out);
            }
            _ => {}
        }
        let Some(index) = super::one_based(line.strip_prefix("PLAY ").unwrap_or(line).trim())
        else {
            return writeln!(out, "Unknown command. Type help.");
        };
        let Some(&action) = choices.get(index) else {
            return writeln!(out, "Rejected: No such current legal choice. Type legal.");
        };
        match game.apply(action) {
            Ok(_) => {
                choices.clear();
                show(&game, out)
            }
            Err(error) => writeln!(out, "Rejected: {error}"),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::clock::clock;

    #[test]
    fn clock_reveal_does_not_name_the_hidden_rank_derived_destination() {
        let mut destinations = std::collections::BTreeSet::new();
        for seed in 0..8 {
            let game = RuleGame::new(clock(), seed).unwrap();
            let [action @ Action::Move { to, .. }] = game.legal_actions()[..] else {
                panic!("Clock starts with exactly one forced reveal");
            };
            destinations.insert(to.index());
            assert_eq!(label(&game, action), "reveal current Clock card");
        }
        assert!(
            destinations.len() > 1,
            "the test must cover different hidden ranks"
        );
    }
}
