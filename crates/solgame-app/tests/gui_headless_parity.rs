//! The desktop controller (`GenericTable`, driven by the same gestures the
//! window turns clicks and drags into) must play every registry game exactly
//! like the headless engine (`RuleGame`, as used by `solgame-play`).
//!
//! For each game and seed, a deterministic policy picks one of the engine's
//! legal actions; the headless game applies it directly while the table
//! performs the equivalent gesture. Every step compares all zones (card,
//! facing), the move count and the outcome, then also checks undo, redo and a
//! save/resume round trip against the headless game.
use solgame_app::generic_table::{GenericTable, Spot};
use solgame_core::engine::registry::Activation;
use solgame_core::engine::{registry, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole};

/// Games the window plays on dedicated native tables rather than `GenericTable`.
const OWN_TABLE: [&str; 4] = [
    "spider-1suit",
    "spider-2suit",
    "spider-4suit",
    "pyramid-single-pass",
];

type Board = (Vec<Vec<(String, bool)>>, usize, Outcome);

fn board(game: &RuleGame) -> Board {
    let zones = (0..game.spec().zones.len())
        .map(|z| {
            game.zone(ZoneId(z as u16))
                .iter()
                .map(|c| (format!("{:?}", c.card), c.face_up))
                .collect()
        })
        .collect();
    (zones, game.move_count(), game.outcome())
}

fn spot(table: &GenericTable, zone: ZoneId, depth: usize) -> Spot {
    Spot {
        zone,
        index: table.game.zone(zone).len().saturating_sub(depth),
    }
}

/// The gesture a player makes to produce `action`.
fn gesture(table: &mut GenericTable, action: Action) {
    // Forced games (Clock) play their single move on any press.
    if table.game.spec().clock.is_some() {
        table.activate(table.focus);
        return;
    }
    // Golf plays a column's top card on one press.
    let one_press = registry::lookup(&table.game.spec().id)
        .is_some_and(|entry| entry.metadata().desktop.activation == Activation::PlayOnClick);
    if let (true, Action::Move { from, .. }) = (one_press, action) {
        let card = spot(table, from, 1);
        table.activate(card);
        return;
    }
    match action {
        Action::Draw | Action::DealRow | Action::Fill | Action::Redeal => table.draw(),
        Action::Move { from, to, count } | Action::CompoundMove { from, to, count } => {
            let (a, b) = (spot(table, from, count as usize), spot(table, to, 0));
            // Reserve/waste/cell cards are lifted by their top card.
            table.transfer(
                a,
                Spot {
                    zone: b.zone,
                    index: 0,
                },
            );
        }
        Action::ExtractBuried { from, index, to } => {
            table.activate(Spot {
                zone: from,
                index: usize::from(index),
            });
            table.activate(spot(table, to, 0));
        }
        Action::TurnLastReserve(z) => table.activate(spot(table, z, 1)),
        Action::RemoveGroup(group) => {
            for &zone in group.as_slice() {
                table.activate(spot(table, zone, 1));
            }
            table.confirm_group();
        }
        Action::Pair(a, b) => {
            let (x, y) = (spot(table, a, 1), spot(table, b, 1));
            table.transfer(x, y);
        }
        Action::Remove(z) => {
            let s = spot(table, z, 1);
            table.activate(s);
            let discard = table
                .game
                .spec()
                .zones
                .iter()
                .position(|zone| zone.role == ZoneRole::Discard);
            // Discard-target games (Aces Up) need a second press on the discard.
            if let Some(d) = discard.filter(|_| table.selected.is_some()) {
                let s = spot(table, ZoneId(d as u16), 0);
                table.activate(s);
            }
        }
    }
}

/// Small deterministic generator; no dependency needed.
struct Lcg(u64);
impl Lcg {
    fn pick(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % n
    }
}

fn play(id: &str, seed: u64, steps: usize, differences: &mut Vec<String>) {
    let entry = registry::lookup_str(id).unwrap();
    let mut head = entry.start(seed).unwrap();
    let Ok(mut gui) = GenericTable::new(id, seed) else {
        // These play on their own tables, not the shared one (see gui_native_parity).
        if !OWN_TABLE.contains(&id) {
            differences.push(format!(
                "{id}: the desktop controller cannot open this game"
            ));
        }
        return;
    };
    let mut rng = Lcg(seed ^ 0x9e37_79b9);
    let mut report = |what: String| differences.push(format!("{id} seed {seed}: {what}"));
    if board(&head) != board(&gui.game) {
        return report("initial deal differs".into());
    }
    for step in 0..steps {
        let legal = head.legal_actions();
        if legal.is_empty() {
            break;
        }
        let action = legal[rng.pick(legal.len())];
        head.apply(action).unwrap();
        gesture(&mut gui, action);
        if board(&head) != board(&gui.game) {
            return report(format!(
                "step {step}: gesture for {action:?} did not match the engine"
            ));
        }
        if step % 7 == 6 {
            // Undo then redo through the window's controls.
            let before = board(&head);
            assert!(head.undo());
            gui.undo();
            if board(&head) != board(&gui.game) {
                return report(format!("step {step}: undo differs"));
            }
            assert!(head.redo());
            gui.redo();
            if board(&head) != before || board(&gui.game) != before {
                return report(format!("step {step}: redo differs"));
            }
        }
        if step % 11 == 10 && head.outcome() != Outcome::Won {
            // Save and resume must continue from the same board.
            match gui.save() {
                Ok(save) => {
                    let replayed = save.replay().unwrap();
                    if board(&replayed) != board(&head) {
                        return report(format!("step {step}: saved game replays differently"));
                    }
                }
                Err(e) => return report(format!("step {step}: cannot save: {e}")),
            }
        }
    }
}

#[test]
fn desktop_controller_matches_headless_engine_for_every_registry_game() {
    let mut differences = Vec::new();
    for entry in registry::entries() {
        for seed in [1, 5, 11] {
            play(entry.id().as_str(), seed, 60, &mut differences);
        }
    }
    assert!(
        differences.is_empty(),
        "{} differences:\n{}",
        differences.len(),
        differences.join("\n")
    );
}
