//! Pyramid desktop projection and input controller; the core owns legality.
use crate::history::{AttemptId, History, Win};
pub use crate::pyramid_game::PyramidGame as Game;
use crate::resume::{
    Action as SavedAction, Checkpoint, HistoryProfile, Profile as SavedProfile, Timeline,
};
use macroquad::prelude::{Rect, Vec2};
use solgame_core::pyramid::{Action, Outcome, Position, Profile, Source, View};
use solgame_core::{Card, Rank};
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Stock,
    Card(Source),
}

const CARD_WIDTH: f32 = 53.;
const CARD_HEIGHT: f32 = 70.;
const COL_STEP: f32 = 64.;
// Rows overlap by roughly half a card, as in classic Pyramid.
const ROW_STEP: f32 = 36.;
const CENTRE: f32 = 500.;
const TOP: f32 = 100.;

const PILE_Y: f32 = 119.;
const PILE_LEFT: f32 = 30.;
const PILE_RIGHT: f32 = 898.;
const PILE_GAP: f32 = 75.;

fn table_scale() -> f32 {
    1. + (crate::board::extra_height() / 375.).min(0.85)
}

fn pile_rect(x: f32, scale: f32) -> Rect {
    Rect::new(x, PILE_Y, CARD_WIDTH * scale, CARD_HEIGHT * scale)
}

pub fn stock_rect() -> Rect {
    pile_rect(PILE_LEFT, table_scale())
}

pub fn waste_rect() -> Rect {
    let scale = table_scale();
    pile_rect(PILE_LEFT + PILE_GAP * scale, scale)
}

pub fn removed_rect() -> Rect {
    let scale = table_scale();
    pile_rect(PILE_RIGHT - CARD_WIDTH * scale, scale)
}

pub fn pyramid_rects() -> impl Iterator<Item = (Position, Rect)> {
    // At nominal height retain the classic tight overlap. Uniform scaling
    // preserves card aspect and the parent/child-only overlap invariant.
    let extra = crate::board::extra_height();
    let scale = table_scale();
    let pile_height = 6. * ROW_STEP + CARD_HEIGHT;
    let top = TOP + (extra - pile_height * (scale - 1.)).max(0.) * 0.35;
    (0..solgame_core::pyramid::ROWS).flat_map(move |row| {
        (0..=row).map(move |col| {
            let position = Position::new(row, col).expect("position from valid row and column");
            let x = CENTRE + ((col as f32 - row as f32 * 0.5) * COL_STEP - CARD_WIDTH / 2.) * scale;
            let y = top + row as f32 * ROW_STEP * scale;
            (
                position,
                Rect::new(x, y, CARD_WIDTH * scale, CARD_HEIGHT * scale),
            )
        })
    })
}

#[derive(Clone, Copy, Debug)]
pub struct CardTile {
    pub spot: Spot,
    pub rect: Rect,
    /// Covered cards are visible but deliberately have no interactive target.
    pub card: Option<Card>,
    pub interactive: bool,
}

pub fn tiles(view: &View) -> impl Iterator<Item = CardTile> + '_ {
    [
        CardTile {
            spot: Spot::Stock,
            rect: stock_rect(),
            card: None,
            interactive: view.stock_count > 0,
        },
        CardTile {
            spot: Spot::Card(Source::Waste),
            rect: waste_rect(),
            card: view.waste_top,
            interactive: view.waste_top.is_some(),
        },
    ]
    .into_iter()
    .chain(pyramid_rects().filter_map(|(position, rect)| {
        Some(CardTile {
            spot: Spot::Card(Source::Pyramid(position)),
            rect,
            card: Some(view.card(position)?),
            interactive: view.is_exposed(position),
        })
    }))
}

pub fn hit(view: &View, point: Vec2) -> Option<Spot> {
    // Later tiles are drawn on top, so the last match is the visible one.
    tiles(view)
        .filter(|tile| tile.interactive && tile.rect.contains(point))
        .last()
        .map(|tile| tile.spot)
}

