//! Entire playthrough against the public engine API, without a display.
//! Replay notation: D = draw/recycle, W = waste, 1..7 = tableau (1-based),
//! 4.2 = start at the second card of column four, C/D/H/S = foundation.
use solgame_core::{Destination, Game, Move, Source, Suit};

fn parse(game: &Game, token: &str) -> Move {
    if token == "D" {
        return Move::Draw;
    }
    let (src, dst) = token.split_once('>').expect("source>destination");
    let from = if src == "W" {
        Source::Waste
    } else {
        let (col, row) = src
            .split_once('.')
            .map_or((src, None), |(c, r)| (c, Some(r)));
        let col = col.parse::<usize>().unwrap() - 1;
        let row = row.map_or_else(|| game.column(col).len(), |s| s.parse().unwrap()) - 1;
        Source::Tableau {
            column: col,
            index: row,
        }
    };
    let to = match dst {
        "C" => Destination::Foundation(Suit::Clubs),
        "D" => Destination::Foundation(Suit::Diamonds),
        "H" => Destination::Foundation(Suit::Hearts),
        "S" => Destination::Foundation(Suit::Spades),
        col => Destination::Tableau(col.parse::<usize>().unwrap() - 1),
    };
    Move::Transfer { from, to }
}

#[test]
fn win_deal_five_then_rewind_to_the_same_initial_board() {
    let mut game = Game::new(5);
    let initial = game.clone();
    for (i, token) in include_str!("fixtures/seed-5.replay")
        .split_whitespace()
        .enumerate()
    {
        let action = parse(&game, token);
        assert!(game.can_apply(action), "turn {}: {token}", i + 1);
        game.apply(action).unwrap();
    }
    assert!(game.is_won());
    assert_eq!(game.move_count(), 127);
    for _ in 0..127 {
        assert!(game.undo());
    }
    assert_eq!(game, initial);
}
