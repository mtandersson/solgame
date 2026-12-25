//! Klondike on the shared table: the keyboard alone wins a known deal, Finish
//! is explicit, and the status sentences never give away a face-down card.
use solgame_app::generic_table::{GenericTable, Spot};
use solgame_app::spec_game::SpecGame;
use solgame_core::engine::{Action, Game as _, ZoneId, ZoneRole};
use solgame_core::Suit;

fn klondike() -> GenericTable {
    GenericTable::new("klondike-draw1", 5).unwrap()
}

fn column(table: &GenericTable, n: usize) -> ZoneId {
    table.game.spec().zones_of(ZoneRole::Tableau)[n]
}

fn home(table: &GenericTable, suit: Suit) -> ZoneId {
    let spec = table.game.spec();
    spec.zones_of(ZoneRole::Foundation)
        .into_iter()
        .find(|zone| spec.zones[zone.index()].fixed_suit == Some(suit))
        .unwrap()
}

fn pile(table: &GenericTable, role: ZoneRole) -> ZoneId {
    table.game.spec().first_of(role).unwrap()
}

/// Move keyboard focus to `zone` with Left and Right only.
fn focus(table: &mut GenericTable, zone: ZoneId) {
    for _ in 0..table.game.spec().zones.len() {
        if table.focus.zone == zone {
            return;
        }
        table.change_pile(1);
    }
    panic!("the keyboard cannot reach {zone:?}");
}

/// Replay the shared winning deal using only what the keyboard offers.
fn replay(table: &mut GenericTable, stop_when_finishable: bool) {
    for token in include_str!("../../solgame-core/tests/fixtures/seed-5.replay").split_whitespace()
    {
        if stop_when_finishable
            && solgame_core::engine::assist::finish_plan(&table.game)
                .is_some_and(|plan| plan.len() >= 2)
        {
            return;
        }
        if token == "D" {
            table.draw();
            continue;
        }
        let (from, to) = token.split_once('>').unwrap();
        let zone = |table: &GenericTable, name: &str| match name {
            "W" => pile(table, ZoneRole::Waste),
            "C" => home(table, Suit::Clubs),
            "D" => home(table, Suit::Diamonds),
            "H" => home(table, Suit::Hearts),
            "S" => home(table, Suit::Spades),
            n => column(table, n.parse::<usize>().unwrap() - 1),
        };
        let (name, index) = from.split_once('.').map_or((from, None), |(name, i)| {
            (name, Some(i.parse::<usize>().unwrap() - 1))
        });
        let source = zone(table, name);
        focus(table, source);
        if table.game.spec().zones[source.index()].role == ZoneRole::Tableau {
            let index = index.unwrap_or_else(|| table.game.zone(source).len() - 1);
            for _ in 0..24 {
                match table.focus.index.cmp(&index) {
                    std::cmp::Ordering::Less => table.change_depth(1),
                    std::cmp::Ordering::Greater => table.change_depth(-1),
                    std::cmp::Ordering::Equal => break,
                }
            }
        }
        table.activate(table.focus);
        assert!(table.selected.is_some(), "unselectable source at {token}");
        let target = zone(table, to);
        focus(table, target);
        let moves = table.game.move_count();
        table.activate(table.focus);
        assert_eq!(
            table.game.move_count(),
            moves + 1,
            "transfer rejected at {token}"
        );
    }
    assert!(!stop_when_finishable, "no finishable position found");
}

#[test]
fn a_known_deal_is_won_with_the_keyboard_alone() {
    let mut table = klondike();
    replay(&mut table, false);
    assert!(table.game.is_won());
    let win = table.observe_win().unwrap();
    assert_eq!(win.deal.seed, 5);
    assert_eq!(win.deal.variant, SpecGame::DRAW_ONE);
    assert_eq!(win.moves, table.game.move_count() as u64);
    assert_eq!(table.observe_win(), None);
    // The attempt has been won, so there is nothing to go on with later.
    assert!(table.save().is_err());
    table.undo();
    assert!(table.save().is_err());
    assert_eq!(table.observe_win(), None);
    table.redo();
    assert_eq!(table.observe_win(), Some(win));
    let mut again = klondike();
    replay(&mut again, false);
    assert_ne!(again.observe_win().unwrap().attempt, win.attempt);
}

