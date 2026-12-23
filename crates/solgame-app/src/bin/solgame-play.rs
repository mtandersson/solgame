//! Terminal client for native controllers; no display needed.
#[path = "solgame-play/forty_thieves.rs"]
mod forty_thieves;
#[path = "solgame-play/freecell.rs"]
mod freecell;
#[path = "solgame-play/golf.rs"]
mod golf;
#[path = "solgame-play/registry.rs"]
mod registry;
use solgame_app::session::{
    Card, Command, Destination, DrawProfile, Session, Source, Suit, VisibleCard,
};
use std::io::{self, BufRead, Write};

const HELP: &str = "Commands: draw (D), W>H, 3.2>7, quick 3.2, undo, redo, restart, legal, show, quit. C/D/H/S are foundations; W is waste. Columns and card positions are one-based (top shown last).";

fn suit(s: &str) -> Option<Suit> {
    Some(match s {
        "C" => Suit::Clubs,
        "D" => Suit::Diamonds,
        "H" => Suit::Hearts,
        "S" => Suit::Spades,
        _ => return None,
    })
}

fn one_based(s: &str) -> Option<usize> {
    s.parse::<usize>().ok()?.checked_sub(1)
}

fn source(s: &str, session: &Session) -> Option<Source> {
    if s == "W" {
        return Some(Source::Waste);
    }
    if let Some(suit) = suit(s) {
        return Some(Source::Foundation(suit));
    }
    let snapshot = session.snapshot();
    let (column, index) = s
        .split_once('.')
        .map_or((s, None), |(col, i)| (col, Some(i)));
    let column = one_based(column)?;
    let cards = snapshot.columns.get(column)?;
    let index = match index {
        Some(i) => one_based(i)?,
        None => cards.len().checked_sub(1)?,
    };
    Some(Source::Tableau { column, index })
}

fn destination(s: &str) -> Option<Destination> {
    suit(s)
        .map(Destination::Foundation)
        .or_else(|| one_based(s).map(Destination::Tableau))
}

fn card_name(card: Card) -> String {
    let rank = match card.rank.value() {
        1 => "A".to_owned(),
        11 => "J".to_owned(),
        12 => "Q".to_owned(),
        13 => "K".to_owned(),
        100 => "Joker-".to_owned(),
        rank => rank.to_string(),
    };
    format!("{rank}{}", suit_name(card.suit))
}

fn suit_name(suit: Suit) -> &'static str {
    match suit {
        Suit::Clubs => "C",
        Suit::Diamonds => "D",
        Suit::Hearts => "H",
        Suit::Spades => "S",
    }
}

fn show(session: &Session, mut out: impl Write) -> io::Result<()> {
    let view = session.snapshot();
    writeln!(
        out,
        "Deal {} · Draw {} · Moves {}{}",
        view.seed,
        if view.draw_profile == DrawProfile::One {
            1
        } else {
            3
        },
        view.moves,
        if view.won { " · WON" } else { "" }
    )?;
    writeln!(
        out,
        "Stock: {} | Waste: {}",
        view.stock_count,
        view.waste_visible
            .into_iter()
            .map(card_name)
            .collect::<Vec<_>>()
            .join(" ")
    )?;
    write!(out, "Foundations:")?;
    for (suit, pile) in Suit::ALL.into_iter().zip(view.foundations) {
        write!(
            out,
            " {}={}",
            suit_name(suit),
            pile.top.map_or("-".to_owned(), card_name)
        )?;
    }
    writeln!(out)?;
    for (i, pile) in view.columns.iter().enumerate() {
        write!(out, "{}:", i + 1)?;
        for card in pile {
            match card {
                VisibleCard::Hidden => write!(out, " ##")?,
                VisibleCard::FaceUp(card) => write!(out, " {}", card_name(*card))?,
            }
        }
        writeln!(out)?;
    }
    Ok(())
}

fn action_name(command: Command) -> String {
    match command {
        Command::Draw => "D".to_owned(),
        Command::Move { from, to } => {
            let from = match from {
                Source::Waste => "W".to_owned(),
                Source::Foundation(suit) => suit_name(suit).to_owned(),
                Source::Tableau { column, index } => format!("{}.{}", column + 1, index + 1),
            };
            let to = match to {
                Destination::Foundation(suit) => suit_name(suit).to_owned(),
                Destination::Tableau(col) => (col + 1).to_string(),
            };
            format!("{from}>{to}")
        }
        _ => unreachable!("only legal board actions are listed"),
    }
}

