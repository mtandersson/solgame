use super::{card_name, one_based, suit, suit_name};
use solgame_app::freecell_session::{Command, Move, Pile, Session};
use solgame_core::Suit;
use std::io::{self, BufRead, Write};

pub const HELP:&str="FreeCell: 1>F1, F1>2, 3.2>7, quick 3, undo, redo, restart, legal, show, quit. F1-F4 are cells; C/D/H/S are foundations. Columns and card positions are one-based (top shown last).";

fn pile(text: &str) -> Option<Pile> {
    if let Some(s) = suit(text) {
        return Some(Pile::Foundation(s));
    }
    if let Some(cell) = text.strip_prefix('F') {
        return one_based(cell).map(Pile::Cell);
    }
    one_based(text).map(Pile::Column)
}

fn parse(line: &str, session: &Session) -> Option<Command> {
    match line {
        "UNDO" => Some(Command::Undo),
        "REDO" => Some(Command::Redo),
        "RESTART" => Some(Command::Restart),
        _ => {
            if let Some(src) = line.strip_prefix("QUICK ") {
                return pile(src.trim()).map(Command::Quick);
            }
            let (src, dst) = line.split_once('>')?;
            let (from, count) = if let Some((col, index)) = src.trim().split_once('.') {
                let i = one_based(col)?;
                let count = session
                    .columns()
                    .get(i)?
                    .len()
                    .checked_sub(one_based(index)?)?;
                (Pile::Column(i), count)
            } else {
                (pile(src.trim())?, 1)
            };
            Some(Command::Transfer(Move {
                from,
                count,
                to: pile(dst.trim())?,
            }))
        }
    }
}
fn label(pile: Pile) -> String {
    match pile {
        Pile::Column(i) => (i + 1).to_string(),
        Pile::Cell(i) => format!("F{}", i + 1),
        Pile::Foundation(s) => suit_name(s).into(),
    }
}
fn name(m: Move, session: &Session) -> String {
    let mut from = label(m.from);
    if let Pile::Column(i) = m.from {
        if m.count > 1 {
            from.push_str(&format!(".{}", session.columns()[i].len() + 1 - m.count));
        }
    }
    format!("{from}>{}", label(m.to))
}
fn show(s: &Session, out: &mut impl Write) -> io::Result<()> {
    writeln!(
        out,
        "FreeCell · Deal {} · Moves {}{}",
        s.seed(),
        s.moves(),
        if s.won() { " · WON" } else { "" }
    )?;
    write!(out, "Cells:")?;
    for (i, c) in s.cells().iter().enumerate() {
        write!(out, " F{}={}", i + 1, c.map_or("-".into(), card_name))?;
    }
    write!(out, " | Foundations:")?;
    for suit in Suit::ALL {
        write!(
            out,
            " {}={}",
            suit_name(suit),
            s.foundation(suit).map_or("-".into(), card_name)
        )?;
    }
    writeln!(out)?;
    for (i, col) in s.columns().iter().enumerate() {
        write!(out, "{}:", i + 1)?;
        for &card in col {
            write!(out, " {}", card_name(card))?;
        }
        writeln!(out)?;
    }
    Ok(())
}

pub fn run(seed: u64, input: impl BufRead, mut out: impl Write) -> io::Result<()> {
    let mut session = Session::new(seed);
    writeln!(out, "{HELP}")?;
    show(&session, &mut out)?;
    out.flush()?;
    for line in input.lines() {
        let line = line?.trim().to_ascii_uppercase();
        match line.as_str() {
            "" => continue,
            "QUIT" => break,
            "HELP" => writeln!(out, "{HELP}")?,
            "SHOW" => show(&session, &mut out)?,
            "LEGAL" => writeln!(
                out,
                "Legal: {}",
                session
                    .legal_actions()
                    .into_iter()
                    .map(|m| name(m, &session))
                    .collect::<Vec<_>>()
                    .join(" ")
            )?,
            other => match parse(other, &session).map(|cmd| session.execute(cmd)) {
                Some(Ok(())) => show(&session, &mut out)?,
                Some(Err(e)) => writeln!(out, "Rejected: {e:?}")?,
                None => writeln!(out, "Unknown command. Type help.")?,
            },
        }
        out.flush()?;
    }
    Ok(())
}
#[test]
fn all_listed_moves_round_trip_through_the_parser() {
    let mut s = Session::new(1);
    for _ in 0..30 {
        let moves = s.legal_actions();
        for &m in &moves {
            assert!(matches!(parse(&name(m,&s),&s),Some(Command::Transfer(action)) if action==m));
        }
        let Some(m) = moves.last() else {
            break;
        };
        s.execute(Command::Transfer(*m)).unwrap();
    }
}
