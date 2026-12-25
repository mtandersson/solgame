use super::super::{registry, ZoneId};
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Small deterministic generator; the tests need variety, not quality.
struct Lines(u64);
impl Lines {
    fn pick(&mut self, len: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % len
    }
}

/// The verdict after so many steps, or `None` if it takes longer.
fn soon(game: &RuleGame, steps: usize) -> Option<Verdict> {
    let mut search = DeadEndSearch::new(game);
    (0..steps).find_map(|_| search.step())
}

/// Boards along a line that prefers cards going home, and whether it won.
fn line(entry: &registry::Entry, seed: u64) -> (Vec<RuleGame>, bool) {
    let mut game = entry.start(seed).unwrap();
    let mut lines = Lines(seed + 1);
    let mut boards = Vec::new();
    for _ in 0..200 {
        // The most promising are last.
        let actions = actions_to_try(&game);
        if actions.is_empty() {
            break;
        }
        let choice = if lines.pick(4) > 0 {
            actions.len() - 1
        } else {
            lines.pick(actions.len())
        };
        game.apply(actions[choice]).unwrap();
        boards.push(game.clone());
        if game.is_won() {
            return (boards, true);
        }
    }
    (boards, false)
}

/// Whether plain play with the cards as they really lie finds a win.
fn is_won_soon(game: &RuleGame, positions: usize) -> bool {
    let mut met = HashSet::new();
    let mut waiting = vec![game.proof_position()];
    while let Some(game) = waiting.pop().filter(|_| met.len() < positions) {
        for action in actions_to_try(&game) {
            let mut after = game.clone();
            after.apply(action).unwrap();
            after.forget_history();
            if after.is_won() {
                return true;
            }
            let board: Vec<_> = (0..after.spec().zones.len())
                .flat_map(|i| {
                    let cards = after.zone(ZoneId(i as u16)).iter();
                    let cards = cards.map(|card| (card.instance.0, card.face_up));
                    cards.chain([(usize::MAX, true)])
                })
                .collect();
            if met.insert(board) {
                waiting.push(after);
            }
        }
    }
    false
}

/// Run `check` on every game, on all processors, and add up what it returns.
fn in_every_game(check: impl Fn(&registry::Entry) -> usize + Sync) -> usize {
    let (next, sum) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(2, Into::into) {
            scope.spawn(|| {
                while let Some(entry) =
                    registry::entries().get(next.fetch_add(1, Ordering::Relaxed))
                {
                    sum.fetch_add(check(entry), Ordering::Relaxed);
                }
            });
        }
    });
    sum.into_inner()
}

/// A wrong warning is worse than none.
#[test]
fn no_deal_called_lost_is_won_after_all() {
    let lost = in_every_game(|entry| {
        let (boards, won) = line(entry, 0);
        let stride = (boards.len() / 6).max(1);
        let sample = boards.iter().rev().step_by(stride);
        let dead = sample
            .filter(|board| !board.is_won() && soon(board, 60) == Some(Verdict::Dead))
            .inspect(|board| {
                assert!(!won && !is_won_soon(board, 60), "{} can be won", entry.id());
            });
        dead.count()
    });
    assert!(lost > 300, "{lost}");
}

/// Searches in `tests/gap_games.rs` win these deals.
#[test]
fn a_grid_with_gaps_is_not_lost_from_the_start() {
    for (id, seed) in [("maze", 4), ("spaces-and-aces", 5)] {
        let game = registry::lookup_str(id).unwrap().start(seed).unwrap();
        assert_ne!(soon(&game, 300), Some(Verdict::Dead), "{id}");
    }
}

/// Taking red cards from one side to an empty column on the other is progress.
#[test]
fn columns_on_two_sides_are_not_alike() {
    let game = registry::lookup_str("fire-and-ice").unwrap();
    let alike = Table::new(game.spec()).alike;
    assert!(alike.len() == 10 && alike.iter().all(|group| group.len() == 1));
}

/// Each pile fills its own column, or the first pile wakes before the others.
#[test]
fn reserves_that_supply_the_columns_in_turn_are_not_alike() {
    for id in ["well", "heads-and-tails", "twelve-sleeping-maids"] {
        let game = registry::lookup_str(id).unwrap();
        let reserves = game.spec().zones_of(ZoneRole::Reserve);
        let alike = Table::new(game.spec()).alike;
        for reserve in reserves {
            assert!(alike.contains(&vec![reserve.index()]), "{id}");
        }
    }
}