// Prefer the nearest occupied row in the requested direction, then the
// nearest column. Stable tile order resolves the equal-distance case.
fn vertical_target(tiles: &[CardTile], focus: Spot, down: bool) -> Option<Spot> {
    let source = tiles
        .iter()
        .find(|tile| tile.interactive && tile.spot == focus)?;
    if !matches!(source.spot, Spot::Card(Source::Pyramid(_))) {
        return None;
    }
    let distance = |tile: &CardTile| {
        (
            (tile.rect.y - source.rect.y).abs(),
            (tile.rect.x - source.rect.x).abs(),
        )
    };
    tiles
        .iter()
        .filter(|tile| {
            tile.interactive
                && matches!(tile.spot, Spot::Card(Source::Pyramid(_)))
                && if down {
                    tile.rect.y > source.rect.y
                } else {
                    tile.rect.y < source.rect.y
                }
        })
        .min_by(|a, b| {
            let (ay, ax) = distance(a);
            let (by, bx) = distance(b);
            ay.total_cmp(&by).then_with(|| ax.total_cmp(&bx))
        })
        .map(|tile| tile.spot)
}

pub struct PyramidTable {
    game: Game,
    timeline: Timeline,
    focus: Option<Spot>,
    selection: Option<Source>,
    message: &'static str,
}

impl PyramidTable {
    pub fn new(seed: u64) -> Self {
        Self {
            game: Game::new(seed, Profile::SinglePass),
            timeline: Timeline::new(HistoryProfile::PyramidSinglePass, seed),
            focus: Some(Spot::Stock),
            selection: None,
            message: "Match two cards that sum to 13. Remove kings alone.",
        }
    }

    pub fn checkpoint(&self) -> io::Result<Checkpoint> {
        if self.game.outcome() != Outcome::InProgress {
            return Err(io::Error::other(
                "Only in-progress Pyramid deals can be saved",
            ));
        }
        self.timeline.checkpoint(false)
    }

    pub fn progress(&self) -> crate::history::Win {
        self.timeline.progress()
    }
    pub fn set_clock_paused(&mut self, paused: bool) {
        self.timeline
            .set_clock_paused(paused || self.game.outcome() != Outcome::InProgress);
    }

    pub fn attempt_state(&self) -> (AttemptId, Option<Win>) {
        self.timeline
            .attempt_state(self.game.outcome() == Outcome::Won)
    }

    pub fn observe_win(&mut self) -> Option<Win> {
        self.timeline
            .observe_win(self.game.outcome() == Outcome::Won)
    }

    pub fn from_checkpoint(
        saved: Checkpoint,
        legacy: solgame_core::pyramid::Game,
        history: &History,
    ) -> io::Result<Self> {
        let mut game = Game::new(legacy.seed(), legacy.profile());
        for action in &saved.actions {
            let SavedAction::Pyramid(action) = *action else {
                return Err(io::Error::other("Illegal resume action"));
            };
            game.apply(action)
                .map_err(|_| io::Error::other("Illegal resume action"))?;
        }
        if saved.profile != SavedProfile::PyramidSinglePass
            || saved.seed != game.seed()
            || saved.shuffle_version != Game::SHUFFLE_VERSION
            || saved.actions.len() != game.move_count()
            || game.outcome() != Outcome::InProgress
        {
            return Err(io::Error::other(
                "Checkpoint does not match an in-progress Pyramid deal",
            ));
        }
        if history.get(saved.attempt)?.is_some() {
            return Err(io::Error::other(
                "This saved attempt already won; start a fresh deal",
            ));
        }
        let mut active = Self {
            game,
            timeline: Timeline::from_checkpoint(HistoryProfile::PyramidSinglePass, saved)?,
            focus: Some(Spot::Stock),
            selection: None,
            message: "Saved deal resumed.",
        };
        active.keep_focus();
        Ok(active)
    }

