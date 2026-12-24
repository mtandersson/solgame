//! The current game as text for a bug report or a chat (#798).
//!
//! Read-only: it never touches the rules. Face-down cards are listed in square
//! brackets, because the deal number already determines them.
use solgame_app::history::{AttemptId, Win};
use solgame_core::engine::{save::SaveGame, CardState, RuleGame, ZoneId};
use solgame_core::{Card, Rank, Suit};
use std::fmt::Write as _;

/// What the engine does not know about the game on the table.
pub struct Context<'a> {
    pub title: &'a str,
    pub progress: Win,
    /// Options and window facts, one line each.
    pub settings: Vec<String>,
}

fn card_name(card: Card) -> String {
    if card.is_joker() {
        return if card.suit.is_red() {
            "Joker-red"
        } else {
            "Joker-black"
        }
        .into();
    }
    let rank = match card.rank {
        Rank::Ace => "A".to_owned(),
        Rank::Jack => "J".to_owned(),
        Rank::Queen => "Q".to_owned(),
        Rank::King => "K".to_owned(),
        number => (number as u8).to_string(),
    };
    let suit = match card.suit {
        Suit::Clubs => 'C',
        Suit::Diamonds => 'D',
        Suit::Hearts => 'H',
        Suit::Spades => 'S',
    };
    format!("{rank}{suit}")
}