fn command_lines(
    input: impl BufRead,
    mut out: impl Write,
    mut command: impl FnMut(&str, &mut dyn Write) -> io::Result<()>,
) -> io::Result<()> {
    out.flush()?;
    for line in input.lines() {
        let line = line?.trim().to_ascii_uppercase();
        match line.as_str() {
            "" => continue,
            "QUIT" => break,
            line => command(line, &mut out)?,
        }
        out.flush()?;
    }
    Ok(())
}

fn run(mut session: Session, input: impl BufRead, mut out: impl Write) -> io::Result<()> {
    writeln!(out, "{HELP}")?;
    show(&session, &mut out)?;
    out.flush()?;
    for line in input.lines() {
        let line = line?.trim().to_ascii_uppercase();
        let command = match line.as_str() {
            "" => continue,
            "QUIT" => break,
            "SHOW" => {
                show(&session, &mut out)?;
                out.flush()?;
                continue;
            }
            "HELP" => {
                writeln!(out, "{HELP}")?;
                out.flush()?;
                continue;
            }
            "LEGAL" => {
                let names = session
                    .legal_actions()
                    .into_iter()
                    .map(action_name)
                    .collect::<Vec<_>>();
                writeln!(out, "Legal: {}", names.join(" "))?;
                out.flush()?;
                continue;
            }
            "D" | "DRAW" => Some(Command::Draw),
            "UNDO" => Some(Command::Undo),
            "REDO" => Some(Command::Redo),
            "RESTART" => Some(Command::Restart),
            other => {
                if let Some(s) = other.strip_prefix("QUICK ") {
                    source(s.trim(), &session).map(Command::QuickMove)
                } else {
                    other.split_once('>').and_then(|(from, to)| {
                        Some(Command::Move {
                            from: source(from.trim(), &session)?,
                            to: destination(to.trim())?,
                        })
                    })
                }
            }
        };
        match command.map(|cmd| session.execute(cmd)) {
            Some(Ok(_)) => show(&session, &mut out)?,
            Some(Err(error)) => writeln!(out, "Rejected: {error:?}")?,
            None => writeln!(out, "Unknown command. Type help.")?,
        }
        out.flush()?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let mut seed = 5;
    enum Game {
        Klondike,
        FreeCell,
        FortyThieves,
        Golf,
        Registry(String),
    }
    let mut game = Game::Klondike;
    let mut draw = None;
    let mut list_games = false;
    let mut selected_game = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--list-games" => list_games = true,
            "--game-id" if !selected_game => {
                selected_game = true;
                game = Game::Registry(
                    args.next()
                        .filter(|id| !id.starts_with('-'))
                        .ok_or_else(usage)?,
                );
            }
            "--game" if !selected_game => {
                selected_game = true;
                game = match args.next().as_deref() {
                    Some("freecell") => Game::FreeCell,
                    Some("klondike") => Game::Klondike,
                    Some("forty-thieves") => Game::FortyThieves,
                    Some("golf") => Game::Golf,
                    _ => return Err(usage()),
                }
            }
            "--seed" => {
                seed = args
                    .next()
                    .and_then(|arg| arg.parse().ok())
                    .ok_or_else(usage)?
            }
            "--draw" => {
                draw = Some(match args.next().as_deref() {
                    Some("1") => DrawProfile::One,
                    Some("3") => DrawProfile::Three,
                    _ => return Err(usage()),
                });
            }
            "--help" => {
                println!(
                    "{}\n{HELP}\n{}\n{}\n{}\n{}",
                    usage(),
                    freecell::HELP,
                    forty_thieves::HELP,
                    golf::HELP,
                    registry::HELP
                );
                return Ok(());
            }
            _ => return Err(usage()),
        }
    }
    if list_games {
        if selected_game || draw.is_some() {
            return Err(usage());
        }
        return registry::list(io::stdout().lock());
    }
    match game {
        Game::Klondike => run(
            Session::new(seed, draw.unwrap_or(DrawProfile::One)),
            io::stdin().lock(),
            io::stdout().lock(),
        ),
        Game::FreeCell if draw.is_none() => {
            freecell::run(seed, io::stdin().lock(), io::stdout().lock())
        }
        Game::FortyThieves if draw.is_none() => {
            forty_thieves::run(seed, io::stdin().lock(), io::stdout().lock())
        }
        Game::Golf if draw.is_none() => golf::run(seed, io::stdin().lock(), io::stdout().lock()),
        Game::Registry(id) if draw.is_none() => {
            registry::run(&id, seed, io::stdin().lock(), io::stdout().lock())
        }
        _ => Err(usage()),
    }
}

fn usage() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "usage: solgame-play [--game klondike|freecell|forty-thieves|golf] [--seed N] [--draw 1|3]\n       solgame-play --list-games\n       solgame-play --game-id ID [--seed N]",
    )
}
