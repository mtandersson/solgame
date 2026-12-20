//! Pyramid desktop projection and input controller; the core owns legality.
use crate::auto_pacing::AutoPacing;
use crate::history::{AttemptId, History, Win};
pub use crate::pyramid_game::PyramidGame as Game;
use crate::resume::{
    Action as SavedAction, Checkpoint, HistoryProfile, Profile as SavedProfile, Timeline,
};
use macroquad::prelude::{Rect, Vec2};
use solgame_core::engine::assist;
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

/// The shared drawer's view of this table: every zone at the place the table
/// gives it, drawn stock first and the pyramid cards in row order.
pub fn board(game: &Game) -> crate::generic_board::GenericBoard {
    let rules = game.rules();
    let places = game.zone_slots(stock_rect(), waste_rect(), removed_rect(), pyramid_rects());
    let mut slots = vec![Rect::new(0., 0., 0., 0.); rules.spec().zones.len()];
    let order = places
        .iter()
        .map(|&(zone, rect)| {
            slots[zone.index()] = rect;
            zone
        })
        .collect();
    crate::generic_board::GenericBoard::with_slots(rules, slots, order)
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
    auto: AutoPacing,
    autoplay: bool,
    focus: Option<Spot>,
    selection: Option<Source>,
    message: &'static str,
    voice: crate::announcer::Voice,
}

impl PyramidTable {
    /// What a screen reader or the status bar says now: the last move while
    /// it is fresh, then where focus is (and what is held).
    pub fn announcement(&self) -> String {
        let rules = self.game.rules();
        let source = |source: Source| {
            let zone = self.game.zone_of(source)?;
            // A pyramid card is its own pile; the waste speaks for its top card.
            let index = match source {
                Source::Waste => rules.zone(zone).len().saturating_sub(1),
                Source::Pyramid(_) => 0,
            };
            Some((zone, index))
        };
        let focus = self.focus.and_then(|spot| match spot {
            Spot::Stock => crate::announcer::at(rules, crate::board::Zone::Stock, None),
            Spot::Card(s) => source(s),
        });
        self.voice
            .say(rules, focus, self.selection.and_then(source))
    }