    pub const fn game(&self) -> &Game {
        &self.game
    }
    pub const fn focus(&self) -> Option<Spot> {
        self.focus
    }
    pub const fn selection(&self) -> Option<Source> {
        self.selection
    }
    /// The shared rule engine behind this table, for headless comparison.
    pub fn rules(&self) -> &solgame_core::engine::RuleGame {
        self.game.rules()
    }
    /// The board as the renderer sees it; `tiles` lists its click targets.
    pub fn view(&self) -> View {
        self.game.view()
    }
    pub fn is_stuck(&self) -> bool {
        self.game.outcome() == Outcome::Stuck
    }
    pub fn status(&self) -> &'static str {
        match self.game.outcome() {
            Outcome::Won => "You won! The pyramid is clear.",
            Outcome::Stuck => "No legal moves left. Undo, replay, or start a new deal.",
            Outcome::InProgress => self.message,
        }
    }

    pub fn step(&mut self, step: i32) {
        let view = self.game.view();
        let spots: Vec<_> = tiles(&view)
            .filter(|tile| tile.interactive)
            .map(|tile| tile.spot)
            .collect();
        if spots.is_empty() {
            self.focus = None;
            return;
        }
        let current = self
            .focus
            .and_then(|focus| spots.iter().position(|&spot| spot == focus));
        let next = match current {
            Some(index) => (index as i64 + i64::from(step)).rem_euclid(spots.len() as i64) as usize,
            None if step < 0 => spots.len() - 1,
            None => 0,
        };
        self.focus = Some(spots[next]);
    }

    pub fn vertical(&mut self, down: bool) {
        if let Some(focus) = self.focus {
            let tiles: Vec<_> = tiles(&self.game.view()).collect();
            if let Some(next) = vertical_target(&tiles, focus, down) {
                self.focus = Some(next);
            }
        }
    }

    fn keep_focus(&mut self) {
        if self.focus.is_none_or(|focus| {
            !tiles(&self.game.view()).any(|tile| tile.interactive && tile.spot == focus)
        }) {
            self.focus = None;
            self.step(1);
        }
    }
    pub fn activate(&mut self, spot: Spot) {
        let view = self.game.view();
        let Some(tile) = tiles(&view).find(|tile| tile.interactive && tile.spot == spot) else {
            return;
        };
        self.focus = Some(spot);
        let action = match spot {
            Spot::Stock => Action::Draw,
            Spot::Card(source) => {
                let Some(card) = tile.card else {
                    return;
                };
                if card.rank == Rank::King {
                    Action::RemoveKing(source)
                } else if let Some(selected) = self.selection {
                    if selected == source {
                        self.cancel();
                        return;
                    }
                    Action::RemovePair(selected, source)
                } else {
                    self.selection = Some(source);
                    self.message = "Choose a card that makes 13.";
                    return;
                }
            }
        };
        if self.game.apply(action).is_ok() {
            self.timeline.applied(SavedAction::Pyramid(action));
            self.selection = None;
            self.message = match action {
                Action::Draw => "Drew a card to the waste.",
                Action::RemoveKing(_) => "Removed a king.",
                Action::RemovePair(_, _) => "Removed a pair.",
            };
            self.keep_focus();
        } else {
            crate::feedback::rejected();
            self.message = "Those cards cannot be removed together.";
        }
    }

    pub fn cancel(&mut self) {
        self.selection = None;
        self.message = "Selection cleared.";
    }

    pub fn undo(&mut self) {
        self.selection = None;
        if self.game.undo() {
            self.timeline.undone();
            self.message = "Move undone.";
        }
        self.keep_focus();
    }
    pub fn redo(&mut self) {
        self.selection = None;
        if self.game.redo() {
            self.timeline.redone();
            self.message = "Move redone.";
        }
        self.keep_focus();
    }
    pub fn can_redo(&self) -> bool {
        self.game.can_redo()
    }

    pub fn replay(&mut self) {
        *self = Self::new(self.game.seed());
    }
    pub fn new_deal(&mut self) {
        *self = Self::new(self.game.seed().wrapping_add(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::vec2;

    #[test]
    fn vertical_navigation_reaches_a_newly_revealed_card_without_moving() {
        let (mut table, action, reveal, bottom) =
            (0..256)
                .find_map(|seed| {
                    let table = PyramidTable::new(seed);
                    table.game().legal_actions().into_iter().find_map(|action| {
                        let Action::RemovePair(_, _) = action else {
                            return None;
                        };
                        let before = table.game().view();
                        let mut after = table.game().clone();
                        after.apply(action).ok()?;
                        let view = after.view();
                        let reveal = (0..6).filter_map(|column| Position::new(5, column)).find(
                            |&position| !before.is_exposed(position) && view.is_exposed(position),
                        )?;
                        let bottom = (0..7)
                            .filter_map(|column| Position::new(6, column))
                            .find(|&position| view.is_exposed(position))?;
                        Some((PyramidTable::new(seed), action, reveal, bottom))
                    })
                })
                .expect("a seeded bottom pair reveals a card");
        let Action::RemovePair(a, b) = action else {
            unreachable!()
        };
        let bottom = Spot::Card(Source::Pyramid(bottom));
        table.focus = Some(bottom);
        table.vertical(false);
        assert_eq!(table.focus(), Some(bottom));
        table.activate(Spot::Card(a));
        table.activate(Spot::Card(b));
        table.focus = Some(bottom);
        let move_count = table.game().move_count();
        table.vertical(false);
        assert_eq!(table.focus(), Some(Spot::Card(Source::Pyramid(reveal))));
        assert_eq!(table.game().move_count(), move_count);
    }

    #[test]
    fn vertical_navigation_prefers_nearest_exposed_row_and_column() {
        let spots = [
            (6, 3, true),
            (5, 2, false),
            (5, 4, true),
            (5, 3, true),
            (4, 2, true),
        ];
        let tiles: Vec<_> = spots
            .into_iter()
            .map(|(row, col, interactive)| {
                let position = Position::new(row, col).unwrap();
                let rect = pyramid_rects().find(|(pos, _)| *pos == position).unwrap().1;
                CardTile {
                    spot: Spot::Card(Source::Pyramid(position)),
                    rect,
                    card: None,
                    interactive,
                }
            })
            .collect();
        assert_eq!(
            vertical_target(&tiles, tiles[0].spot, false),
            Some(tiles[3].spot)
        );
        assert_eq!(
            vertical_target(&tiles, tiles[3].spot, true),
            Some(tiles[0].spot)
        );
        assert_eq!(vertical_target(&tiles, tiles[0].spot, true), None);
        assert_eq!(vertical_target(&tiles, Spot::Stock, false), None);
    }

    #[test]
    fn seeded_pyramid_win_survives_resume_undo_and_is_counted_once() -> io::Result<()> {
        use crate::history::Variant;
        use crate::resume::{Resumed, Store};

        // Fully legal win from a fresh deal, verified through the controller.
        const REPLAY: &str = "23+25 24+26 18+19 13 D D 27+28 20+28 D D D D D 28 D 17+28 12 8+28 D 22+28 D D 16+28 D 11+28 D D D D D D D 7+28 4 D D D 21+28 14+15 9+10 D 6+28 3+5 2+28 1+28 D";
        fn play(table: &mut PyramidTable, token: &str) {
            fn parse_spot(token: &str) -> Spot {
                let index = token.parse::<usize>().unwrap();
                Spot::Card(Position::from_index(index).map_or(Source::Waste, Source::Pyramid))
            }
            let before = table.game().move_count();
            if token == "D" {
                table.activate(Spot::Stock);
            } else if let Some((a, b)) = token.split_once('+') {
                table.activate(parse_spot(a));
                table.activate(parse_spot(b));
            } else {
                table.activate(parse_spot(token));
            }
            assert_eq!(table.game().move_count(), before + 1, "{token}");
        }

        let mut table = PyramidTable::new(48);
        for token in REPLAY.split_whitespace() {
            play(&mut table, token);
            assert_eq!(table.observe_win(), None);
        }
        let checkpoint = table.checkpoint()?;
        let root = std::env::temp_dir().join(format!(
            "solgame-pyramid-native-win-{}-{:?}",
            std::process::id(),
            checkpoint.attempt
        ));
        let path = root.join("checkpoint");
        let store = Store::new(path.clone());
        let history_dir = root.join("history");
        let history = History::new(history_dir.clone());
        store.save(&checkpoint)?;
        let (stored, Resumed::Pyramid(game)) = store.load()?.unwrap() else {
            panic!("wrong engine")
        };
        let mut resumed = PyramidTable::from_checkpoint(stored, game, &history)?;
        assert_eq!(resumed.observe_win(), None);
        play(&mut resumed, "0+28");
        assert_eq!(resumed.game().outcome(), Outcome::Won);
        let win = resumed.observe_win().unwrap();
        assert_eq!(win.deal.variant, Variant::PyramidSinglePass);
        assert_eq!(win.deal.seed, 48);
        assert_eq!(win.attempt, checkpoint.attempt);
        assert_eq!(win.moves, checkpoint.actions.len() as u64 + 1);
        assert!(win.elapsed_ms >= checkpoint.elapsed_ms);
        assert!(history.record(win)?);
        assert_eq!(resumed.observe_win(), None);
        resumed.undo();
        assert_eq!(resumed.observe_win(), None);
        assert!(resumed.checkpoint().is_err());
        play(&mut resumed, "0+28");
        assert_eq!(resumed.observe_win(), Some(win));
        assert!(!history.record(win)?);
        assert_eq!(history.recent()?, vec![win]);
        let (stored, Resumed::Pyramid(game)) = store.load()?.unwrap() else {
            panic!("wrong engine")
        };
        assert!(PyramidTable::from_checkpoint(stored, game, &history).is_err());
        resumed.replay();
        assert_ne!(resumed.checkpoint()?.attempt, win.attempt);
        assert_eq!(resumed.observe_win(), None);
        std::fs::remove_file(path)?;
        std::fs::remove_dir_all(root)
    }

    #[test]
    fn a_real_stuck_deal_never_produces_a_win() {
        let mut stuck = (0..4096)
            .find_map(|seed| {
                let mut table = PyramidTable::new(seed);
                for _ in 0..24 {
                    table.activate(Spot::Stock);
                }
                (table.game().outcome() == Outcome::Stuck).then_some(table)
            })
            .unwrap();
        assert_eq!(stuck.observe_win(), None);
        assert!(stuck.checkpoint().is_err());
        stuck.undo();
        assert_eq!(stuck.observe_win(), None);
    }

    #[test]
    fn stored_pyramid_draws_restore_and_undo_without_changing_attempt() -> io::Result<()> {
        use crate::resume::{Resumed, Store};
        let mut table = PyramidTable::new(42);
        table.activate(Spot::Stock);
        table.activate(Spot::Stock);
        table.undo();
        let checkpoint = table.checkpoint()?;
        assert_eq!(checkpoint.actions, vec![SavedAction::Pyramid(Action::Draw)]);
        let path = std::env::temp_dir()
            .join("solgame-pyramid-checkpoint")
            .join(format!("{}-{:?}", std::process::id(), checkpoint.attempt));
        let store = Store::new(path.clone());
        store.save(&checkpoint)?;
        let (stored, Resumed::Pyramid(game)) = store.load()?.unwrap() else {
            panic!("wrong engine")
        };
        let history = History::new(path.with_extension("history"));
        let mut restored = PyramidTable::from_checkpoint(stored, game, &history)?;
        assert_eq!(restored.game(), table.game());
        assert_eq!(restored.checkpoint()?.attempt, checkpoint.attempt);
        assert!(restored.checkpoint()?.elapsed_ms >= checkpoint.elapsed_ms);
        restored.undo();
        assert_eq!(restored.game().view().stock_count, 24);
        assert!(restored.checkpoint()?.actions.is_empty());
        restored.replay();
        assert_ne!(restored.checkpoint()?.attempt, checkpoint.attempt);
        std::fs::remove_file(path)
    }

    #[test]
    fn component_rects_fit_default_viewport_and_do_not_overlap() {
        let mut rects: Vec<_> = pyramid_rects().map(|(_, rect)| rect).collect();
        assert_eq!(rects.len(), 28);
        rects.extend([stock_rect(), waste_rect()]);
        for rect in &rects {
            assert!(rect.x >= 0. && rect.x + rect.w <= 1000.);
            assert!(rect.y >= 87. && rect.y + rect.h < 626.);
        }
        // Same-row cards and the stock/waste slots never overlap; rows do.
        let flat: Vec<_> = pyramid_rects().collect();
        for (i, (_, ra)) in flat.iter().enumerate() {
            assert!(flat
                .iter()
                .skip(i + 1)
                .all(|(_, rb)| ra.y != rb.y || !ra.overlaps(rb)));
        }
        for slot in [stock_rect(), waste_rect()] {
            assert!(flat.iter().all(|(_, r)| !r.overlaps(&slot)));
        }
        let game = PyramidTable::new(42);
        let view = game.game().view();
        let (_, covered) = pyramid_rects().next().unwrap();
        assert_eq!(hit(&view, vec2(covered.x + 5., covered.y + 5.)), None);
        let (position, exposed) = pyramid_rects().last().unwrap();
        assert_eq!(
            hit(&view, vec2(exposed.x + 5., exposed.y + 5.)),
            Some(Spot::Card(Source::Pyramid(position)))
        );
    }

    #[test]
    fn controller_applies_pair_and_king_and_replays() {
        for king in [false, true] {
            let (mut table, action) = (0..100)
                .find_map(|seed| {
                    let table = PyramidTable::new(seed);
                    let found = table.game().legal_actions().into_iter().find(|act| {
                        if king {
                            matches!(act, Action::RemoveKing(_))
                        } else {
                            matches!(act, Action::RemovePair(_, _))
                        }
                    });
                    found.map(|action| (table, action))
                })
                .expect("fixture must have a matching legal action");
            let initial = table.game().view();
            match action {
                Action::RemovePair(a, b) => {
                    table.activate(Spot::Card(a));
                    assert_eq!(table.selection(), Some(a));
                    table.activate(Spot::Card(b));
                }
                Action::RemoveKing(a) => table.activate(Spot::Card(a)),
                Action::Draw => unreachable!(),
            }
            assert_eq!(table.game().view().removed_count, if king { 1 } else { 2 });
            table.undo();
            assert_eq!(table.game().view(), initial);
            assert!(table.selection().is_none());
            table.activate(Spot::Stock);
            assert!(table.game().view().waste_top.is_some());
            table.replay();
            assert_eq!(table.game().view(), initial);
        }
    }
}