/// Cards that the player has to remember stay unnamed.
fn pile(cards: &[CardState], memory: bool) -> String {
    if cards.is_empty() {
        return "empty".into();
    }
    cards
        .iter()
        .map(|state| {
            if memory && !state.face_up {
                return "[?]".into();
            }
            let name = card_name(state.card);
            if state.face_up {
                name
            } else {
                format!("[{name}]")
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Standard base64, so `base64 -d` turns the last line back into a save file.
fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let at = |i: usize| u32::from(chunk.get(i).copied().unwrap_or(0));
        let bits = at(0) << 16 | at(1) << 8 | at(2);
        for digit in 0..4 {
            out.push(if digit <= chunk.len() {
                char::from(DIGITS[(bits >> (18 - 6 * digit) & 63) as usize])
            } else {
                '='
            });
        }
    }
    out
}

/// The deal and its moves in the save format. A fresh attempt id keeps the
/// player's own out of the text and still lets the app resume the file.
fn replay_data(save: Result<SaveGame, String>) -> Result<String, String> {
    let mut save = save?;
    save.attempt = AttemptId::new().to_bytes();
    save.encode()
        .map(|bytes| base64(&bytes))
        .map_err(|e| e.to_string())
}

pub fn report(game: &RuleGame, save: Result<SaveGame, String>, context: &Context) -> String {
    let deal = game.deal_id();
    let progress = context.progress;
    let mut out = format!(
        "Solgame {} ({})\n",
        env!("CARGO_PKG_VERSION"),
        env!("SOLGAME_COMMIT")
    );
    let mut line = |text: std::fmt::Arguments| {
        out.write_fmt(text).expect("writing to a string");
        out.push('\n');
    };
    line(format_args!(
        "Game: {} ({})",
        context.title,
        deal.game.as_str()
    ));
    line(format_args!(
        "Deal: #{} (rules {}, shuffle {})",
        deal.seed, deal.rules_revision, deal.shuffle_revision
    ));
    line(format_args!(
        "State: {}",
        if game.is_won() {
            "won"
        } else if game.is_stuck() {
            "stuck, no useful moves left"
        } else {
            "playing"
        }
    ));
    line(format_args!(
        "Moves: {} · Time: {}",
        progress.moves,
        crate::chrome::clock(progress.elapsed_ms)
    ));
    if let Some(score) = progress.score {
        line(format_args!("Score: {}", score.label()));
    }
    if game.redeals_used() > 0 {
        line(format_args!("Redeals used: {}", game.redeals_used()));
    }
    for setting in &context.settings {
        line(format_args!("{setting}"));
    }
    line(format_args!(
        "\nPiles, bottom card first. [Brackets] are face down."
    ));
    for (index, zone) in game.spec().zones.iter().enumerate() {
        let cards = game.zone(ZoneId(index as u16));
        line(format_args!(
            "{} ({}): {}",
            zone.name,
            cards.len(),
            pile(cards, game.spec().is_memory())
        ));
    }
    match replay_data(save) {
        Ok(data) => line(format_args!("\nReplay (base64 save): {data}")),
        Err(why) => line(format_args!("\nReplay: not available ({why})")),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_app::generic_table::GenericTable;
    use solgame_app::history::History;
    use solgame_core::engine::{registry, Game as _};

    fn progress(moves: u64) -> Win {
        let mut win = GenericTable::new("forty-thieves", 1).unwrap().progress();
        win.moves = moves;
        win.elapsed_ms = 83_000;
        win
    }

    fn context(moves: u64) -> Context<'static> {
        Context {
            title: "Test game",
            progress: progress(moves),
            settings: vec!["Auto: On".into()],
        }
    }

    /// Decode what a reader of the report would paste into `base64 -d`.
    fn unbase64(text: &str) -> Vec<u8> {
        let digit = |c: u8| match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => panic!("not a base64 digit"),
        };
        let mut out = Vec::new();
        for chunk in text.trim_end_matches('=').as_bytes().chunks(4) {
            let bits = chunk
                .iter()
                .fold(0u32, |bits, &c| bits << 6 | u32::from(digit(c)))
                << (6 * (4 - chunk.len()));
            out.extend(&bits.to_be_bytes()[1..chunk.len()]);
        }
        out
    }

    #[test]
    fn base64_matches_the_standard_vectors() {
        for (plain, coded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(plain.as_bytes()), coded);
            assert_eq!(unbase64(coded), plain.as_bytes());
        }
    }

    #[test]
    fn every_game_lists_each_card_once_and_replays_to_the_same_position() {
        for entry in registry::entries() {
            let mut game = entry.start(42).unwrap();
            let mut save = SaveGame::new(game.deal_id());
            save.attempt = b"private-attempt".to_vec();
            for turn in 0..12 {
                let legal = game.legal_actions();
                let Some(&action) = legal.get(turn * 7 % legal.len().max(1)) else {
                    break;
                };
                let before = game.clone();
                game.apply(action).unwrap();
                if game.is_won() {
                    game = before;
                    break;
                }
                save.actions.push(action);
            }
            let id = entry.id().as_str();
            let text = report(&game, Ok(save.clone()), &context(save.actions.len() as u64));
            for (index, zone) in game.spec().zones.iter().enumerate() {
                let cards = game.zone(ZoneId(index as u16));
                let line = format!(
                    "{} ({}): {}",
                    zone.name,
                    cards.len(),
                    pile(cards, game.spec().is_memory())
                );
                assert!(text.lines().any(|l| l == line), "{id}: {line}");
            }
            let hidden = game
                .spec()
                .zones
                .iter()
                .enumerate()
                .flat_map(|(index, _)| game.zone(ZoneId(index as u16)))
                .filter(|state| !state.face_up)
                .count();
            let listed = text
                .lines()
                .skip_while(|l| !l.starts_with("Piles"))
                .skip(1)
                .collect::<String>();
            assert_eq!(listed.matches('[').count(), hidden, "{id}");

            let data = text
                .lines()
                .find_map(|l| l.strip_prefix("Replay (base64 save): "))
                .unwrap();
            let decoded = SaveGame::decode(&unbase64(data)).unwrap();
            assert_ne!(decoded.attempt, save.attempt, "{id}: attempt id leaked");
            assert!(AttemptId::from_bytes(&decoded.attempt).is_some(), "{id}");
            let replayed = decoded.replay().unwrap();
            for index in 0..game.spec().zones.len() {
                let zone = ZoneId(index as u16);
                assert_eq!(replayed.zone(zone), game.zone(zone), "{id}");
            }
        }
    }

    #[test]
    fn the_app_can_resume_the_replay_data() {
        let table = GenericTable::new("forty-thieves", 9).unwrap();
        let data = replay_data(table.save().map_err(|e| e.to_string())).unwrap();
        let save = SaveGame::decode(&unbase64(&data)).unwrap();
        let dir = std::env::temp_dir().join(format!("solgame-report-{}", std::process::id()));
        let resumed = GenericTable::from_save(save, &History::new(dir)).unwrap();
        assert_eq!(resumed.game.deal_id(), table.game.deal_id());
    }

    #[test]
    fn a_deal_with_only_useless_draws_is_reported_as_stuck() {
        let stuck = (0..2000u64)
            .find_map(|seed| {
                let mut game = registry::lookup_str("klondike-draw3")?.start(seed).ok()?;
                for _ in 0..300 {
                    if game.is_won() || game.is_stuck() {
                        break;
                    }
                    let legal = game.legal_actions();
                    let action = legal
                        .iter()
                        .find(|a| {
                            matches!(a, solgame_core::engine::Action::Move { to, .. }
                            if game.spec().zones[to.index()].role
                                == solgame_core::engine::ZoneRole::Foundation)
                        })
                        .or_else(|| legal.last())
                        .copied()?;
                    game.apply(action).ok()?;
                }
                (game.is_stuck() && !game.legal_actions().is_empty()).then_some(game)
            })
            .expect("some deal ends with only useless draws");
        let text = report(&stuck, Err("not needed".into()), &context(1));
        assert!(text.contains("State: stuck"));
    }

    #[test]
    fn header_identifies_the_deal_and_missing_moves_are_explained() {
        let game = registry::lookup_str("klondike-draw1")
            .or_else(|| registry::entries().first())
            .unwrap()
            .start(7)
            .unwrap();
        let text = report(&game, Err("already won".into()), &context(3));
        assert!(text.starts_with("Solgame "));
        assert!(text.contains(&format!(
            "Game: Test game ({})",
            game.deal_id().game.as_str()
        )));
        assert!(text.contains("Deal: #7 "));
        assert!(text.contains("Moves: 3 · Time: 01:23"));
        assert!(text.contains("Auto: On"));
        assert!(text.contains("Replay: not available (already won)"));
    }
}