    pub fn new(seed: u64) -> Self {
        Self {
            game: Game::new(seed, Profile::SinglePass),
            timeline: Timeline::new(HistoryProfile::PyramidSinglePass, seed),
            auto: AutoPacing::default(),
            autoplay: false,
            focus: Some(Spot::Stock),
            selection: None,
            message: "Match two cards that sum to 13. Remove kings alone.",
            voice: Default::default(),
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
            auto: AutoPacing::default(),
            autoplay: false,
            focus: Some(Spot::Stock),
            selection: None,
            message: "Saved deal resumed.",
            voice: Default::default(),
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
        self.auto.interrupt(&mut self.autoplay);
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
        self.apply_action(action);
    }

    fn apply_action(&mut self, action: Action) -> bool {
        if self.game.apply(action).is_ok() {
            self.timeline.applied(SavedAction::Pyramid(action));
            self.selection = None;
            self.message = match action {
                Action::Draw => "Drew a card to the waste.",
                Action::RemoveKing(_) => "Removed a king.",
                Action::RemovePair(_, _) => "Removed a pair.",
            };
            self.keep_focus();
            true
        } else {
            crate::feedback::rejected();
            self.message = "Those cards cannot be removed together.";
            false
        }
    }

    pub fn autoplay_enabled(&self) -> bool {
        self.auto.enabled
    }

    pub fn autoplay_running(&self) -> bool {
        self.autoplay
    }

    pub fn inherit_autoplay(&mut self, choice: bool, new_deal: bool) {
        self.auto.inherit(&mut self.autoplay, choice, new_deal);
    }

    pub fn toggle_autoplay(&mut self) {
        self.inherit_autoplay(!self.auto.enabled, true);
        self.message = if self.auto.enabled {
            "Safe autoplay on."
        } else {
            "Safe autoplay off."
        };
    }

    pub fn advance_autoplay(&mut self, now: f64, blocked: bool) {
        if !self.auto.ready(
            &mut self.autoplay,
            now,
            blocked || self.selection.is_some(),
            self.game.rules().is_won(),
        ) || self.auto.stalled(self.game.move_count())
        {
            return;
        }

        let action = assist::removal_finish_plan(self.game.rules())
            .and_then(|plan| plan.first().copied())
            .and_then(|action| self.game.legacy_for(action));
        let applied = action.is_some_and(|action| self.apply_action(action));
        if self.game.rules().is_won() {
            self.auto.pause(&mut self.autoplay);
        } else if !applied {
            self.auto.stall(self.game.move_count());
            self.message = "No proven safe automatic move.";
        }
    }

    pub fn cancel(&mut self) {
        self.auto.interrupt(&mut self.autoplay);
        self.selection = None;
        self.message = "Selection cleared.";
    }

    pub fn undo(&mut self) {
        self.auto.clear_stall();
        self.auto.pause(&mut self.autoplay);
        self.selection = None;
        if self.game.undo() {
            self.timeline.undone();
            self.message = "Move undone.";
        }
        self.keep_focus();
    }
    pub fn redo(&mut self) {
        self.auto.clear_stall();
        self.auto.pause(&mut self.autoplay);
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
        self.replace_deal(self.game.seed());
    }
    pub fn new_deal(&mut self) {
        self.replace_deal(self.game.seed().wrapping_add(1));
    }

    fn replace_deal(&mut self, seed: u64) {
        let choice = self.autoplay_enabled();
        *self = Self::new(seed);
        self.inherit_autoplay(choice, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::vec2;

    #[test]
    fn the_shared_board_places_every_zone_where_the_table_does() {
        let table = PyramidTable::new(7);
        let game = table.game();
        let board = board(game);
        let rules = game.rules();
        assert_eq!(board.draw_order(rules).len(), rules.spec().zones.len());
        let rect_of = |source| board.slot(game.zone_of(source).unwrap()).unwrap();
        for (position, rect) in pyramid_rects() {
            let got = rect_of(Source::Pyramid(position));
            assert_eq!(
                (got.x, got.y, got.w, got.h),
                (rect.x, rect.y, rect.w, rect.h)
            );
        }
        let (got, want) = (rect_of(Source::Waste), waste_rect());
        assert_eq!((got.x, got.y), (want.x, want.y));
        let stock = rules.spec().first_of(solgame_core::engine::ZoneRole::Stock);
        let got = board.slot(stock.unwrap()).unwrap();
        assert_eq!((got.x, got.y), (stock_rect().x, stock_rect().y));
    }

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

    #[test]
    fn seeded_pyramid_win_survives_resume_undo_and_is_counted_once() -> io::Result<()> {
        use crate::history::Variant;
        use crate::resume::{Resumed, Store};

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
    fn native_pyramid_auto_waits_for_stock_and_respects_the_manual_pair() -> io::Result<()> {
        let mut table = PyramidTable::new(3466);
        const PREFIX: &str = "24 25+26 18+21 D D 23+28 D D 19+28 D 22+28 15+16 D D 13+28 D D D 27+28 D D 20+28 14+28 D 10+28 D 28 D D D 28 D D D D 17+28 11+12 6+28 8+9 D D 7+28 4+5 2 D";
        let mut replay: Vec<_> = PREFIX.split_whitespace().collect();
        assert_eq!(replay.pop(), Some("D"));
        for token in replay {
            play(&mut table, token);
        }
        let before = table.game().move_count();
        table.toggle_autoplay();
        table.advance_autoplay(0., false);
        assert!(table.autoplay_enabled() && table.autoplay_running());
        assert_eq!(table.game().view().stock_count, 1);
        assert_eq!(table.game().move_count(), before);
        play(&mut table, "D");
        assert_eq!(table.game().view().stock_count, 0);
        assert!(!table.autoplay_running());

        let source = |index| Source::Pyramid(Position::from_index(index).unwrap());
        let wins = [3, 1, 0].map(|index| Action::RemovePair(source(index), Source::Waste));
        let plan = assist::removal_finish_plan(table.rules()).expect("stockless visible win");
        let legacy: Vec<_> = plan
            .into_iter()
            .map(|action| table.game().legacy_for(action).unwrap())
            .collect();
        assert_eq!(legacy, wins);
        let checkpoint = table.checkpoint()?;
        let initial = table.game().clone();
        let mut expected = initial.clone();
        let top = source(3);
        table.activate(Spot::Card(top));
        assert_eq!(table.selection(), Some(top));
        table.advance_autoplay(1., false);
        assert_eq!(table.selection(), Some(top));
        assert_eq!(table.game(), &initial);

        table.cancel();
        table.advance_autoplay(2., true);
        assert!(!table.autoplay_running());
        table.advance_autoplay(3., false);
        assert!(table.autoplay_running());
        assert_eq!(table.game(), &initial);
        table.advance_autoplay(3.1, false);
        assert_eq!(table.game(), &initial);
        let mut before_last = initial;
        for (i, action) in wins.into_iter().enumerate() {
            before_last = expected.clone();
            expected.apply(action).unwrap();
            table.advance_autoplay(4. + 10. * i as f64, false);
            assert_eq!(table.game(), &expected);
            assert_eq!(
                table.progress().moves,
                checkpoint.actions.len() as u64 + i as u64 + 1
            );
        }
        assert!(table.game().outcome() == Outcome::Won);
        assert!(table.autoplay_enabled() && !table.autoplay_running());
        table.advance_autoplay(50., false);
        assert_eq!(table.progress().moves, checkpoint.actions.len() as u64 + 3);

        table.undo();
        assert_eq!(table.game(), &before_last);
        let mut saved_actions = checkpoint.actions.clone();
        saved_actions.extend(wins[..2].iter().copied().map(SavedAction::Pyramid));
        assert_eq!(table.checkpoint()?.actions, saved_actions);
        table.advance_autoplay(100., false);
        assert_eq!(table.game(), &before_last);
        assert!(table.autoplay_enabled() && !table.autoplay_running());
        table.redo();
        assert_eq!(table.game(), &expected);
        assert!(!table.autoplay_running());
        assert_eq!(table.observe_win().unwrap().attempt, checkpoint.attempt);
        assert!(table.observe_win().is_none());
        table.replay();
        assert!(table.autoplay_enabled() && table.autoplay_running());
        table.new_deal();
        assert_eq!(table.game().seed(), 3467);
        assert!(table.autoplay_enabled() && table.autoplay_running());
        Ok(())
    }

    #[test]
    fn native_pyramid_auto_refuses_a_legal_move_when_the_line_does_not_win() {
        let mut table = PyramidTable::new(1);
        const REPLAY: &str = "D D 28 D 28 D D 23+28 D 26+28 D D 21+28 D 24+28 D D D 25+28 D 28 D D D 22+28 16 D D D D 18+28 D D D D";
        for token in REPLAY.split_whitespace() {
            play(&mut table, token);
        }
        let initial = table.game().clone();
        assert_eq!(table.game().view().stock_count, 0);
        assert!(table
            .game()
            .legal_actions()
            .iter()
            .any(|action| { matches!(action, Action::RemovePair(..) | Action::RemoveKing(_)) }));
        assert!(assist::removal_finish_plan(table.rules()).is_none());
        table.toggle_autoplay();
        for now in [0., 1., 5.] {
            table.advance_autoplay(now, false);
            assert_eq!(table.game(), &initial);
            assert!(table.autoplay_enabled() && table.autoplay_running());
        }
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

    #[test]
    fn pyramid_announces_the_stock_a_draw_and_the_waste() {
        let mut table = PyramidTable::new(5);
        assert_eq!(table.announcement(), "Stock, 24 cards");
        table.activate(Spot::Stock);
        let said = table.announcement();
        assert!(said.starts_with("Drew "), "{said}");
        assert!(said.ends_with("Stock, 23 cards"), "{said}");
    }
}
