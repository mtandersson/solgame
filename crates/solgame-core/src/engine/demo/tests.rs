use super::super::registry;
use super::*;

fn search(id: &str, seed: u64) -> (RuleGame, Search) {
    let game = registry::lookup_str(id).unwrap().start(seed).unwrap();
    let mut search = Search::new(&game);
    while !search.is_done() {
        search.step();
    }
    (game, search)
}

#[test]
fn the_moves_replay_and_a_won_demo_ends_in_a_win() {
    for id in ["klondike-draw1", "freecell", "yukon", "golf-rush"] {
        let (game, search) = search(id, 7);
        let mut replay = game.clone();
        for action in search.moves() {
            assert!(!caption(&replay, action).is_empty());
            replay.apply(action).unwrap();
        }
        assert_eq!(replay.is_won(), search.is_won(), "{id}");
        assert!(!search.moves().is_empty(), "{id}");
    }
}

#[test]
fn captions_name_the_rule_that_a_move_uses() {
    let (mut game, search) = search("klondike-draw1", 7);
    let mut said = Vec::new();
    for action in search.moves() {
        said.push(caption(&game, action));
        game.apply(action).unwrap();
    }
    let heard = |text: &str| said.iter().any(|line| line.contains(text));
    assert!(
        heard("Columns build down in alternating colours. "),
        "{said:#?}"
    );
    assert!(heard(" starts a foundation."));
    assert!(heard("Turn a card from the stock."));
}

#[test]
fn captions_tell_a_new_row_from_wastes_that_are_turned_over() {
    let mut game = registry::lookup_str("apophis").unwrap().start(1).unwrap();
    let dealt = "Deal new cards from the stock to the wastes.";
    for _ in 0..8 {
        assert_eq!(caption(&game, Action::DealRow), dealt);
        game.apply(Action::DealRow).unwrap();
    }
    assert!(caption(&game, Action::DealRow).contains("wastes are turned over"));
}

/// Foundations that go down from the King want the high cards free, not the low.
#[test]
fn the_demo_can_win_a_game_turned_around() {
    let won = |&seed: &u64| search("inverted-freecell", seed).1.is_won();
    assert!((0..4).filter(won).count() >= 3);
}