#[test]
fn finish_is_explicit_steps_once_and_stays_stopped_after_manual_input() {
    let mut table = klondike();
    replay(&mut table, true);
    let before = table.game.clone();
    let moves = before.move_count();
    table.tick_finish();
    assert_eq!(table.game, before);
    table.toggle_autoplay();
    table.toggle_finish();
    assert!(!table.autoplay);
    assert!(table.is_finishing());
    assert_eq!(table.game, before);
    table.tick_finish();
    assert_eq!(table.game.move_count(), moves + 1);
    table.cancel();
    table.tick_finish();
    assert_eq!(table.game.move_count(), moves + 1);
    table.toggle_finish();
    table.undo();
    table.tick_finish();
    assert!(!table.is_finishing());
    assert_eq!(table.game, before);
    table.toggle_finish();
    while table.is_finishing() {
        table.tick_finish();
    }
    assert!(table.game.is_won());
}

#[test]
fn a_won_deal_takes_no_card_back_from_its_homes() {
    let mut table = klondike();
    replay(&mut table, false);
    let before = table.game.clone();
    let king = Spot {
        zone: home(&table, Suit::Clubs),
        index: 0,
    };
    let empty = Spot {
        zone: column(&table, 0),
        index: 0,
    };
    table.transfer(king, empty);
    assert_eq!(table.game, before);
    let back = Action::Move {
        from: king.zone,
        to: empty.zone,
        count: 1,
    };
    assert!(table.execute(back).is_err());
    assert_eq!(table.game, before);
}

#[test]
fn klondike_announces_focus_then_the_move_and_never_names_face_down_cards() {
    let mut table = klondike();
    let stock = Spot {
        zone: pile(&table, ZoneRole::Stock),
        index: 0,
    };
    table.focus = stock;
    assert_eq!(table.announcement(), "Stock, 24 cards");
    table.draw();
    table.focus = stock;
    assert_eq!(table.announcement(), "Drew Eight of clubs. Stock, 23 cards");
    // The same text on a redraw, and gone once focus moves on.
    assert_eq!(table.announcement(), "Drew Eight of clubs. Stock, 23 cards");
    table.focus = Spot {
        zone: column(&table, 1),
        index: 0,
    };
    assert_eq!(table.announcement(), "Face-down card, column 2");
    table.focus = Spot {
        zone: column(&table, 1),
        index: 1,
    };
    assert_eq!(table.announcement(), "Three of diamonds, column 2, face up");
    table.focus = Spot {
        zone: home(&table, Suit::Hearts),
        index: 0,
    };
    assert_eq!(
        table.announcement(),
        "Hearts foundation, empty, takes the ace of hearts"
    );
    let waste = Spot {
        zone: pile(&table, ZoneRole::Waste),
        index: 0,
    };
    table.focus = waste;
    assert_eq!(table.announcement(), "Eight of clubs, waste, face up");
    table.activate(waste);
    assert_eq!(
        table.announcement(),
        "Eight of clubs, waste, face up, selected"
    );
    table.focus = Spot {
        zone: column(&table, 1),
        index: 1,
    };
    assert_eq!(
        table.announcement(),
        "Three of diamonds, column 2, face up, holding Eight of clubs"
    );
    table.cancel();
    // Undoing the draw does not announce the undone move again, and neither
    // does a redo.
    table.undo();
    assert!(!table.announcement().contains("Drew"));
    table.redo();
    assert!(!table.announcement().contains("Drew"));
}
