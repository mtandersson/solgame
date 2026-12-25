//! The names the player gave to their own rules (#502).
//!
//! A game ID already says which rules it has (see
//! `solgame_core::engine::house_rules`), so this list only decides which of them
//! the library shows and what they are called. Losing it never loses a deal.
use crate::spec_game::SpecGame;
use std::sync::{PoisonError, RwLock};

pub const MAX_NAME: usize = 40;
const HEADER: &str = "solgame-own-rules-v1";
/// Starts a text made to share rules.
const SHARED: &str = "Solgame rules:";
/// Only the start of a pasted text is read.
const MAX_SHARED: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Named {
    pub game: SpecGame,
    /// Empty when the player gave no name; the rules then describe themselves.
    pub name: &'static str,
}

static SAVED: RwLock<Vec<Named>> = RwLock::new(Vec::new());

/// The saved rules, in the order they were added.
pub fn saved() -> Vec<Named> {
    SAVED.read().unwrap_or_else(PoisonError::into_inner).clone()
}

pub fn publish(list: Vec<Named>) {
    *SAVED.write().unwrap_or_else(PoisonError::into_inner) = list;
}

/// The player's name for these rules, if they are saved and have one.
pub fn name(game: SpecGame) -> Option<&'static str> {
    find(game)
        .map(|named| named.name)
        .filter(|name| !name.is_empty())
}

pub fn find(game: SpecGame) -> Option<Named> {
    SAVED
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .find(|named| named.game == game)
        .copied()
}

/// One line of printable text of a limited length.
pub fn clean(name: &str) -> String {
    let line: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let short: String = line.trim().chars().take(MAX_NAME).collect();
    short.trim_end().to_owned()
}

impl Named {
    /// `None` for a built-in game.
    pub fn new(game: SpecGame, name: &str) -> Option<Self> {
        let name = clean(name);
        game.has_own_rules().then(|| Self {
            game,
            name: Box::leak(name.into_boxed_str()),
        })
    }
}

/// The rules as text for another player: a name, the rules in words, and the ID
/// that says it all.
pub fn share(game: SpecGame, name: &str) -> String {
    let title = game.entry().metadata().name;
    let name = clean(name);
    let first = if name.is_empty() { title } else { &name };
    format!("{SHARED} {first}\n{title}\n{}\n", game.id())
}

/// The first rules in a pasted text, with the name they were given.
pub fn received(text: &str) -> Option<(SpecGame, String)> {
    let text = text.get(..MAX_SHARED).unwrap_or(text);
    let game = text
        .split_whitespace()
        .filter(|word| word.len() <= 64)
        .filter_map(|word| SpecGame::from_id(word.trim_matches(['`', '"', '(', ')', ',', '.'])))
        .find(|game| game.has_own_rules())?;
    let name = text
        .lines()
        .find_map(|line| line.split_once(SHARED))
        .map(|(_, name)| clean(name))
        // Rules without a name describe themselves.
        .filter(|name| name != &clean(game.entry().metadata().name))
        .unwrap_or_default();
    Some((game, name))
}

/// The list in a file, and the lines that this build does not understand. They
/// are written back, since another build may. `None` for any other file format.
pub fn decode(text: &str) -> Option<(Vec<Named>, Vec<String>)> {
    let mut lines = text.lines();
    match lines.next() {
        None => return Some(Default::default()),
        Some(HEADER) => (),
        Some(_) => return None,
    }
    let (mut list, mut unknown) = (Vec::<Named>::new(), Vec::new());
    for line in lines.filter(|line| !line.is_empty()) {
        let named = line
            .split_once('\t')
            .and_then(|(id, name)| Named::new(SpecGame::from_id(id)?, name));
        match named {
            Some(named) if list.iter().any(|other| other.game == named.game) => (),
            Some(named) => list.push(named),
            None => unknown.push(line.to_owned()),
        }
    }
    Some((list, unknown))
}

pub fn encode(list: &[Named], unknown: &[String]) -> String {
    let mut text = format!("{HEADER}\n");
    for named in list {
        text.push_str(&format!("{}\t{}\n", named.game.id(), named.name));
    }
    for line in unknown {
        text.push_str(line);
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(id: &str) -> SpecGame {
        SpecGame::from_id(id).unwrap()
    }

    #[test]
    fn shared_rules_come_back_with_their_name() {
        let own = game("klondike-draw1--d2-r1-c8-p2");
        for name in ["Mormors regler", ""] {
            let text = share(own, name);
            assert!(
                text.contains("2 decks, 8 columns, draw 2, 1 redeal"),
                "{text}"
            );
            assert_eq!(received(&text), Some((own, name.to_owned())));
            let mail = format!(
                "Hej! Prova den här:\r\n\r\n> {}",
                text.replace('\n', "\r\n")
            );
            assert_eq!(received(&mail).map(|found| found.0), Some(own));
        }
        assert_eq!(
            received("try `freecell--ek`."),
            Some((game("freecell--ek"), String::new()))
        );
        for text in [
            "",
            "klondike-draw1",
            "klondike-draw1--d99",
            &"å".repeat(5000),
        ] {
            assert_eq!(received(text), None);
        }
    }

    #[test]
    fn the_list_round_trips_and_keeps_lines_from_other_builds() {
        let list = vec![
            Named::new(game("klondike-draw1--d2"), "  Mormors\tregler å  ").unwrap(),
            Named::new(game("freecell--ek"), "Kings only").unwrap(),
        ];
        assert_eq!(list[0].name, "Mormors regler å");
        let unknown = vec!["future-game--z9\tLater".to_owned()];
        let text = encode(&list, &unknown);
        assert_eq!(decode(&text), Some((list, unknown)));
        assert_eq!(decode(""), Some(Default::default()));
        assert_eq!(decode("something else\n"), None);
        assert_eq!(Named::new(game("alaska"), "Mine"), None);
        let unnamed = vec![Named::new(game("freecell--ek"), " \n").unwrap()];
        assert_eq!(unnamed[0].name, "");
        assert_eq!(decode(&encode(&unnamed, &[])), Some((unnamed, vec![])));
        let long = Named::new(game("freecell--ek"), &"å".repeat(200)).unwrap();
        assert_eq!(long.name.chars().count(), MAX_NAME);
    }
}
