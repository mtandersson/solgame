use solgame_app::generic_table::GenericTable;
use solgame_core::engine::{
    forty_thieves::FORTY_THIEVES, Action, Game as _, Outcome, ZoneId, ZoneRole,
};
use std::io::{self, BufRead, Write};

pub const HELP: &str = "Forty Thieves: draw (D), 1>F1, W>10, undo, redo, restart, legal, show, quit. F1–F8 are the foundations; W is waste. Columns are 1–10, top shown last.";

struct Piles {
    stock: ZoneId,
    waste: ZoneId,
    foundations: Vec<ZoneId>,
    columns: Vec<ZoneId>,
}

impl Piles {
    fn new(table: &GenericTable) -> io::Result<Self> {
        let spec = table.game.spec();
        let pile = |role| {
            spec.first_of(role)
                .ok_or_else(|| io::Error::other("Missing Forty Thieves pile"))
        };
        Ok(Self {
            stock: pile(ZoneRole::Stock)?,
            waste: pile(ZoneRole::Waste)?,
            foundations: spec.zones_of(ZoneRole::Foundation),
            columns: spec.zones_of(ZoneRole::Tableau),
        })
    }

    fn parse(&self, alias: &str) -> Option<ZoneId> {
        let alias = alias.trim();
        if alias == "W" {
            return Some(self.waste);
        }
        if let Some(number) = alias.strip_prefix('F') {
            return self.foundations.get(super::one_based(number)?).copied();
        }
        self.columns.get(super::one_based(alias)?).copied()
    }

    fn alias(&self, id: ZoneId) -> io::Result<String> {
        if id == self.waste {
            return Ok("W".into());
        }
        if let Some(i) = self.foundations.iter().position(|&pile| pile == id) {
            return Ok(format!("F{}", i + 1));
        }
        if let Some(i) = self.columns.iter().position(|&pile| pile == id) {
            return Ok((i + 1).to_string());
        }
        Err(io::Error::other("Unexpected Forty Thieves move zone"))
    }
}

fn show(table: &GenericTable, piles: &Piles, mut out: impl Write) -> io::Result<()> {
    let game = &table.game;
    let suffix = match game.outcome() {
        Outcome::Playing => "",
        Outcome::Won => " · WON",
        Outcome::Stuck => " · STUCK",
    };
    writeln!(
        out,
        "Forty Thieves · Deal {} · Moves {}{suffix}",
        game.seed(),
        game.move_count()
    )?;
    let top = |id| {
        game.zone(id)
            .last()
            .filter(|card| card.face_up)
            .map_or_else(|| "-".into(), |card| super::card_name(card.card))
    };
    writeln!(
        out,
        "Stock: {} | Waste: {}",
        game.zone(piles.stock).len(),
        top(piles.waste)
    )?;
    write!(out, "Foundations:")?;
    for (i, &id) in piles.foundations.iter().enumerate() {
        write!(out, " F{}={}", i + 1, top(id))?;
    }
    writeln!(out)?;
    for (i, &id) in piles.columns.iter().enumerate() {
        write!(out, "{}:", i + 1)?;
        for card in game.zone(id) {
            if card.face_up {
                write!(out, " {}", super::card_name(card.card))?;
            } else {
                write!(out, " ##")?;
            }
        }
        writeln!(out)?;
    }
    Ok(())
}

pub fn run(seed: u64, input: impl BufRead, mut out: impl Write) -> io::Result<()> {
    let mut table = GenericTable::new(FORTY_THIEVES, seed)?;
    let piles = Piles::new(&table)?;
    writeln!(out, "{HELP}")?;
    show(&table, &piles, &mut out)?;
    out.flush()?;
    for line in input.lines() {
        let line = line?.trim().to_ascii_uppercase();
        let action = match line.as_str() {
            "" => continue,
            "QUIT" => break,
            "HELP" => {
                writeln!(out, "{HELP}")?;
                None
            }
            "SHOW" => {
                show(&table, &piles, &mut out)?;
                None
            }
            "LEGAL" => {
                let names = table
                    .game
                    .legal_actions()
                    .into_iter()
                    .map(|action| match action {
                        Action::Draw => Ok("D".into()),
                        Action::Move { from, to, count: 1 } => {
                            Ok(format!("{}>{}", piles.alias(from)?, piles.alias(to)?))
                        }
                        _ => Err(io::Error::other("Unexpected Forty Thieves action")),
                    })
                    .collect::<io::Result<Vec<String>>>()?;
                writeln!(out, "Legal: {}", names.join(" "))?;
                None
            }
            "UNDO" => {
                table.undo();
                show(&table, &piles, &mut out)?;
                None
            }
            "REDO" => {
                table.redo();
                show(&table, &piles, &mut out)?;
                None
            }
            "RESTART" => {
                table = GenericTable::new(FORTY_THIEVES, seed)?;
                show(&table, &piles, &mut out)?;
                None
            }
            "D" | "DRAW" => Some(Action::Draw),
            _ => {
                let action = line.split_once('>').and_then(|(from, to)| {
                    Some(Action::Move {
                        from: piles.parse(from)?,
                        to: piles.parse(to)?,
                        count: 1,
                    })
                });
                if action.is_none() {
                    writeln!(out, "Unknown command. Type help.")?;
                }
                action
            }
        };
        if let Some(action) = action {
            match table.execute(action) {
                Ok(()) => show(&table, &piles, &mut out)?,
                Err(error) => writeln!(out, "Rejected: {error:?}")?,
            }
        }
        out.flush()?;
    }
    Ok(())
}