/// The warning must not give away where the hidden cards are.
#[test]
fn hidden_cards_never_change_the_verdict() {
    let hidden = in_every_game(|entry| {
        if !is_judged(entry.spec()) {
            return 0;
        }
        let (boards, _) = line(entry, 3);
        let mut compared = 0;
        for board in boards.iter().rev().step_by((boards.len() / 2).max(1)) {
            let seen = board.seen_cards();
            let unseen: Vec<_> = (0..seen.len()).filter(|&i| !seen[i]).collect();
            if let [first, .., last] = unseen[..] {
                let mut other = board.clone();
                other.trade_places(first, last);
                let verdicts = [board, &other].map(|board| soon(board, 60));
                let dead = verdicts.map(|verdict| verdict == Some(Verdict::Dead));
                assert_eq!(dead[0], dead[1], "{}", entry.id());
                compared += 1;
            }
        }
        compared
    });
    assert!(hidden > 200, "{hidden}");
}

/// Pyramid with one pass: a card whose four partners are all gone or lie under it.
#[test]
fn a_pyramid_card_without_partners_ends_the_deal() {
    let entry = registry::lookup_str("pyramid-single-pass").unwrap();
    let early = (0..8).filter(|&seed| {
        let (boards, won) = line(entry, seed);
        let lost = boards
            .iter()
            .position(|board| soon(board, 100) == Some(Verdict::Dead));
        lost.is_some_and(|at| !won && boards.len() - at > 5)
    });
    assert!(early.count() >= 4);
}

#[test]
fn a_lost_deal_can_be_saved_by_undo_only() {
    let entry = registry::lookup_str("golf-non-wrapping").unwrap();
    let (boards, _) = line(entry, 0);
    let verdicts: Vec<_> = boards.iter().map(|board| soon(board, 300)).collect();
    let first = verdicts
        .iter()
        .position(|&v| v == Some(Verdict::Dead))
        .unwrap();
    assert!(verdicts[first..].iter().all(|&v| v == Some(Verdict::Dead)));
}

#[test]
fn games_that_hide_everything_or_play_themselves_are_not_judged() {
    for id in ["concentration", "clock"] {
        let game = registry::lookup_str(id).unwrap().start(1).unwrap();
        assert_eq!(DeadEndSearch::judge(&game), Verdict::Unknown);
    }
}

/// What the quick proof calls stuck must stay where it is, whatever is played.
#[test]
fn a_card_called_stuck_never_leaves_its_pile() {
    let cards = |board: &RuleGame| -> Vec<(usize, usize)> {
        let zones = 0..board.spec().zones.len();
        let piles = zones.map(|zone| (zone, board.zone(ZoneId(zone as u16)).to_vec()));
        piles
            .flat_map(|(zone, pile)| pile.into_iter().map(move |card| (card.instance.0, zone)))
            .collect()
    };
    let stuck = in_every_game(|entry| {
        if !is_judged(entry.spec()) {
            return 0;
        }
        let tables = reach::Tables::new(entry.spec());
        let (boards, _) = line(entry, 5);
        let mut found = 0;
        for at in (0..boards.len()).step_by((boards.len() / 3).max(1)) {
            // Holding no card at all keeps it from stopping once a win is in reach.
            let nothing = Some(usize::MAX);
            let seen = boards[at].seen_cards();
            let Some(reach) = reach::Reach::of(&boards[at], &seen, &tables, nothing) else {
                continue;
            };
            let all = cards(&boards[at]);
            let stuck = (0..all.len()).filter(|&i| !reach.is_loose(i));
            let stuck: Vec<_> = stuck.map(|i| all[i]).collect();
            for later in &boards[at..] {
                let now = cards(later);
                for card in &stuck {
                    assert!(now.contains(card), "{} {card:?}", entry.id());
                }
            }
            found += stuck.len();
        }
        found
    });
    assert!(stuck > 1000, "{stuck}");
}

/// After a shuffle nobody knows where the cards went that were open before.
#[test]
fn a_shuffle_makes_the_player_lose_track_of_the_cards() {
    let entry = registry::lookup_str("intelligence").unwrap();
    let mut game = entry.start(1).unwrap();
    for _ in 0..2 {
        for _ in 0..10 {
            let mut actions = game.legal_actions().into_iter();
            if let Some(action) = actions.find(|&action| action != Action::Redeal) {
                game.apply(action).unwrap();
            }
        }
        game.apply(Action::Redeal).unwrap();
    }
    let seen = game.seen_cards();
    let mut cards = (0..game.spec().zones.len()).flat_map(|i| game.zone(ZoneId(i as u16)));
    assert!(cards.all(|card| card.face_up || !seen[card.instance.0]));
}

/// The same cards may lie on the table while the piles of Sly Fox are locked or free.
#[test]
fn drawn_cards_on_the_piles_are_part_of_the_position() {
    let mut game = registry::lookup_str("sly-fox").unwrap().start(1).unwrap();
    let mut met = vec![game.flags()];
    for _ in 0..20 {
        game.apply(Action::Draw).unwrap();
        let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
        let to = game.spec().first_of(ZoneRole::Tableau).unwrap();
        let (from, count) = (waste, 1);
        game.apply(Action::Move { from, count, to }).unwrap();
        assert!(!met.contains(&game.flags()));
        met.push(game.flags());
    }
}
