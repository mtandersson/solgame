//! Auto on the shared table with real finished Spider positions.
use solgame_app::{generic_table::GenericTable, table_motion::TableMotion};
use solgame_core::engine::{assist, Action as EngineAction, Event, Game as _, ZoneRole};

const ONE_SUIT: &str = include_str!("fixtures/spider-auto-1suit.replay");
const SPIDERETTE: &str = include_str!("fixtures/spider-auto-spiderette.replay");

/// A step of a replay file.
#[derive(Clone, Copy)]
enum Action {
    DealRow,
    Move {
        from: usize,
        index: usize,
        to: usize,
    },
}

fn fixture(script: &str, profile: &str) -> (u64, usize, Vec<Action>) {
    let mut tokens = script.split_whitespace();
    assert_eq!(tokens.next(), Some(profile));
    let seed = tokens.next().unwrap().parse().unwrap();
    let finish_count = tokens.next().unwrap().parse().unwrap();
    let moves = tokens
        .map(|token| {
            if token == "D" {
                Action::DealRow
            } else {
                let mut n = token.split('/').map(|n| n.parse().unwrap());
                Action::Move {
                    from: n.next().unwrap(),
                    index: n.next().unwrap(),
                    to: n.next().unwrap(),
                }
            }
        })
        .collect();
    (seed, finish_count, moves)
}

fn engine_action(table: &GenericTable, action: Action) -> EngineAction {
    let spec = table.game.spec();
    let columns = spec.zones_of(ZoneRole::Tableau);
    match action {
        Action::DealRow => EngineAction::DealRow,
        Action::Move { from, index, to } => EngineAction::Move {
            from: columns[from],
            count: (table.game.zone(columns[from]).len() - index) as u8,
            to: columns[to],
        },
    }
}

fn replay(id: &str, seed: u64, prefix: &[Action]) -> GenericTable {
    let mut table = GenericTable::new(id, seed).unwrap();
    for &action in prefix {
        table.execute(engine_action(&table, action)).unwrap();
    }
    table.take_motions();
    table
}

fn swept(table: &mut GenericTable) -> usize {
    table
        .take_motions()
        .into_iter()
        .filter(|motion| matches!(motion, TableMotion::Swept(run) if run.cards.len() == 13))
        .count()
}

fn verify_finish(id: &str, script: &str, runs: usize) -> std::io::Result<()> {
    let (seed, finish_count, moves) = fixture(script, id);
    assert_eq!(finish_count, runs);
    let mut table = replay(id, seed, &moves);
    let plan = assist::collection_finish_plan(&table.game).expect("stockless visible winner");
    assert_eq!(plan.len(), finish_count);
    assert!(finish_count > 0);
    let attempt = table.attempt_state().0;
    table.inherit_autoplay(true, false);
    table.advance_autoplay(0., false);
    assert!(table.autoplay_enabled() && !table.autoplay);
    assert_eq!(table.game.move_count(), moves.len());

    // A real selection blocks the proof while it is held.
    let EngineAction::Move { from, count, .. } = plan[0] else {
        panic!("collection proof must begin with a tableau transfer");
    };
    let spot = solgame_app::generic_table::Spot {
        zone: from,
        index: table.game.zone(from).len() - usize::from(count),
    };
    table.activate(spot);
    assert_eq!(table.selected, Some(spot));
    // Picking a card up interrupted Auto; arm it again while still holding.
    table.inherit_autoplay(true, true);
    table.advance_autoplay(1., false);
    assert_eq!(table.game.move_count(), moves.len());
    assert_eq!(table.selected, Some(spot));

    table.cancel();
    table.advance_autoplay(2., true);
    assert!(!table.autoplay);
    table.advance_autoplay(3., false);
    assert!(table.autoplay);
    table.advance_autoplay(3.1, false);
    assert_eq!(table.game.move_count(), moves.len());

    let mut expected = table.game.clone();
    let mut before_last = expected.clone();
    let mut sweeps = 0;
    for (i, action) in plan.into_iter().enumerate() {
        before_last = expected.clone();
        let events = expected.apply(action).unwrap();
        assert!(events
            .iter()
            .any(|event| matches!(event, Event::RunCompleted { .. })));
        table.advance_autoplay(5. + 10. * i as f64, false);
        assert_eq!(table.game, expected);
        assert_eq!(table.progress().moves, (moves.len() + i + 1) as u64);
        sweeps += swept(&mut table);
    }
    assert!(table.game.is_won());
    assert!(sweeps >= finish_count);
    assert!(table.autoplay_enabled() && !table.autoplay);
    table.undo();
    assert_eq!(table.game, before_last);
    table.advance_autoplay(100., false);
    assert_eq!(table.game, before_last);
    assert!(!table.autoplay);
    table.redo();
    assert_eq!(table.game, expected);
    assert_eq!(table.observe_win().unwrap().attempt, attempt);
    assert!(table.observe_win().is_none());
    Ok(())
}

#[test]
fn spider_auto_collects_only_proven_runs_and_preserves_history() -> std::io::Result<()> {
    verify_finish("spider-1suit", ONE_SUIT, 1)
}

#[test]
fn four_suit_spiderette_auto_collects_two_real_runs_one_at_a_time() -> std::io::Result<()> {
    verify_finish("spiderette", SPIDERETTE, 2)
}

#[test]
fn spiderette_waits_even_when_one_collection_is_possible_but_no_finish_is_proven(
) -> std::io::Result<()> {
    // The independently verified refusal is one legal manual rearrangement
    // short of the positive two-run fixture, not a crafted or hidden position.
    let (seed, _, mut moves) = fixture(SPIDERETTE, "spiderette");
    let preparation = moves.pop().unwrap();
    let mut table = replay("spiderette", seed, &moves);
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    assert!(table.game.zone(stock).is_empty());
    assert!(columns
        .iter()
        .flat_map(|&zone| table.game.zone(zone))
        .all(|card| card.face_up));
    assert!(table.game.legal_actions().into_iter().any(|action| {
        let mut probe = table.game.clone();
        probe
            .apply(action)
            .unwrap()
            .iter()
            .any(|event| matches!(event, Event::RunCompleted { .. }))
    }));
    assert!(assist::collection_finish_plan(&table.game).is_none());

    let mut prepared = table.game.clone();
    prepared.apply(engine_action(&table, preparation)).unwrap();
    assert_eq!(assist::collection_finish_plan(&prepared).unwrap().len(), 2);

    let initial = table.game.clone();
    table.toggle_autoplay();
    for now in [0., 1., 5.] {
        table.advance_autoplay(now, false);
        assert_eq!(table.game, initial);
        assert!(table.autoplay_enabled() && table.autoplay);
    }
    Ok(())
}

#[test]
fn spiderette_waits_for_the_stock_instead_of_dealing_or_guessing() {
    let mut table = GenericTable::new("spiderette", 5).unwrap();
    let initial = table.game.clone();
    let stock = initial.spec().first_of(ZoneRole::Stock).unwrap();
    assert!(!initial.zone(stock).is_empty());
    assert!(initial
        .legal_actions()
        .iter()
        .any(|a| matches!(a, EngineAction::Move { .. })));
    table.toggle_autoplay();
    for now in [0., 1., 5.] {
        table.advance_autoplay(now, false);
        assert_eq!(table.game, initial);
        assert!(table.autoplay_enabled() && table.autoplay);
    }
}
