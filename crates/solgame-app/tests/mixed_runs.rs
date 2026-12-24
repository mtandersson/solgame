//! Runs of several suits that move over empty columns in one step (#929).

use solgame_app::generic_table::{GenericTable, Spot};
use solgame_app::history::History;
use solgame_core::engine::{
    registry, save::SaveGame, Action, EmptyAccepts, Game as _, MaxRun, RankStep, RuleGame,
    SuitRule, ZoneId, ZoneRole,
};

/// The game Martin played: Castle Mount, deal 36780375, after 31 moves.
const REPORTED: &str = "U09MR0FNRS1TQVZFLTMK/QAAAEU0js0BAAxjYXN0bGUtbW91bnQBAAFXOTECAAAAABzRfPwZOdfzGAAAAAAAAAAAInYPAAMAAAAAAAAAIBYCAAAAAAAfAAAAARIAAgABAQ0AFwACARAAFwABAQwAEwABAQwAAwABARIADQABARIAAgABAQ8ADQABARYAEQABAREAFQABARAAFQABARUADQADARUABwABARUAAwABARMAFAABARQAFwACARQAFgABARUADAABARQADwABARQADgABARUADgABARQAEwABARMAEAACARIADQABARIAEQACARIAFgABARIAEQABARIAAQABARIAEwABARIAEwABARIAEwAB";

fn from_base64(text: &str) -> Vec<u8> {
    const DIGITS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    for four in text.as_bytes().chunks(4) {
        let digits = four.iter().filter(|&&c| c != b'=');
        let digits: Vec<_> = digits
            .map(|c| DIGITS.iter().position(|d| d == c).unwrap() as u32)
            .collect();
        let bits =
            digits.iter().fold(0, |bits, digit| bits << 6 | digit) << (6 * (4 - digits.len()));
        out.extend(&bits.to_be_bytes()[1..digits.len()]);
    }
    out
}

fn spot(game: &RuleGame, zone: ZoneId, count: usize) -> Spot {
    let index = game.zone(zone).len().saturating_sub(count);
    Spot { zone, index }
}

#[test]
fn the_reported_run_moves_in_one_step() {
    let save = SaveGame::decode(&from_base64(REPORTED)).unwrap();
    let history = History::new(std::env::temp_dir().join("solgame-mixed-runs"));
    let mut table = GenericTable::from_save(save, &history).unwrap();
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let (from, to, spare) = (columns[5], columns[0], columns[6]);
    let before = table.game.clone();
    let ranks = |game: &RuleGame, zone| -> Vec<u8> {
        let pile = game.zone(zone);
        let last = pile.len().saturating_sub(3);
        pile[last..].iter().map(|c| c.card.rank.value()).collect()
    };
    assert_eq!(ranks(&before, from), [9, 8, 7]);
    assert!(before.zone(spare).is_empty());
    assert!(!before.can_apply(Action::Move { from, count: 3, to }));

    let mut by_hand = before.clone();
    for (from, count, to) in [(from, 1, spare), (from, 2, to), (spare, 1, to)] {
        by_hand.apply(Action::Move { from, count, to }).unwrap();
    }
    // The empty column cannot be the one that helps and the one that receives.
    let full: Vec<_> = columns
        .iter()
        .filter(|&&zone| before.zone(zone).is_empty())
        .collect();
    if full.len() == 1 {
        assert!(!before.can_apply(Action::CompoundMove {
            from,
            count: 3,
            to: spare
        }));
    }
    let wrong = columns.iter().copied().find(|&zone| {
        zone != from
            && before
                .zone(zone)
                .last()
                .is_some_and(|top| top.card.rank.value() != 10)
    });
    let to_wrong = Action::CompoundMove {
        from,
        count: 3,
        to: wrong.unwrap(),
    };
    assert!(!before.can_apply(to_wrong));

    let (picked, target) = (spot(&table.game, from, 3), spot(&table.game, to, 1));
    table.transfer(picked, target);
    assert_eq!(table.game.view(), by_hand.view());
    assert_eq!(table.game.move_count(), before.move_count() + 1);
    let saved = SaveGame::decode(&table.save().unwrap().encode().unwrap()).unwrap();
    assert_eq!(saved.replay().unwrap().view(), by_hand.view());
    table.undo();
    assert_eq!(table.game.view(), before.view());
    table.redo();
    assert_eq!(table.game.view(), by_hand.view());
}

/// Every game where a mixed run can be moved by hand over an empty column does it.
#[test]
fn games_with_suited_runs_on_mixed_columns_all_have_the_shortcut() {
    let mut with = 0;
    for entry in registry::entries() {
        let spec = entry.spec();
        let tableau = ZoneRole::Tableau;
        let mut between = spec
            .rules
            .iter()
            .filter(|rule| (rule.from, rule.to) == (tableau, tableau));
        let suits = spec.run_suits.as_ref();
        if suits.is_some_and(|suits| suits.iter().all(|suit| *suit == suits[0])) {
            continue;
        }
        let Some(rule) = between.next() else { continue };
        let down = matches!(
            rule.run.rank,
            RankStep::Descending | RankStep::DescendingWrap
        );
        let mixes = rule.run.suit == SuitRule::Same
            && rule.run != rule.onto
            && rule.run.rank == rule.onto.rank;
        if down && mixes && rule.empty == EmptyAccepts::Any {
            assert_ne!(rule.max_run, MaxRun::Unlimited, "{}", entry.id());
            with += usize::from(rule.max_run == MaxRun::UnlimitedWithEmptyBuffers);
        }
    }
    assert!(with >= 13, "{with}");
}
