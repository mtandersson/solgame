use solgame_app::generic_board::GenericBoard;
use solgame_app::generic_table::{GenericTable, Spot as GenericSpot};
use solgame_app::stock_display::{StockAmounts, StockDisplay};
use solgame_core::engine::{
    Action as EngineAction, Game as _, Outcome as GenericOutcome, RuleGame, ZoneId, ZoneRole,
};
mod appearance;
mod appearance_panel;
mod art;
mod auto_policy;
mod autosave;
mod board_render;
mod card_flight;
mod card_overview;
mod card_peek;
mod catalog;
mod chrome;
mod context_menu;
mod daily;
mod deal_motion;
mod deal_picker;
mod drop_targets;
mod foundation_motion;
mod motion_speed;
mod notes;
mod palette;
mod pause;
mod practice;
mod shared_card_art;
mod spacing_setting;
use crate::palette::palette;
use solgame_app::freecell_table;
mod held;
mod help_map;
mod hint_cue;
mod history_replay;
mod pile_help;
mod piles;
mod recent_games;
mod rules_help;
mod run_clear;
mod shortcut_help;
mod sound;
mod spider_table;
mod statistics;
mod table_input;
mod table_theme;
use table_input::{Gesture, Navigation, navigation, release};
mod variant;
mod victory;
mod view_options;
mod viewport;
mod win_dialog;
mod window_size;

use appearance::{Appearance, InputStyle};
use appearance_panel::{FacePicker, FacePickerAction, Panel};
use art::{
    board_band, board_face, card_back_themed, centered, draw_flights, face_band, face_themed,
    focus_frame, frame, pip, plate, rgb, words,
};
use catalog::{Catalog, CatalogAction};
use deal_motion::{DealMotion, DealPointer, Dealt};
use foundation_motion::FoundationMotion;
use freecell_table::{FreeTable, Spot as FreeSpot};
use macroquad::prelude::*;
#[cfg(test)]
use solgame_app::history::Variant;
use solgame_app::history::{AttemptId, History, Outcome, RecordedScore, Summary, Win};
use solgame_app::klondike_game::KlondikeGame as Game;
use solgame_app::pyramid_board::{self, PyramidTable, Spot as PyramidSpot};
use solgame_app::resume::{Profile as CheckpointProfile, Resumed, Store};
use solgame_app::session::{Command as SessionCommand, dispatch};
use solgame_app::table::{Spot, Table};
use solgame_core::scoring::Mode as ScoringMode;
use solgame_core::{DrawProfile, KlondikeLayout, Suit};
use spider_table::{SpiderTable, Spot as SpiderSpot};
use variant::Variant as CatalogVariant;
use victory::{FreeVictory, Victory};
use viewport::Viewport;

const W: f32 = 1000.;
const H: f32 = 685.;
const CW: f32 = 117.;
const CH: f32 = 145.;
const TOP: f32 = 108.;

const LAYOUT: solgame_app::board::BoardLayout = solgame_app::board::BoardLayout::KLONDIKE;
use solgame_app::board::Zone;

fn slot(spot: Spot) -> Rect {
    let zone = match spot {
        Spot::Stock => Zone::Stock,
        Spot::Waste => Zone::Waste,
        Spot::Base(suit) => Zone::Foundation(suit),
        Spot::Column(column, _) => Zone::Column(column),
    };
    LAYOUT
        .slot(zone)
        .expect("Klondike spot appears on the board")
}
fn column_layout(game: &Game, column: usize) -> Vec<Rect> {
    LAYOUT.column(game, column)
}
fn waste_rect(game: &Game, index: usize) -> Rect {
    let mut r = slot(Spot::Waste);
    if game.draw_profile() == DrawProfile::Three {
        r.y = TOP - 19. + index as f32 * 25.;
    }
    r
}

fn waste_count(game: &Game) -> usize {
    game.waste_fan()
}

fn waste_top(game: &Game) -> Rect {
    if game.waste().is_empty() {
        slot(Spot::Waste)
    } else {
        waste_rect(game, waste_count(game) - 1)
    }
}

/// Pick up the cards a press on `spot` would move, for drawing under the pointer.
fn klondike_held(table: &Table, spot: Spot, press: Vec2) -> Option<held::Held> {
    match spot {
        Spot::Column(c, i)
            if if table.game.is_whitehead() {
                table.game.can_pick_up_whitehead(c, i)
            } else {
                table.game.column(c).get(i).is_some_and(|t| t.face_up)
            } =>
        {
            let rects = column_layout(&table.game, c);
            let cards: Vec<_> = table.game.column(c)[i..]
                .iter()
                .zip(&rects[i..])
                .map(|(t, &r)| (t.card, r))
                .collect();
            held::Held::lift(held::Source::Column(c, i), press, &cards)
        }
        Spot::Waste => {
            let card = *table.game.waste().last()?;
            held::Held::lift(
                held::Source::Waste,
                press,
                &[(card, waste_top(&table.game))],
            )
        }
        _ => None,
    }
}

/// The legacy Spider profiles lift only same-suit descending runs.
fn is_suited_run(cards: &[solgame_core::Card]) -> bool {
    cards
        .windows(2)
        .all(|w| w[0].rank.value() == w[1].rank.value() + 1 && w[0].suit == w[1].suit)
}

fn free_held(table: &FreeTable, spot: FreeSpot, press: Vec2) -> Option<held::Held> {
    match spot.0 {
        Zone::Column(c) => {
            let cards = table.game.columns().get(c)?.get(spot.1..)?;
            if !table.game.is_ordered_run(cards)
                || (!table.game.profile().can_move_runs() && cards.len() != 1)
            {
                return None;
            }
            let rects = table.layout().column(&table.game, c);
            let lifted: Vec<_> = cards
                .iter()
                .zip(&rects[spot.1..])
                .map(|(&card, &r)| (card, r))
                .collect();
            held::Held::lift(held::Source::Column(c, spot.1), press, &lifted)
        }
        Zone::Cell(i) => {
            let card = (*table.game.cells().get(i)?)?;
            let rect = table.layout().slot(spot.0)?;
            held::Held::lift(held::Source::Cell(i), press, &[(card, rect)])
        }
        _ => None,
    }
}

fn spider_held(table: &SpiderTable, spot: SpiderSpot, press: Vec2) -> Option<held::Held> {
    let Zone::Column(c) = spot.0 else {
        return None;
    };
    let tail = table.game.columns().get(c)?.get(spot.1..)?;
    if tail.is_empty() || tail.iter().any(|t| !t.face_up) {
        return None;
    }
    let faces: Vec<_> = tail.iter().map(|&t| spider_table::card_face(t)).collect();
    let liftable = table
        .game
        .generic_can_lift(c, spot.1)
        .unwrap_or_else(|| is_suited_run(&faces))
        || table.game.can_lift_compound(c, spot.1);
    if !liftable {
        return None;
    }
    let rects = table.layout().column(&table.game, c);
    let lifted: Vec<_> = faces
        .iter()
        .zip(&rects[spot.1..])
        .map(|(&f, &r)| (f, r))
        .collect();
    let zone = table.game.rules().spec().zones_of(ZoneRole::Tableau)[c];
    held::Held::lift(held::Source::Zone(zone, spot.1), press, &lifted)
}

/// A card released by a drag glides from the pointer to where the board
/// puts it, which is back home when the drop was refused.
fn generic_hit(table: &GenericTable, p: Vec2) -> Option<GenericSpot> {
    host::BoardView {
        game: &table.game,
        board: &GenericBoard::new(&table.game, generic_layout(table)),
    }
    .hit(p)
    .map(|hit| GenericSpot {
        zone: hit.zone,
        index: hit.index,
    })
}

fn pyramid_click(
    active: &mut PyramidTable,
    spot: PyramidSpot,
    look: Appearance,
    clicks: &mut table_input::Clicks,
) {
    let single = look.single && look.input != InputStyle::Drag && active.selection().is_none();
    active.activate(spot);
    if single {
        if let Some(zone) = active
            .selection()
            .and_then(|src| active.game().zone_of(src))
        {
            let mut partners = active
                .rules()
                .legal_actions()
                .into_iter()
                .filter_map(|a| match a {
                    EngineAction::Pair(a, b) if a == zone => Some(b),
                    EngineAction::Pair(a, b) if b == zone => Some(a),
                    _ => None,
                });
            if let Some(other) = partners
                .next()
                .filter(|_| partners.next().is_none())
                .and_then(|z| active.game().source(z))
            {
                active.activate(PyramidSpot::Card(other));
                clicks.committed();
            }
        }
    }
}
fn spider_click(
    spider: &mut SpiderTable,
    source: SpiderSpot,
    mouse: Vec2,
    look: Appearance,
    clicks: &mut table_input::Clicks,
    motion: &mut DealMotion,
    reduced_motion: bool,
) {
    if look.input != InputStyle::Drag || source.0 == Zone::Stock {
        let single = look.single
            && spider.selected.is_none()
            && spider_hit(spider, mouse) == Some(source)
            && clicks.is_click();
        spider_activate(spider, source, motion, reduced_motion);
        if single && spider.selected == Some(source) {
            if let Zone::Column(from) = source.0 {
                let target = {
                    let mut targets = drop_targets::spider_targets(spider, from, source.1);
                    targets.next().filter(|_| targets.next().is_none())
                };
                if let Some(to) = target {
                    spider.transfer(source, SpiderSpot(Zone::Column(to), 0));
                    clicks.committed();
                }
            }
        }
    }
}
fn klondike_click(
    table: &mut Table,
    source: Spot,
    exact: bool,
    clicks: &mut table_input::Clicks,
    look: Appearance,
) {
    if look.input == InputStyle::Drag && source != Spot::Stock {
        return;
    }
    let single = look.single && clicks.is_click() && exact && table.selected.is_none();
    let double = clicks.finish(
        table_input::BoardCard::Klondike(source),
        exact,
        table.selected == Some(source),
    );
    if double
        && table.quick_at(
            source,
            look.double_foundation.unwrap_or(true),
            look.double_tableau,
        )
    {
        return;
    }
    table.activate(source);
    if single && table.selected == Some(source) {
        let src = match source {
            Spot::Column(c, i) => held::Source::Column(c, i),
            Spot::Waste => held::Source::Waste,
            _ => return,
        };
        if let [target] = drop_targets::klondike_targets(table, src)[..] {
            table.activate(target);
            clicks.committed();
        }
    }
}

fn free_click(
    free: &mut FreeTable,
    source: FreeSpot,
    exact: bool,
    clicks: &mut table_input::Clicks,
    look: Appearance,
) {
    if look.input == InputStyle::Drag {
        return;
    }
    let single = look.single && clicks.is_click() && exact && free.selected.is_none();
    let double = clicks.finish(
        table_input::BoardCard::FreeCell(source),
        exact,
        free.selected == Some(source),
    );
    if double
        && free.quick_at(
            source,
            look.double_foundation.unwrap_or(true),
            look.double_tableau,
        )
    {
        return;
    }
    free.activate(source);
    if single && free.selected == Some(source) {
        let src = match source.0 {
            Zone::Column(c) => held::Source::Column(c, source.1),
            Zone::Cell(c) => held::Source::Cell(c),
            _ => return,
        };
        if let [target] = drop_targets::free_targets(free, src)[..] {
            free.transfer(source, FreeSpot(target, 0));
            clicks.committed();
        }
    }
}

fn shared_click(
    active: &mut GenericTable,
    spot: GenericSpot,
    mouse: Vec2,
    clicks: &mut table_input::Clicks,
    look: Appearance,
) {
    if look.input == InputStyle::Drag && active.needs_drag(spot) {
        return;
    }
    let exact = generic_hit(active, mouse) == Some(spot);
    let single = look.input != InputStyle::Drag
        && look.single
        && clicks.is_click()
        && exact
        && active.selected.is_none();
    let double = clicks.finish(
        table_input::BoardCard::Shared(spot),
        exact,
        active.selected == Some(spot),
    );
    if !double
        || !active.quick_move_at(
            spot,
            look.double_foundation.unwrap_or(false),
            look.double_tableau,
        )
    {
        active.activate(spot);
        if single && active.selected == Some(spot) {
            if let Some(target) = active.only_target() {
                active.activate(target);
                clicks.committed();
            }
        }
    }
}

#[test]
fn shared_double_click_uses_exact_hit_and_independent_preferences() {
    for (home, tableau, expected) in [
        (None, false, 0),
        (Some(true), true, 1),
        (Some(false), true, 1),
    ] {
        let mut t = GenericTable::new("klondike-draw1", 36).unwrap();
        let zones = t.game.spec().zones_of(ZoneRole::Tableau);
        let zone = zones[5];
        let board = GenericBoard::new(&t.game, generic_layout(&t));
        let point = board.card_rects(&t.game, zone).last().unwrap().center();
        let mut clicks = table_input::Clicks::default();
        let look = Appearance {
            double_foundation: home,
            double_tableau: tableau,
            right_foundation: Some(true),
            ..Appearance::default()
        };
        for at in [0., 0.15] {
            let spot = generic_hit(&t, point).unwrap();
            clicks.update(at, point, true, false);
            shared_click(&mut t, spot, point, &mut clicks, look);
        }
        assert_eq!(t.game.move_count(), expected);
        assert_eq!(
            t.game.zone(zones[1]).len(),
            if home == Some(false) { 3 } else { 2 }
        );
        if expected == 1 {
            t.undo();
            assert_eq!(t.game.zone(zone).len(), 6);
        }
    }
}

#[test]
fn shared_click_spends_buried_draw_on_the_exact_card() {
    use solgame_core::engine::fan::THREE_SHUFFLES_AND_A_DRAW;

    for input in InputStyle::ALL {
        let look = Appearance {
            input,
            ..Appearance::default()
        };
        let mut table = GenericTable::new(THREE_SHUFFLES_AND_A_DRAW, 9).unwrap();
        let board = GenericBoard::new(&table.game, generic_layout(&table));
        let from = ZoneId(1);
        let to = ZoneId(18);
        let ace = table.game.zone(from)[0];
        let card = board.card_rects(&table.game, from)[0];
        let buried_point = vec2(card.center().x, card.y + 3.);
        let target_point = board.slot(to).unwrap().center();
        let mut clicks = table_input::Clicks::default();
        let spot = generic_hit(&table, buried_point).unwrap();
        assert_eq!((spot.zone, spot.index), (from, 0));
        clicks.update(0., buried_point, true, false);
        shared_click(&mut table, spot, buried_point, &mut clicks, look);
        assert_eq!(table.selected, Some(spot));
        let target = generic_hit(&table, target_point).unwrap();
        assert_eq!(target.zone, to);
        clicks.update(1., target_point, true, false);
        shared_click(&mut table, target, target_point, &mut clicks, look);
        assert_eq!(table.game.zone(to), &[ace]);
        assert!(!table.game.remaining_buried_draw());
    }
}

/// A same-pile pairing drag must never turn into a single-card removal,
/// including a quick drag whose held card has not been painted yet.
fn generic_release_is_click(
    table: &GenericTable,
    origin: Option<Vec2>,
    mouse: Vec2,
    was_held: bool,
) -> bool {
    !was_held
        && (table.game.spec().pair.is_none()
            || origin.is_some_and(|point| point.distance(mouse) <= table_input::DRAG_DISTANCE))
}

#[cfg(test)]
#[test]
fn same_pile_king_drag_is_not_a_click_even_without_a_painted_held_card() {
    let table = GenericTable::new("thirteens", 0).unwrap();
    let start = vec2(100., 100.);
    assert!(generic_release_is_click(&table, Some(start), start, false));
    assert!(!generic_release_is_click(&table, Some(start), start, true));
    assert!(!generic_release_is_click(
        &table,
        Some(start),
        start + vec2(table_input::DRAG_DISTANCE + 1., 0.),
        false
    ));
}

/// The cards a drag from `spot` carries, at their resting places.
fn generic_held(table: &GenericTable, spot: GenericSpot, press: Vec2) -> Option<held::Held> {
    let (zone, from) = table.lift(spot)?;
    let rects = GenericBoard::new(&table.game, generic_layout(table)).card_rects(&table.game, zone);
    let lifted: Vec<_> = table.game.zone(zone)[from..]
        .iter()
        .zip(rects.get(from..)?)
        .map(|(state, &rect)| (state.card, rect))
        .collect();
    held::Held::lift(held::Source::Zone(zone, from), press, &lifted)
}

fn launch_held(held: &held::Held, pointer: Vec2) {
    let mut held = held.clone();
    held.follow(pointer);
    card_flight::with(|f| {
        for (card, rect) in held.rects() {
            f.launch(card, rect);
        }
    });
}

/// Keep dragging the lifted cards under the pointer, lifting them first once
/// the press has moved far enough to be a drag.
fn drag_held(
    previous: Option<held::Held>,
    press: Option<Vec2>,
    pointer: Vec2,
    lift: impl FnOnce(Vec2) -> Option<held::Held>,
) -> Option<held::Held> {
    let press = press.filter(|p| p.distance(pointer) > table_input::DRAG_DISTANCE)?;
    let mut lifted = previous.or_else(|| lift(press))?;
    lifted.follow(pointer);
    Some(lifted)
}

fn klondike_top_spots(game: &Game) -> impl Iterator<Item = Spot> {
    game.has_stock()
        .then_some(Spot::Stock)
        .into_iter()
        .chain(game.has_waste().then_some(Spot::Waste))
        .chain(Suit::ALL.into_iter().map(Spot::Base))
}

fn hit(table: &Table, p: Vec2) -> Option<Spot> {
    for s in klondike_top_spots(&table.game) {
        if (if s == Spot::Waste {
            waste_top(&table.game)
        } else {
            slot(s)
        })
        .contains(p)
        {
            return Some(s);
        }
    }
    LAYOUT
        .hit_tableau(&table.game, p)
        .map(|(col, card)| Spot::Column(col, card))
}
/// Secondary input is allowed only on an unobstructed, idle board.
fn right_click_allowed(pressed: bool, overlay: bool, gesture_busy: bool, dealing: bool) -> bool {
    pressed && !overlay && !gesture_busy && !dealing
}

fn quick_klondike(table: &mut Table, mouse: Vec2, look: Appearance) -> bool {
    hit(table, mouse).is_some_and(|spot| {
        table.quick_at(
            spot,
            look.right_foundation.unwrap_or(true),
            look.right_tableau,
        )
    })
}

fn empty(r: Rect, caption: Option<&str>) {
    if view_options::current().contrast {
        plate(r, 5., WHITE);
        plate(Rect::new(r.x + 3., r.y + 3., r.w - 6., r.h - 6.), 3., BLACK);
    } else {
        plate(r, 5., rgb(0x35685c));
        plate(
            Rect::new(r.x + 1.5, r.y + 1.5, r.w - 3., r.h - 3.),
            4.,
            rgb(0x214c41),
        );
    }
    if let Some(t) = caption {
        centered(t, r.x + r.w / 2., r.y + r.h / 2. + 5., 17., rgb(0xa5bcaa));
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Auto,
    Finish,
    Undo,
    Redo,
    Restart,
    New,
    Rules,
}
const BTNS: [(Action, &str, f32, f32); 6] = [
    (
        Action::Redo,
        "Redo (Ctrl+Y)",
        chrome::Tool::Redo.rect().x,
        chrome::Tool::Redo.rect().w,
    ),
    (
        Action::Finish,
        "Finish (F8)",
        chrome::Tool::Finish.rect().x,
        chrome::Tool::Finish.rect().w,
    ),
    (
        Action::Auto,
        "Auto: off (F7)",
        chrome::Tool::Auto.rect().x,
        chrome::Tool::Auto.rect().w,
    ),
    (
        Action::Undo,
        "Undo (U)",
        chrome::Tool::Undo.rect().x,
        chrome::Tool::Undo.rect().w,
    ),
    (
        Action::Restart,
        "Replay (R)",
        chrome::Tool::Replay.rect().x,
        chrome::Tool::Replay.rect().w,
    ),
    (
        Action::New,
        "New (N)",
        chrome::Tool::New.rect().x,
        chrome::Tool::New.rect().w,
    ),
];
const RULES_BUTTON: (Action, &str, f32, f32) = (
    Action::Rules,
    "",
    chrome::Tool::Draw.rect().x,
    chrome::Tool::Draw.rect().w,
);
fn button_rect(x: f32, w: f32) -> Rect {
    Rect::new(x, chrome::Tool::New.rect().y, w, chrome::HEIGHT)
}
/// End a frame, drawing any open menu above the game first.
async fn present() {
    win_dialog::draw();
    chrome::draw_menu(pointer());
    next_frame().await
}
fn pointer() -> Vec2 {
    let (x, y) = mouse_position();
    Viewport::new(vec2(screen_width(), screen_height()), vec2(W, H)).pointer(vec2(x, y))
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum AutoIndicator {
    Off,
    On,
    Paused,
}

impl AutoIndicator {
    fn new(enabled: bool, running: bool) -> Self {
        match (enabled, running) {
            (false, _) => Self::Off,
            (true, true) => Self::On,
            (true, false) => Self::Paused,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Off => "Auto: off",
            Self::On => "Auto: on",
            Self::Paused => "Paused",
        }
    }
}

/// Draw the toolbar buttons a game offers. A pending confirmation highlights its button.
fn redo_pressed() -> bool {
    use KeyCode::*;
    (is_key_down(LeftControl) || is_key_down(RightControl))
        && (is_key_pressed(chrome::Tool::Redo.code())
            || ((is_key_down(LeftShift) || is_key_down(RightShift))
                && is_key_pressed(chrome::Tool::Undo.code())))
}
fn toolbar(
    can_redo: bool,
    tools: &[chrome::Tool],
    confirm: Option<Action>,
    auto: AutoIndicator,
    finishing: bool,
    draw: Option<DrawProfile>,
) {
    use chrome::Tool;
    let mouse = pointer();
    for &tool in tools {
        let pending = match tool {
            Tool::New => confirm == Some(Action::New),
            Tool::Replay => confirm == Some(Action::Restart),
            Tool::Undo => confirm == Some(Action::Undo),
            Tool::Finish => confirm == Some(Action::Finish),
            Tool::Auto => confirm == Some(Action::Auto),
            Tool::Draw => confirm == Some(Action::Rules),
            _ => false,
        };
        let label = if pending {
            Some("Confirm?")
        } else {
            match tool {
                Tool::Auto => Some(auto.label()),
                Tool::Finish if finishing => Some("Stop"),
                Tool::Draw => Some(match draw {
                    Some(DrawProfile::Three) => "Draw 3",
                    _ => "Draw 1",
                }),
                _ => None,
            }
        };
        if tool == Tool::Redo && !can_redo {
            chrome::disabled(tool);
            continue;
        }
        chrome::note_shown(tool);
        chrome::button(
            tool,
            label,
            pending || (tool == Tool::Auto && auto != AutoIndicator::Off),
            mouse,
        );
    }
}
fn cycle_appearance(look: &mut Appearance, index: usize) {
    preview_choice(look, index, false);
    persist_appearance(*look);
}
fn next_foundation(value: Option<bool>) -> Option<bool> {
    match value {
        None => Some(true),
        Some(true) => Some(false),
        Some(false) => None,
    }
}
fn preview_choice(look: &mut Appearance, index: usize, back: bool) {
    match index {
        0 => look.table = look.table.next(),
        1 => look.face = look.face.next(),
        2 => look.back = look.back.next(),
        3 => look.reduced_motion = !look.reduced_motion,
        6 => look.show_stuck = !look.show_stuck,
        5 => look.show_timer = !look.show_timer,
        7 => look.auto_move = !look.auto_move,
        8 => look.drop_hints = !look.drop_hints,
        appearance_panel::INPUT => {
            look.input = InputStyle::ALL[(look.input as usize + if back { 2 } else { 1 }) % 3]
        }
        appearance_panel::SINGLE => look.single = !look.single,
        appearance_panel::FORCED_REVEALS => look.forced_reveals = !look.forced_reveals,
        16 => look.right_foundation = next_foundation(look.right_foundation),
        18 => look.double_foundation = next_foundation(look.double_foundation),
        19 => look.double_tableau = !look.double_tableau,
        17 => look.right_tableau = !look.right_tableau,
        9 => look.style = look.style.change(back),
        10 => {
            look.draw = if look.draw == DrawProfile::One {
                DrawProfile::Three
            } else {
                DrawProfile::One
            }
        }
        14 => look.four_colour = !look.four_colour,
        appearance_panel::SCORING => {
            let modes = appearance_panel::SCORE_MODES;
            let current = appearance_panel::score_index(look.scoring);
            look.scoring = modes[(current + if back { modes.len() - 1 } else { 1 }) % modes.len()];
        }
        11 => *look = Appearance::default(),
        4 => look.confirm_abandon = !look.confirm_abandon,
        _ => {}
    }
}

#[test]
fn forced_reveal_option_preview_keeps_safe_auto_separate() {
    let mut look = Appearance::default();
    preview_choice(&mut look, appearance_panel::FORCED_REVEALS, false);
    assert!(look.forced_reveals && !look.auto_move);
    preview_choice(&mut look, 7, false);
    assert!(look.forced_reveals && look.auto_move);
    preview_choice(&mut look, appearance_panel::FORCED_REVEALS, false);
    assert!(!look.forced_reveals && look.auto_move);
    preview_choice(&mut look, 11, false);
    assert!(!look.forced_reveals && !look.auto_move);
}

fn persist_appearance(look: Appearance) {
    look.publish();
    if let Err(error) = look.save() {
        eprintln!("Could not save appearance: {error}");
    }
}
fn draw_foundation_motion(motion: &FoundationMotion, now: f64) {
    for (suit, phase) in motion.active(now) {
        let rect = slot(Spot::Base(suit));
        let margin = 1.5 + phase * 4.0;
        let mut color = rgb(0xffd88b);
        color.a = (1.0 - phase) * 0.82;
        draw_rectangle_lines(
            rect.x - margin,
            rect.y - margin,
            rect.w + margin * 2.0,
            rect.h + margin * 2.0,
            2.0,
            color,
        );
    }
}

thread_local! {
    static DEALING: std::cell::RefCell<Vec<(Rect, Option<solgame_core::Card>)>> = const {
        std::cell::RefCell::new(Vec::new())
    };
}

/// Register a card in the shared opening draw pass; true means paint its
/// authoritative face at the destination now.
#[cfg(test)]
fn paint_dealt(
    motion: DealMotion,
    origin: Rect,
    (ordinal, total): (usize, usize),
    target: Rect,
    card: solgame_core::Card,
    face_up: bool,
) -> bool {
    paint_deal_frame(
        motion,
        motion.place(origin, ordinal, total, target),
        card,
        face_up,
    )
}

fn paint_deal_frame(
    motion: DealMotion,
    frame: Dealt,
    card: solgame_core::Card,
    face_up: bool,
) -> bool {
    match frame {
        Dealt::Waiting => false,
        Dealt::Flying(at) => {
            // An opening card leaves the source face down and is revealed
            // only once the settled board shows it. Spider's later stock row
            // retains its existing face-up motion.
            let face = (motion.is_spider_stock_row() && face_up).then_some(card);
            DEALING.with(|d| d.borrow_mut().push((at, face)));
            false
        }
        Dealt::Landed => true,
    }
}

/// Draw the cards flying out of the deck above everything else.
fn draw_dealing(look: Appearance) {
    for (rect, face) in DEALING.with(|d| std::mem::take(&mut *d.borrow_mut())) {
        if let Some(card) = face {
            face_themed(rect, card, look.face);
        } else {
            card_back_themed(rect, look.back);
        }
    }
}

const MODE_RECT: Rect = chrome::Tool::Change.rect();
const HISTORY_RECT: Rect = chrome::Tool::History.rect();
const HELP_RECT: Rect = chrome::Tool::Help.rect();
const HELP_CLOSE: Rect = Rect::new(798., 596., 100., 35.);
const HELP_RULES: Rect = Rect::new(660., 58., 102., 37.);
const HELP_SHORTCUTS: Rect = Rect::new(774., 58., 124., 37.);
const PICKER_RULES_CLOSE: Rect = Rect::new(738., 596., 160., 35.);
const HELP_BODY: Rect = Rect::new(102., 114., 796., 468.);
const HISTORY_CLOSE: Rect = Rect::new(707., 528., 102., 35.);
const HISTORY_PANEL: Rect = Rect::new(38., 94., 924., 492.);

const HISTORY_VIEW: Rect = Rect::new(632., 124., 177., 36.);
const HISTORY_FILTER: Rect = Rect::new(432., 124., 190., 36.);
const HISTORY_GAME: Rect = Rect::new(819., 124., 130., 36.);

const SAVE_RECT: Rect = chrome::Tool::Save.rect();
const RESUME_RECT: Rect = chrome::Tool::Resume.rect();
const CHECKPOINT_PANEL: Rect = Rect::new(240., 246., 520., 193.);

/// Capped frames (#577): each screen is centred in the window at its design
/// size and shrinks to fit a small one, with its own pointer mapping.
fn history_frame() -> viewport::ModalFrame {
    viewport::ModalFrame::for_window(HISTORY_PANEL.size(), HISTORY_PANEL.h, HISTORY_PANEL.point())
}

fn checkpoint_frame() -> viewport::ModalFrame {
    viewport::ModalFrame::for_window(
        CHECKPOINT_PANEL.size(),
        CHECKPOINT_PANEL.h,
        CHECKPOINT_PANEL.point(),
    )
}
const CHECKPOINT_CANCEL: Rect = Rect::new(265., 374., 142., 40.);
const CHECKPOINT_CONFIRM: Rect = Rect::new(547., 374., 188., 40.);

fn shortcut_button(rect: Rect, label: &str, size: f32, mouse: Vec2) {
    plate(
        rect,
        3.,
        rgb(if rect.contains(mouse) {
            palette().selected
        } else {
            palette().bar
        }),
    );
    centered(
        label,
        rect.x + rect.w / 2.,
        rect.y + rect.h / 2. + size * 0.28,
        size,
        rgb(palette().accent),
    );
}

fn mode_button() {
    mode_button_with_persistence(true);
}

fn mode_button_with_persistence(supported: bool) {
    use chrome::Tool;
    let mouse = pointer();
    for tool in [
        Tool::Change,
        Tool::Games,
        Tool::History,
        Tool::Help,
        Tool::Look,
        Tool::Save,
        Tool::Resume,
    ] {
        if supported || !matches!(tool, Tool::History | Tool::Save | Tool::Resume) {
            chrome::note_shown(tool);
            chrome::button(tool, None, false, mouse);
        }
    }
}

fn shortcut(pressed: bool, filtered_click: bool, mouse: Vec2, rect: Rect) -> bool {
    pressed || (filtered_click && rect.contains(mouse))
}
fn free_hit(table: &FreeTable, point: Vec2) -> Option<FreeSpot> {
    table
        .layout()
        .hit_pile(&table.game, point)
        .map(|(zone, index)| FreeSpot(zone, index))
}
fn quick_freecell(free: &mut FreeTable, mouse: Vec2, look: Appearance) -> bool {
    free_hit(free, mouse).is_some_and(|spot| {
        free.quick_at(
            spot,
            look.right_foundation.unwrap_or(true),
            look.right_tableau,
        )
    })
}

fn freecell_cell_rank(
    game: &solgame_app::freecell_game::FreecellGame,
    tableau_count: usize,
    cell: usize,
) -> Option<usize> {
    game.cells().get(cell)?.as_ref()?;
    Some(
        tableau_count
            + game.cells()[..cell]
                .iter()
                .filter(|cell| cell.is_some())
                .count(),
    )
}

fn free_victory_rect(layout: solgame_app::board::BoardLayout, card: &victory::FlyingCard) -> Rect {
    let mut origin = layout
        .slot(Zone::Foundation(Suit::ALL[card.foundation]))
        .expect("FreeCell foundation");
    origin.x += card.dx * origin.w;
    origin.y += card.dy * origin.h;
    origin
}

/// The outcome of the last action, then where focus is now.
fn said(message: &str, announcement: String) -> String {
    // "Moved." or "Stock played." add nothing to a sentence that names the move.
    if message.is_empty() || solgame_app::announcer::tells_of_a_move(&announcement) {
        announcement
    } else {
        format!("{message} {announcement}")
    }
}

fn render_free(
    table: &FreeTable,
    keys: bool,
    confirm: Option<Action>,
    switching: bool,
    look: Appearance,
    motion: DealMotion,
    victory: &Victory,
) {
    let _card_art = shared_card_art::for_freecell();
    let title = CatalogVariant::from_freecell(table.game.profile()).title();
    shell(look, title);
    mode_button();
    toolbar(
        table.can_redo(),
        &[
            chrome::Tool::New,
            chrome::Tool::Replay,
            chrome::Tool::Undo,
            chrome::Tool::Redo,
            chrome::Tool::Hint,
            chrome::Tool::Auto,
        ],
        confirm,
        AutoIndicator::new(table.autoplay_enabled(), table.autoplay()),
        false,
        None,
    );
    let layout = table.layout();
    let lens: Vec<usize> = table.game.columns().iter().map(Vec::len).collect();
    let tableau_count: usize = lens.iter().sum();
    let cell_count = table
        .game
        .cells()
        .iter()
        .filter(|cell| cell.is_some())
        .count();
    let total = tableau_count + cell_count;
    let view = viewport::visible();
    let deck = Rect::new(view.x + (view.w - CW) / 2., TOP, CW, CH);
    for (zone, title) in [
        (Zone::Cell(0), "FREE CELLS"),
        (Zone::Foundation(Suit::Clubs), "FOUNDATIONS"),
    ] {
        let rect = layout.slot(zone).expect("FreeCell header zone");
        words(title, rect.x, rect.bottom() + 23., 17., rgb(0xc3d4c2));
    }
    let flight = table.supermove_frame();
    let game = flight
        .as_ref()
        .map_or_else(|| table.game.rules(), |step| step.before);
    let spec = game.spec();
    let board = GenericBoard::new(game, layout);
    let (columns, cells, foundations) = (
        spec.zones_of(ZoneRole::Tableau),
        spec.zones_of(ZoneRole::Cell),
        spec.zones_of(ZoneRole::Foundation),
    );
    let position = |zone: ZoneId, of: &[ZoneId]| of.iter().position(|&z| z == zone);
    let zone_of = |FreeSpot(zone, index): FreeSpot| match zone {
        Zone::Column(c) => Some((*columns.get(c)?, index)),
        Zone::Cell(c) => Some((*cells.get(c)?, 0)),
        Zone::Foundation(suit) => Some((*foundations.get(suit as usize)?, 0)),
        _ => None,
    };
    let king_vacancy = table.game.profile().king_vacancy().then_some("K");
    board_render::draw_cards(
        game,
        &board,
        &board_render::Paint {
            selected_group: &[],
            locate: card_overview::locating(),
            dimmed: &|_, _| false,
            look,
            motion,
            keys,
            focus: if flight.is_none() {
                zone_of(table.focus)
            } else {
                None
            },
            selected: if flight.is_none() {
                table.selected.and_then(zone_of)
            } else {
                None
            },
            deal_from: deck,
            deal_order: &|zone, index| match position(zone, &columns) {
                Some(column) => Some(DealMotion::rank(&lens, column, index)),
                None => freecell_cell_rank(&table.game, tableau_count, position(zone, &cells)?)
                    .filter(|_| index == 0),
            },
            deal_total: total,
            stock_amounts: StockAmounts::default(),
            track: flight.is_none(),
            waste_from_stock: false,
            // The one flying card is drawn once above the stage's other cards.
            shown: &|zone, len| {
                if let Some(step) = &flight {
                    return len.saturating_sub(usize::from(zone == step.from));
                }
                // Dragged cards follow the pointer; won foundations empty one by one.
                if let Some(column) = position(zone, &columns) {
                    (0..len)
                        .find(|&i| held::hides_column(column, i))
                        .unwrap_or(len)
                } else if let Some(cell) = position(zone, &cells) {
                    usize::from(!held::hides(held::Source::Cell(cell))).min(len)
                } else if let Some(suit) = position(zone, &foundations) {
                    let at = Suit::ALL.iter().position(|&s| s as usize == suit);
                    len.saturating_sub(at.map_or(0, |at| victory.departed(at)))
                } else {
                    len
                }
            },
            spread: &|_, _| None,
            empty: &|zone| match spec.zones[zone.index()].role {
                ZoneRole::Tableau => Some(king_vacancy),
                ZoneRole::Cell | ZoneRole::Foundation => Some(None),
                _ => None,
            },
        },
    );
    // An empty foundation shows the suit it takes.
    for (at, &suit) in Suit::ALL.iter().enumerate() {
        if !motion.active() && table.game.foundation(suit).len() <= victory.departed(at) {
            let r = layout
                .slot(Zone::Foundation(suit))
                .expect("FreeCell foundation");
            let colour = if view_options::current().contrast {
                WHITE
            } else {
                rgb(0x6a9080)
            };
            pip(suit, r.x + r.w / 2., r.y + r.h / 2., 15., colour);
        }
    }

    for card in victory.cards() {
        let suit = Suit::ALL[card.foundation];
        let r = free_victory_rect(layout, &card);
        if let Some(&face) = table.game.foundation(suit).get(usize::from(card.rank - 1)) {
            face_themed(r, face, look.face);
        }
    }
    if let Some(step) = &flight {
        if let Some(rect) = free_supermove_rect(step, layout) {
            face_themed(rect, step.card, look.face);
        }
    }
    let spoken = said(table.message, table.announcement());
    chrome::message(if switching {
        "Start a new Spider deal? Press F9 again or Esc to cancel."
    } else if confirm.is_some() {
        "Repeat the command to confirm or Esc to cancel."
    } else if motion.active() {
        "Dealing… Click to skip, or use the keyboard to play."
    } else if victory.active() {
        "You won! Click or press Esc to skip the celebration."
    } else if table.game.is_won() {
        "You won! F5 for statistics, N for a new deal, R to replay or U to undo."
    } else if look.show_stuck && table.game.is_stuck() {
        chrome::STUCK
    } else {
        &spoken
    });
    chrome::status(
        title,
        table.progress(),
        Some((
            "Cards left",
            52 - Suit::ALL
                .iter()
                .map(|&s| table.game.foundation(s).len())
                .sum::<usize>(),
        )),
        look.show_timer,
    );
    let board = pile_help::Board::FreeCell(&table.game);
    if board.supported() {
        chrome::note_shown(chrome::Tool::PileHelp);
        if confirm.is_none()
            && !switching
            && !motion.active()
            && !victory.active()
            && flight.is_none()
        {
            pile_help::show(
                board,
                pile_help::Context {
                    hover: free_hit(table, pointer()).map(|spot| spot.0),
                    keyboard_focus: keys.then_some(table.focus.0),
                },
            );
        }
    }

    if flight.is_none() {
        if look.drop_hints {
            drop_targets::free(table);
        }
        held::draw(look);
    }
}

fn free_supermove_rect(
    step: &solgame_app::freecell_motion::Frame<'_>,
    layout: solgame_app::board::BoardLayout,
) -> Option<Rect> {
    let source = GenericBoard::new(step.before, layout);
    let target = GenericBoard::new(step.after, layout);
    let from = *source.card_rects(step.before, step.from).last()?;
    let to = *target.card_rects(step.after, step.to).last()?;
    let t = step.phase * step.phase * (3. - 2. * step.phase);
    Some(Rect::new(
        from.x + (to.x - from.x) * t,
        from.y + (to.y - from.y) * t,
        from.w + (to.w - from.w) * t,
        from.h + (to.h - from.h) * t,
    ))
}

/// Only New may skip the abandon prompt. Use the engine outcome rather than
/// the advisory stuck banner: a stock recycle can still be legal.
fn replacement_allowed(game: &RuleGame, action: Action, confirm: Option<Action>) -> bool {
    confirm == Some(action)
        || !appearance::confirm_abandon()
        || (action == Action::New
            && matches!(game.outcome(), GenericOutcome::Won | GenericOutcome::Stuck))
}

fn free_command(table: &mut FreeTable, action: Action, confirm: &mut Option<Action>) -> bool {
    if action == Action::Redo && !table.can_redo() {
        return false;
    }
    table.stop_autoplay();
    if action == Action::Redo {
        table.redo();
        *confirm = None;
        return false;
    }
    if action == Action::Undo {
        *confirm = None;
        table.undo();
    } else if matches!(action, Action::New | Action::Restart) {
        if replacement_allowed(table.game.rules(), action, *confirm) {
            let seed = if action == Action::Restart {
                table.game.seed()
            } else {
                table.game.seed().wrapping_add(1)
            };
            table.replace_deal(seed);
            *confirm = None;
            return true;
        } else {
            *confirm = Some(action);
        }
    }
    false
}

fn spider_hit(table: &SpiderTable, point: Vec2) -> Option<SpiderSpot> {
    table
        .layout()
        .hit_pile(&table.game, point)
        .map(|(zone, index)| SpiderSpot(zone, index))
}
fn spider_stock_rect(table: &SpiderTable) -> Rect {
    table.layout().slot(Zone::Stock).expect("Spider stock")
}

fn spider_activate(
    table: &mut SpiderTable,
    spot: SpiderSpot,
    motion: &mut DealMotion,
    reduced_motion: bool,
) {
    let stock_before = table.game.stock_len();
    if table.activate_for_dealing(spot) {
        motion.begin_spider_stock_row(reduced_motion);
    } else if table.game.stock_len() < stock_before {
        // A short row or an immediate collection has no full-row animation.
        // Also discard prior motion if another stock click arrived quickly.
        motion.advance(0., true);
    }
}

fn render_spider(
    table: &SpiderTable,
    keys: bool,
    confirm: Option<Action>,
    switching: bool,
    look: Appearance,
    motion: DealMotion,
) {
    let variant = CatalogVariant::from_spider(table.game.profile());
    shell(
        look,
        if variant == CatalogVariant::Spiderette {
            "Spiderette"
        } else {
            "Spider"
        },
    );
    mode_button_with_persistence(variant.checkpoint_profile().is_some());
    toolbar(
        table.can_redo(),
        &[
            chrome::Tool::New,
            chrome::Tool::Replay,
            chrome::Tool::Undo,
            chrome::Tool::Redo,
            chrome::Tool::Hint,
            chrome::Tool::Auto,
        ],
        confirm,
        AutoIndicator::new(table.autoplay_enabled(), table.autoplay_running()),
        false,
        None,
    );
    let layout = table.layout();
    let deck = spider_stock_rect(table);
    let stock_row = motion.is_spider_stock_row();
    let game = table.game.rules();
    if let Some(amount) = StockAmounts::for_game(game).current {
        if amount.count() > 0 {
            board_render::stock_caption(
                deck,
                &amount.caption(),
                deck.bottom() + 20.,
                17.,
                rgb(0xc3d4c2),
            );
        }
    }
    words(
        &format!(
            "COMPLETED RUNS: {} / {}",
            table.game.completed_runs(),
            table.game.required_runs()
        ),
        spider_table::COMPLETED_LABEL.0,
        spider_table::COMPLETED_LABEL.1,
        24.,
        rgb(0xc3d4c2),
    );
    let tableau = game.spec().zones_of(ZoneRole::Tableau);
    let stock = game.spec().first_of(ZoneRole::Stock);
    let zone_of = |SpiderSpot(zone, index): SpiderSpot| match zone {
        Zone::Column(column) => Some((*tableau.get(column)?, index)),
        Zone::Stock => Some((stock?, 0)),
        _ => None,
    };
    let lens: Vec<usize> = table.game.columns().iter().map(Vec::len).collect();
    board_render::draw_cards(
        game,
        &GenericBoard::new(game, layout),
        &board_render::Paint {
            selected_group: &[],
            locate: card_overview::locating(),
            dimmed: &|_, _| false,
            look,
            motion,
            keys,
            focus: zone_of(table.focus),
            selected: table.selected.and_then(zone_of),
            deal_from: deck,
            // A stock row flies one card per column; the opening deal flies them all.
            deal_order: &|zone, index| {
                let column = tableau.iter().position(|&z| z == zone)?;
                if stock_row {
                    (index + 1 == lens[column]).then_some(column)
                } else {
                    Some(DealMotion::rank(&lens, column, index))
                }
            },
            deal_total: if stock_row {
                lens.len()
            } else {
                lens.iter().sum()
            },
            // Spider deals many decks, and a glide follows a card by its face.
            stock_amounts: StockAmounts::default(),
            track: false,
            waste_from_stock: false,
            shown: &held::zone_shown,
            spread: &|_, _| None,
            empty: &|zone| match game.spec().zones[zone.index()].role {
                ZoneRole::Stock => Some(None),
                ZoneRole::Tableau => Some(None),
                _ => None,
            },
        },
    );

    let spoken = said(table.message, table.announcement());
    chrome::message(if switching {
        "Start a new Klondike deal? Press F9 again or Esc to cancel."
    } else if confirm.is_some() {
        "Repeat the command to confirm or Esc to cancel."
    } else if motion.active() {
        "Dealing… Click to skip, or use the keyboard to play."
    } else if table.game.is_won() {
        "You won! F5 for statistics, N for a new deal, R to replay or U to undo."
    } else if look.show_stuck && table.game.is_stuck() {
        chrome::STUCK
    } else {
        &spoken
    });
    let title = if variant == CatalogVariant::SpiderOneSuit {
        "Spider"
    } else {
        variant.title()
    };
    chrome::status(
        title,
        table.progress(),
        Some((
            "Cards left",
            13 * (table.game.required_runs() - table.game.completed_runs() as usize),
        )),
        look.show_timer,
    );
    if look.drop_hints {
        drop_targets::spider(table);
    }
    chrome::note_shown(chrome::Tool::PileHelp);
    if confirm.is_none() && !switching && !motion.active() {
        let rules = table.game.rules();
        let zone_at = |zone| solgame_app::announcer::at(rules, zone, None).map(|(id, _)| id);
        pile_help::show_generic(
            rules,
            spider_hit(table, pointer()).and_then(|spot| zone_at(spot.0)),
            keys.then(|| zone_at(table.focus.0)).flatten(),
        );
    }
    run_clear::draw(get_time(), look);
    held::draw(look);
}
fn spider_redo(
    table: &mut SpiderTable,
    confirm: &mut Option<Action>,
    motion: &mut DealMotion,
    reduced_motion: bool,
) {
    if table.can_redo() {
        *confirm = None;
        if table.redo() {
            motion.begin_spider_stock_row(reduced_motion);
        }
    }
}
fn spider_command(table: &mut SpiderTable, action: Action, confirm: &mut Option<Action>) -> bool {
    if action == Action::Undo {
        *confirm = None;
        table.undo();
    } else if matches!(action, Action::New | Action::Restart) {
        if replacement_allowed(table.game.rules(), action, *confirm) {
            let seed = if action == Action::Restart {
                table.game.seed()
            } else {
                table.game.seed().wrapping_add(1)
            };
            let choice = table.autoplay_enabled();
            *table = SpiderTable::with_profile(seed, table.game.profile());
            table.inherit_autoplay(choice, true);
            *confirm = None;
            return true;
        } else {
            *confirm = Some(action);
        }
    }
    false
}

fn shell(look: Appearance, _title: &str) {
    clear_background(look.table.margin());
    if view_options::current().contrast {
        clear_background(BLACK);
    } else {
        look.table.draw(viewport::visible());
    }
    chrome::header();
}
fn render(
    table: &Table,
    keys: bool,
    confirm: Option<Action>,
    look: Appearance,
    victory: &Victory,
    motion: DealMotion,
) {
    let title = match table.game.layout() {
        KlondikeLayout::Classic => "Klondike",
        _ => CatalogVariant::from_klondike_game(&table.game).title(),
    };
    shell(look, title);
    mode_button();
    let tools = [
        chrome::Tool::New,
        chrome::Tool::Replay,
        chrome::Tool::Undo,
        chrome::Tool::Redo,
        chrome::Tool::Hint,
        chrome::Tool::Finish,
        chrome::Tool::Auto,
        chrome::Tool::Draw,
    ];
    let count = tools.len() - usize::from(!matches!(table.game.layout(), KlondikeLayout::Classic));
    toolbar(
        table.can_redo(),
        &tools[..count],
        confirm,
        AutoIndicator::new(table.autoplay_enabled(), table.autoplay),
        table.is_finishing(),
        Some(table.game.draw_profile()),
    );
    let game = table.game.rules();
    let amounts = StockAmounts::for_game(game);
    let spec = game.spec();
    let (columns, foundations) = (
        spec.zones_of(ZoneRole::Tableau),
        spec.zones_of(ZoneRole::Foundation),
    );
    let (stock, waste) = (
        spec.first_of(ZoneRole::Stock),
        spec.first_of(ZoneRole::Waste),
    );
    let foundation_of = |zone: ZoneId| {
        Suit::ALL
            .iter()
            .position(|&suit| spec.zones[zone.index()].fixed_suit == Some(suit))
    };
    let zone_of = |spot: Spot| match spot {
        Spot::Stock => Some((stock?, 0)),
        Spot::Waste => Some((waste?, 0)),
        Spot::Base(suit) => foundations
            .iter()
            .find(|&&z| spec.zones[z.index()].fixed_suit == Some(suit))
            .map(|&z| (z, 0)),
        Spot::Column(c, i) => Some((*columns.get(c)?, i)),
    };
    let column_of = |zone: ZoneId| columns.iter().position(|&z| z == zone);
    let lens: Vec<usize> = (0..7).map(|c| table.game.column(c).len()).collect();
    let whitehead = table.game.is_whitehead();
    let rules_board = GenericBoard::new(game, LAYOUT);
    board_render::draw_cards(
        game,
        &rules_board,
        &board_render::Paint {
            selected_group: &[],
            locate: card_overview::locating(),
            dimmed: &|_, _| false,
            look,
            motion,
            keys,
            focus: zone_of(table.focus),
            selected: table.selected.and_then(zone_of),
            deal_from: slot(Spot::Stock),
            deal_order: &|zone, index| {
                column_of(zone).map(|column| DealMotion::rank(&lens, column, index))
            },
            deal_total: lens.iter().sum(),
            stock_amounts: StockAmounts {
                current: None,
                ..amounts
            },
            track: true,
            // A card bared by dragging the waste top was not just drawn.
            waste_from_stock: !held::hides(held::Source::Waste),
            // Dragged cards follow the pointer; won foundations empty one by one.
            shown: &|zone, len| {
                if let Some(column) = column_of(zone) {
                    (0..len)
                        .find(|&i| held::hides_column(column, i))
                        .unwrap_or(len)
                } else if Some(zone) == waste {
                    len - usize::from(len > 0 && held::hides(held::Source::Waste))
                } else if let Some(at) = foundation_of(zone) {
                    len.saturating_sub(victory.departed(at))
                } else {
                    len
                }
            },
            // Draw three fans the last three waste cards downwards.
            spread: &|zone, index| {
                let len = table.game.waste().len();
                let count = waste_count(&table.game);
                (Some(zone) == waste && index + count >= len && index < len)
                    .then(|| waste_rect(&table.game, index + count - len))
            },
            empty: &|zone| match spec.zones[zone.index()].role {
                ZoneRole::Tableau => Some((!whitehead).then_some("K")),
                ZoneRole::Stock | ZoneRole::Waste | ZoneRole::Foundation => Some(None),
                _ => None,
            },
        },
    );
    let supply = board_render::stock_count(game, &rules_board, amounts);
    let stock_slot = slot(Spot::Stock);
    if table.game.has_stock() && amounts.current.is_none() {
        centered(
            &format!("STOCK  {}", table.game.stock_len()),
            stock_slot.x + CW / 2.,
            stock_slot.y + CH + 21.,
            17.,
            rgb(0xc3d4c2),
        );
    }
    let waste_slot = waste_top(&table.game);
    if table.game.has_waste() {
        centered(
            "WASTE",
            waste_slot.x + CW / 2.,
            (waste_slot.y + CH + 21.).min(294.),
            15.,
            rgb(0xc3d4c2),
        );
    }
    // An empty foundation shows the suit it takes.
    for (at, &suit) in Suit::ALL.iter().enumerate() {
        if !motion.active() && table.game.foundation(suit).len() <= victory.departed(at) {
            let r = slot(Spot::Base(suit));
            let colour = if view_options::current().contrast {
                WHITE
            } else {
                rgb(0x6a9080)
            };
            pip(suit, r.x + CW / 2., r.y + CH / 2., 15., colour);
        }
    }
    words(
        "FOUNDATIONS",
        slot(Spot::Base(Suit::ALL[0])).x,
        TOP + CH + 21.,
        17.,
        rgb(0xc3d4c2),
    );
    for card in victory.cards() {
        let suit = Suit::ALL[card.foundation];
        let mut r = slot(Spot::Base(suit));
        r.x += card.dx * CW;
        r.y += card.dy * CH;
        if let Some(&c) = table.game.foundation(suit).get(usize::from(card.rank - 1)) {
            face_themed(r, c, look.face);
        }
    }
    let progress;
    let spoken = said(table.message, table.announcement());
    let msg = if confirm == Some(Action::Rules) {
        match table.game.draw_profile() {
            DrawProfile::One => "Start a new Draw 3 deal? Press F6 again or Esc to cancel.",
            DrawProfile::Three => "Start a new Draw 1 deal? Press F6 again or Esc to cancel.",
        }
    } else if confirm.is_some() {
        "Press the same command again to replace this deal, or Esc to keep playing."
    } else if motion.active() {
        "Dealing… Click to skip, or use the keyboard to play."
    } else if victory.active() {
        "You won! Press Esc to skip the celebration."
    } else if table.game.is_won() {
        "You won! F5 for statistics, N for a new deal, R to replay or U to undo."
    } else if table.is_finishing() {
        progress = format!(
            "Finishing: {} left. Esc or click to stop.",
            table.finish_remaining()
        );
        &progress
    } else if look.show_stuck && table.game.is_stuck() {
        chrome::STUCK
    } else {
        &spoken
    };
    chrome::message_with_supply(msg, supply.as_deref());
    chrome::status(
        title,
        table.progress(),
        Some((
            "Cards left",
            52 - Suit::ALL
                .iter()
                .map(|&s| table.game.foundation(s).len())
                .sum::<usize>(),
        )),
        look.show_timer,
    );
    let board = pile_help::Board::Klondike(&table.game);
    if board.supported() {
        chrome::note_shown(chrome::Tool::PileHelp);
        if confirm.is_none() && !motion.active() && !victory.active() {
            let zone = |spot| match spot {
                Spot::Stock => Zone::Stock,
                Spot::Waste => Zone::Waste,
                Spot::Base(suit) => Zone::Foundation(suit),
                Spot::Column(column, _) => Zone::Column(column),
            };
            pile_help::show(
                board,
                pile_help::Context {
                    hover: hit(table, pointer()).map(zone),
                    keyboard_focus: keys.then(|| zone(table.focus)),
                },
            );
        }
    }

    if look.drop_hints {
        drop_targets::klondike(table);
    }
    held::draw(look);
}
fn native_redeal<T>(
    active: &mut T,
    action: Action,
    replay: fn(&mut T),
    new_deal: fn(&mut T),
    motion: &mut DealMotion,
    reduced_motion: bool,
) {
    match action {
        Action::Restart => replay(active),
        Action::New => new_deal(active),
        _ => return,
    }
    card_flight::with(|f| f.reset());
    motion.begin(reduced_motion);
}

fn generic_layout(active: &GenericTable) -> solgame_app::board::BoardLayout {
    GenericBoard::layout_for_game(&active.game)
}

#[derive(Default)]
struct Hints {
    position: Option<RuleGame>,
    actions: Vec<EngineAction>,
    index: usize,
}
impl Hints {
    fn clear(&mut self) {
        *self = Self::default();
    }
    fn update(&mut self, request: bool, game: &RuleGame) {
        if self.position.as_ref().is_some_and(|p| p != game) {
            self.clear();
        }
        if request {
            if self.position.is_none() {
                self.position = Some(game.clone());
                self.actions = solgame_core::engine::assist::hints(game);
            } else if !self.actions.is_empty() {
                self.index = (self.index + 1) % self.actions.len();
            }
        }
    }
    fn render(
        &mut self,
        request: bool,
        game: &RuleGame,
        layout: Option<solgame_app::board::BoardLayout>,
        waste: Option<Rect>,
    ) {
        self.update(request, game);
        if self.position.is_none() {
            return;
        }
        if let Some(&hint) = self.actions.get(self.index) {
            draw_hint(game, layout, waste, hint);
            chrome::message(if hint == EngineAction::Fill {
                "Hint: Fill the grid (D)."
            } else if matches!(hint, EngineAction::RemoveGroup(_)) {
                "Hint: select the marked cards, then click Discard or press Enter."
            } else if matches!(hint, EngineAction::TurnLastReserve(_)) {
                "Hint: turn the last reserve card."
            } else if hint == EngineAction::Redeal {
                "Hint: Redeal the loose cards (D)."
            } else if matches!(hint, EngineAction::ExtractBuried { .. }) {
                "Hint: select the buried card, then its destination to use your draw."
            } else if matches!(hint, EngineAction::Draw | EngineAction::DealRow) {
                "Hint: use the stock."
            } else {
                "Hint: press H again for another move."
            });
        } else {
            chrome::message("No legal moves left.");
        }
    }
}

fn draw_hint(
    game: &RuleGame,
    layout: Option<solgame_app::board::BoardLayout>,
    waste: Option<Rect>,
    hint: EngineAction,
) {
    let rects = hint_rects(game, layout, waste, hint);
    for &rect in &rects {
        drop_targets::mark(rect);
    }
    let indices = match (hint, layout) {
        (EngineAction::Move { .. }, Some(layout)) => hint_cue::visible_indices(game, layout, waste),
        _ => Vec::new(),
    };
    hint_cue::draw(
        matches!(
            hint,
            EngineAction::Move { .. } | EngineAction::ExtractBuried { .. }
        ),
        matches!(hint, EngineAction::Pair(..)),
        &rects,
        &indices,
    );
}

/// Rectangles that show a hint: the cards to move and the pile they go to.
fn hint_rects(
    game: &RuleGame,
    layout: Option<solgame_app::board::BoardLayout>,
    waste: Option<Rect>,
    hint: EngineAction,
) -> Vec<Rect> {
    let board = layout.map(|l| GenericBoard::new(game, l));
    let top = |zone: ZoneId| {
        if let Some(board) = &board {
            if Some(zone) == game.spec().first_of(ZoneRole::Waste) && waste.is_some() {
                return waste;
            }
            return board
                .card_rects(game, zone)
                .last()
                .copied()
                .or_else(|| board.slot(zone));
        }
        match game.spec().zones[zone.index()].role {
            ZoneRole::Stock => Some(pyramid_board::stock_rect()),
            ZoneRole::Waste => Some(pyramid_board::waste_rect()),
            _ => game
                .spec()
                .zones_of(ZoneRole::Pyramid)
                .iter()
                .position(|z| *z == zone)
                .and_then(|i| pyramid_board::pyramid_rects().nth(i).map(|(_, r)| r)),
        }
    };
    let stock = || game.spec().first_of(ZoneRole::Stock).and_then(top);
    match hint {
        EngineAction::Move { from, count, to } | EngineAction::CompoundMove { from, count, to } => {
            if count == 1 {
                return top(from).into_iter().chain(top(to)).collect();
            }
            let Some(board) = board.as_ref() else {
                return top(from).into_iter().chain(top(to)).collect();
            };
            let spots = board.card_rects(game, from);
            let at = spots.len().saturating_sub(usize::from(count));
            let source = if spots.is_empty() {
                board.slot(from).into_iter().collect()
            } else {
                spots[at..].to_vec()
            };
            source.into_iter().chain(top(to)).collect()
        }
        EngineAction::ExtractBuried { from, index, to } => {
            let source = board
                .as_ref()
                .and_then(|b| b.card_rects(game, from).get(usize::from(index)).copied());
            source.into_iter().chain(top(to)).collect()
        }
        EngineAction::Draw | EngineAction::DealRow | EngineAction::Fill | EngineAction::Redeal => {
            stock().into_iter().collect()
        }
        EngineAction::Remove(z) | EngineAction::TurnLastReserve(z) => top(z).into_iter().collect(),
        EngineAction::Pair(a, b) => top(a).into_iter().chain(top(b)).collect(),
        EngineAction::RemoveGroup(group) => group
            .as_slice()
            .iter()
            .filter_map(|&zone| top(zone))
            .collect(),
    }
}

fn descending_fixed_home_label(game: &RuleGame, zone: ZoneId) -> Option<&'static str> {
    use solgame_core::{
        Rank, Suit,
        engine::{EmptyAccepts, RankStep, SuitRule},
    };
    let home = &game.spec().zones[zone.index()];
    if home.role != ZoneRole::Foundation
        || home.foundation_indicator.is_some()
        || home.empty_override != Some(EmptyAccepts::Rank(Rank::King))
        || !home
            .onto_override
            .is_some_and(|link| link.rank == RankStep::Descending && link.suit == SuitRule::Same)
    {
        return None;
    }
    home.fixed_suit.map(|suit| match suit {
        Suit::Clubs => "K clubs",
        Suit::Diamonds => "K diamonds",
        Suit::Hearts => "K hearts",
        Suit::Spades => "K spades",
    })
}

#[test]
fn shared_labels_name_the_suit_of_fixed_king_down_homes() {
    let table = GenericTable::new("realm", 0).unwrap();
    let homes = table.game.spec().zones_of(ZoneRole::Foundation);
    for (i, suit) in solgame_core::Suit::ALL.into_iter().enumerate() {
        let lower = solgame_app::announcer::suit_name(suit);
        assert_eq!(fixed_foundation_label(&table.game, homes[i]), Some(lower));
        assert_eq!(descending_fixed_home_label(&table.game, homes[i]), None);
        assert_eq!(
            descending_fixed_home_label(&table.game, homes[i + 4]).unwrap(),
            format!("K {lower}")
        );
    }
    let table = GenericTable::new("floradora", 0).unwrap();
    let homes = table.game.spec().zones_of(ZoneRole::Foundation);
    assert_eq!(descending_fixed_home_label(&table.game, homes[8]), None);
    assert_eq!(stock_lattice_home_label(&table.game, homes[8]), "K");
}

fn fixed_foundation_label(game: &RuleGame, zone: ZoneId) -> Option<&'static str> {
    use solgame_core::{Rank, engine::EmptyAccepts};
    let spec = game.spec();
    let home = &spec.zones[zone.index()];
    let suit = home.fixed_suit?;
    if home.role != ZoneRole::Foundation
        || home.foundation_indicator.is_some()
        || home.empty_override.is_some()
        || home.onto_override.is_some()
        || !spec.zones.iter().enumerate().any(|(index, other)| {
            index != zone.index()
                && other.role == ZoneRole::Foundation
                && other.fixed_suit == Some(suit)
        })
    {
        return None;
    }
    let mut rules = spec
        .rules
        .iter()
        .filter(|rule| rule.to == ZoneRole::Foundation);
    let accepts_ace =
        |rule: &solgame_core::engine::MoveRule| rule.empty == EmptyAccepts::Rank(Rank::Ace);
    (rules.next().is_some_and(accepts_ace) && rules.all(accepts_ace))
        .then(|| solgame_app::announcer::suit_name(suit))
}

#[test]
fn shared_foundation_labels_distinguish_fixed_suits_and_unsuited_kings() {
    for id in ["floradora", "napoleons-square"] {
        let table = GenericTable::new(id, 0).unwrap();
        let homes = table.game.spec().zones_of(ZoneRole::Foundation);
        for suit in solgame_core::Suit::ALL {
            assert_eq!(
                homes
                    .iter()
                    .filter(|&&zone| {
                        fixed_foundation_label(&table.game, zone)
                            == Some(solgame_app::announcer::suit_name(suit))
                    })
                    .count(),
                2
            );
        }
        if homes.len() == 9 {
            assert_eq!(fixed_foundation_label(&table.game, homes[8]), None);
            assert_eq!(stock_lattice_home_label(&table.game, homes[8]), "K");
        }
    }
}

#[test]
fn shared_foundation_labels_leave_non_ace_and_unassigned_homes_alone() {
    for id in ["deuces", "forty-thieves", "bakers-dozen"] {
        let table = GenericTable::new(id, 0).unwrap();
        for zone in table.game.spec().zones_of(ZoneRole::Foundation) {
            assert_eq!(fixed_foundation_label(&table.game, zone), None, "{id}");
        }
    }
}

#[test]
fn shared_stock_lattice_keeps_the_initial_home_label_when_all_homes_empty() {
    use solgame_core::engine::Action;
    let mut table = GenericTable::new("board-patience", 16).unwrap();
    let homes = table.game.spec().zones_of(ZoneRole::Foundation);
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    for &zone in &homes {
        assert_eq!(stock_lattice_home_label(&table.game, zone), "5");
    }
    table
        .game
        .apply(Action::Move {
            from: homes[3],
            to: columns[5],
            count: 1,
        })
        .unwrap();
    assert!(homes.iter().all(|&zone| table.game.zone(zone).is_empty()));
    for zone in homes {
        assert_eq!(stock_lattice_home_label(&table.game, zone), "5");
    }
}

fn stock_lattice_home_label(game: &RuleGame, zone: ZoneId) -> &'static str {
    use solgame_core::engine::EmptyAccepts;
    const LABELS: [&str; 13] = [
        "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
    ];
    if let Some(rank) = game.indicator_start_rank(zone) {
        return LABELS[usize::from(rank.value() - 1)];
    }
    if let Some(label) = descending_fixed_home_label(game, zone) {
        return label;
    }
    if let Some(EmptyAccepts::Rank(rank)) = game.spec().zones[zone.index()].empty_override {
        return LABELS[usize::from(rank.value() - 1)];
    }
    if let Some(rank) = game.initial_foundation_base() {
        let home = &game.spec().zones[zone.index()];
        let uses_initial = home.empty_override.map_or_else(
            || {
                game.spec().rules.iter().any(|rule| {
                    rule.to == ZoneRole::Foundation
                        && rule.empty == EmptyAccepts::InitialFoundationBase
                })
            },
            |policy| policy == EmptyAccepts::InitialFoundationBase,
        );
        if uses_initial {
            return LABELS[usize::from(rank.value() - 1)];
        }
    }
    if game.spec().rules.iter().any(|rule| {
        rule.to == ZoneRole::Foundation && rule.empty == EmptyAccepts::SharedFoundationBase
    }) {
        game.spec()
            .zones_of(ZoneRole::Foundation)
            .into_iter()
            .find_map(|zone| game.zone(zone).first())
            .map_or("", |card| LABELS[usize::from(card.card.rank.value() - 1)])
    } else {
        "A"
    }
}

fn foundation_label(active: &GenericTable) -> &'static str {
    use solgame_core::{Rank, engine::EmptyAccepts};
    if active
        .game
        .spec()
        .rules
        .iter()
        .any(|rule| rule.to == ZoneRole::Foundation && rule.empty == EmptyAccepts::Rank(Rank::King))
    {
        "K"
    } else {
        "A"
    }
}

#[test]
fn empty_foundations_show_the_required_base() {
    for (id, label) in [("moon-ladder", "K"), ("forty-thieves", "A")] {
        assert_eq!(foundation_label(&GenericTable::new(id, 33).unwrap()), label);
    }
}

/// Opening order follows visible destinations row-by-row. Slots are used
/// rather than card identity, so multiple copies never alias one another.
fn generic_deal_piles(game: &RuleGame, board: &GenericBoard) -> (Vec<ZoneId>, Vec<usize>) {
    (host::BoardView { game, board })
        .piles()
        .filter(|pile| {
            !pile.rects.is_empty() && game.spec().zones[pile.zone.index()].role != ZoneRole::Stock
        })
        .map(|pile| (pile.zone, pile.rects.len()))
        .unzip()
}

#[test]
fn shared_two_deck_deal_orders_every_tableau_slot_without_dealing_the_stock() {
    let active = GenericTable::new("forty-thieves", 33).unwrap();
    let game = &active.game;
    let board = GenericBoard::new(game, generic_layout(&active));
    let (zones, lens) = generic_deal_piles(game, &board);
    let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
    assert!(!zones.contains(&stock));
    assert_eq!(game.zone(stock).len(), 64);
    let mut ordinals = Vec::new();
    for (column, &len) in lens.iter().enumerate() {
        for index in 0..len {
            ordinals.push(DealMotion::rank(&lens, column, index));
        }
    }
    ordinals.sort_unstable();
    assert_eq!(ordinals, (0..40).collect::<Vec<_>>());
}

#[test]
fn even_a_face_up_destination_keeps_its_face_out_of_the_opening_overlay() {
    let mut motion = DealMotion::default();
    motion.begin(false);
    motion.advance(0.005, false);
    let origin = Rect::new(0., 0., 30., 40.);
    let target = Rect::new(100., 100., 30., 40.);
    let face = solgame_core::Card {
        suit: Suit::Clubs,
        rank: solgame_core::Rank::Ace,
    };
    assert!(!paint_dealt(motion, origin, (0, 1), target, face, true));
    let flights = DEALING.with(|d| std::mem::take(&mut *d.borrow_mut()));
    assert_eq!(flights.len(), 1);
    assert_eq!(flights[0].1, None);
    motion.advance(0.0, true);
    assert!(paint_dealt(motion, origin, (0, 1), target, face, true));
}

fn render_generic(
    active: &GenericTable,
    keys: bool,
    confirm: Option<Action>,
    look: Appearance,
    motion: DealMotion,
) {
    shell(look, active.variant().title());
    toolbar(
        active.can_redo(),
        &[
            chrome::Tool::Games,
            chrome::Tool::History,
            chrome::Tool::Save,
            chrome::Tool::Resume,
            chrome::Tool::Help,
            chrome::Tool::Look,
            chrome::Tool::New,
            chrome::Tool::Replay,
            chrome::Tool::Undo,
            chrome::Tool::Redo,
            chrome::Tool::Hint,
            chrome::Tool::Auto,
        ],
        confirm,
        AutoIndicator::new(active.autoplay_enabled(), active.autoplay),
        false,
        None,
    );
    let b = GenericBoard::new(&active.game, generic_layout(active));
    let game = &active.game;
    let amounts = StockAmounts::for_game(game);
    let (deal_zones, deal_lens) = if motion.active() {
        generic_deal_piles(game, &b)
    } else {
        (Vec::new(), Vec::new())
    };
    let view = viewport::visible();
    let deck = game
        .spec()
        .first_of(ZoneRole::Stock)
        .and_then(|zone| b.slot(zone))
        .unwrap_or_else(|| Rect::new(view.x + (view.w - CW) / 2., TOP, CW, CH));
    let feed = game
        .spec()
        .refill
        .filter(|rule| rule.from == ZoneRole::Stock && rule.to == ZoneRole::Reserve);
    board_render::draw_cards(
        game,
        &b,
        &board_render::Paint {
            selected_group: active.group_selection(),
            locate: card_overview::locating(),
            dimmed: &|_, _| false,
            look,
            motion,
            keys,
            focus: Some((active.focus.zone, active.focus.index)),
            selected: active.selected.map(|s| (s.zone, s.index)),
            deal_from: deck,
            deal_order: &|zone, index| {
                let col = deal_zones.iter().position(|&id| id == zone)?;
                (index < deal_lens[col]).then(|| DealMotion::rank(&deal_lens, col, index))
            },
            deal_total: deal_lens.iter().sum(),
            // Glides follow a card by its face, so two-deck games cannot use them yet.
            stock_amounts: amounts,
            track: game.spec().decks == 1,
            waste_from_stock: false,
            shown: &held::zone_shown,
            spread: &|_, _| None,
            empty: &|zone| {
                b.shows_empty(game, zone).then(|| {
                    if let Some(label) = fixed_foundation_label(game, zone) {
                        return Some(label);
                    }
                    Some(match game.spec().zones[zone.index()].role {
                        ZoneRole::Foundation
                            if matches!(
                                solgame_core::engine::registry::lookup(&game.spec().id)
                                    .map(|entry| entry.metadata().desktop.board),
                                Some(solgame_core::engine::registry::BoardProfile::Grid(
                                    solgame_core::engine::registry::Grid::StockLattice { .. }
                                ))
                            ) =>
                        {
                            stock_lattice_home_label(game, zone)
                        }
                        ZoneRole::Foundation if b.places_own_zones() && feed.is_none() => "",
                        ZoneRole::Foundation => foundation_label(active),
                        ZoneRole::Cell => match game.spec().zones[zone.index()].fixed_suit {
                            Some(solgame_core::Suit::Clubs) => "Clubs",
                            Some(solgame_core::Suit::Diamonds) => "Diamonds",
                            Some(solgame_core::Suit::Hearts) => "Hearts",
                            Some(solgame_core::Suit::Spades) => "Spades",
                            None => "Cell",
                        },
                        // Board paint supplies the same stock status as native games.
                        ZoneRole::Stock => "",
                        ZoneRole::Waste => "Waste",
                        ZoneRole::Discard if active.uses_group_selection() => "Confirm group",
                        ZoneRole::Discard => "Discard",
                        ZoneRole::Reserve
                            if game.spec().deal_row.is_some_and(|row| {
                                matches!(
                                    row.width,
                                    solgame_core::engine::DealRowWidth::DivertFinalPartial {
                                        to: ZoneRole::Reserve
                                    }
                                )
                            }) =>
                        {
                            "Grace"
                        }
                        ZoneRole::Reserve if feed.is_some() => "Empty",
                        ZoneRole::Reserve => "Reserve",
                        ZoneRole::Tableau if feed.is_some() => "Park",
                        _ => "",
                    })
                })
            },
        },
    );
    let supply = board_render::stock_count(game, &b, amounts);
    if let Some(feed) = feed {
        for (role, label) in [(feed.from, "Stock"), (feed.to, "Next card")] {
            if let Some(area) = game.spec().first_of(role).and_then(|zone| b.slot(zone)) {
                centered(label, area.center().x, area.y - 10., 17., rgb(0xc3d4c2));
            }
        }
    }
    held::draw(look);
    if active.uses_group_selection() {
        if let Some(slot) = game
            .spec()
            .first_of(ZoneRole::Discard)
            .and_then(|zone| b.slot(zone))
        {
            let label = if active.group_ready() {
                "Remove group"
            } else {
                "Discard"
            };
            centered(
                label,
                slot.center().x,
                slot.bottom() + 20.,
                15.,
                rgb(0xc3d4c2),
            );
        }
    }
    let stock = game
        .spec()
        .first_of(ZoneRole::Stock)
        .map_or(0, |zone| game.zone(zone).len());
    let said: String = if confirm.is_some() {
        "Repeat the command to confirm or Esc to cancel.".into()
    } else if motion.active() {
        "Dealing… Click to skip, or use the keyboard to play.".into()
    } else if active.game.outcome() == GenericOutcome::Won {
        format!("You won! {}", active.announcement())
    } else if active.game.outcome() == GenericOutcome::Stuck {
        if look.show_stuck {
            chrome::STUCK.into()
        } else {
            String::new()
        }
    } else {
        // The outcome of the last action, then where focus is now.
        said(active.message, active.announcement())
    };
    chrome::message_with_supply(&said, supply.as_deref());
    chrome::status(
        active.variant().title(),
        active.progress(),
        if amounts.current.is_some() {
            None // The same finite amount is already shown at the control.
        } else if game.spec().has_unlimited_redeal() {
            Some((
                "In fans",
                game.spec()
                    .zones_of(ZoneRole::Tableau)
                    .into_iter()
                    .map(|zone| game.zone(zone).len())
                    .sum(),
            ))
        } else {
            Some((
                if StockDisplay::shows_fill_shortcut(game) {
                    "Fill (D)"
                } else {
                    "Stock"
                },
                stock,
            ))
        },
        look.show_timer,
    );
    chrome::note_shown(chrome::Tool::PileHelp);
    if confirm.is_none() && !motion.active() && active.game.outcome() != GenericOutcome::Won {
        pile_help::show_generic(
            game,
            generic_hit(active, pointer()).map(|spot| spot.zone),
            keys.then_some(active.focus.zone),
        );
    }
}

const PYRAMID_PILE_NAME_SIZE: f32 = 15.;
const PYRAMID_PILE_COUNT_SIZE: f32 = 17.;

fn pyramid_pile_label_baselines(slot: Rect) -> (f32, f32) {
    (slot.bottom() + 21., slot.bottom() + 41.)
}

fn render_pyramid_pile_label(slot: Rect, name: &str, count: usize) {
    let (name_y, count_y) = pyramid_pile_label_baselines(slot);
    let center = slot.center().x;
    let ink = rgb(0xf0f6ee);
    centered(name, center, name_y, PYRAMID_PILE_NAME_SIZE, ink);
    centered(
        &count.to_string(),
        center,
        count_y,
        PYRAMID_PILE_COUNT_SIZE,
        ink,
    );
}

fn render_pyramid(
    active: &PyramidTable,
    keys: bool,
    confirm: Option<Action>,
    look: Appearance,
    motion: DealMotion,
) {
    shell(look, "Pyramid");
    toolbar(
        active.can_redo(),
        &[
            chrome::Tool::Games,
            chrome::Tool::History,
            chrome::Tool::Help,
            chrome::Tool::Look,
            chrome::Tool::Save,
            chrome::Tool::Resume,
            chrome::Tool::New,
            chrome::Tool::Replay,
            chrome::Tool::Undo,
            chrome::Tool::Redo,
            chrome::Tool::Hint,
            chrome::Tool::Auto,
        ],
        confirm,
        AutoIndicator::new(active.autoplay_enabled(), active.autoplay_running()),
        false,
        None,
    );
    let view = active.game().view();
    let amounts = StockAmounts::for_game(active.rules());
    let rules = active.rules();
    let game = active.game();
    let board = pyramid_board::board(game);
    let spec = rules.spec();
    let stock_zone = spec.first_of(ZoneRole::Stock);
    let waste_zone = spec.first_of(ZoneRole::Waste);
    let removed_zone = spec.first_of(ZoneRole::Discard);
    let frame = |source: Option<solgame_core::pyramid::Source>| {
        let zone = game.zone_of(source?)?;
        // A pyramid card is its own pile; the waste frames its top card.
        Some((zone, rules.zone(zone).len().saturating_sub(1)))
    };
    // Only a pile that holds cards takes a frame; empty slots are not targets.
    let focus = active
        .focus()
        .and_then(|spot| match spot {
            PyramidSpot::Stock => stock_zone.map(|zone| (zone, 0)),
            PyramidSpot::Card(source) => frame(Some(source)),
        })
        .filter(|&(zone, _)| !rules.zone(zone).is_empty());
    board_render::draw_cards(
        rules,
        &board,
        &board_render::Paint {
            selected_group: &[],
            locate: card_overview::locating(),
            dimmed: &|zone, _| {
                matches!(
                    game.source(zone),
                    Some(solgame_core::pyramid::Source::Pyramid(position))
                        if !view.is_exposed(position)
                )
            },
            look,
            motion,
            keys,
            focus,
            selected: frame(active.selection()),
            deal_from: pyramid_board::stock_rect(),
            deal_order: &|zone, index| match game.source(zone) {
                Some(solgame_core::pyramid::Source::Pyramid(position)) if index == 0 => {
                    Some(position.index())
                }
                _ => None,
            },
            deal_total: solgame_core::pyramid::CELLS,
            stock_amounts: StockAmounts::default(),
            track: false,
            waste_from_stock: false,
            // The removed pile shows as one counted card back, below.
            shown: &|zone, len| {
                if Some(zone) == removed_zone {
                    0
                } else {
                    held::zone_shown(zone, len)
                }
            },
            spread: &|_, _| None,
            empty: &|zone| (Some(zone) == stock_zone || Some(zone) == waste_zone).then_some(None),
        },
    );
    if let Some(amount) = amounts.current {
        if amount.count() > 0 {
            render_pyramid_pile_label(pyramid_board::stock_rect(), "Cards left", amount.count());
        }
    }
    render_pyramid_pile_label(pyramid_board::waste_rect(), "Waste", view.waste_count);
    if view.removed_count > 0 {
        let rect = pyramid_board::removed_rect();
        card_back_themed(rect, look.back);
        render_pyramid_pile_label(rect, "Removed", view.removed_count);
    }
    let spoken = said(active.status(), active.announcement());
    chrome::message(if confirm.is_some() {
        "Repeat the command to confirm or Esc to cancel."
    } else if active.is_stuck() {
        if look.show_stuck { chrome::STUCK } else { "" }
    } else {
        &spoken
    });

    chrome::status(
        "Pyramid",
        active.progress(),
        None, // The draw count is already shown at the stock.
        look.show_timer,
    );
    chrome::note_shown(chrome::Tool::PileHelp);
    if confirm.is_none() && !motion.active() {
        let rules = active.rules();
        let zone_of = |spot: PyramidSpot| match spot {
            PyramidSpot::Stock => {
                solgame_app::announcer::at(rules, Zone::Stock, None).map(|(id, _)| id)
            }
            PyramidSpot::Card(source) => active.game().zone_of(source),
        };
        pile_help::show_generic(
            rules,
            pyramid_board::hit(&view, pointer()).and_then(zone_of),
            keys.then(|| active.focus().and_then(zone_of)).flatten(),
        );
    }
}

// Miniquad reports X11 FocusOut/FocusIn as minimized/restored.
struct WindowInput {
    focused: bool,
    question: bool,
}

impl macroquad::miniquad::EventHandler for WindowInput {
    fn update(&mut self) {}
    fn draw(&mut self) {}

    fn char_event(&mut self, character: char, _: macroquad::miniquad::KeyMods, repeat: bool) {
        // This is a copy of the layout-translated event. The text-input queue
        // belongs to the field that has focus, never to the global shortcut.
        self.question |= self.focused && character == '?' && !repeat;
    }

    fn window_minimized_event(&mut self) {
        self.focused = false;
        self.question = false;
    }

    fn window_restored_event(&mut self) {
        self.focused = true;
    }
}

fn help_panel_route(
    panel: Option<Panel>,
    help: bool,
    appearance: bool,
    escape: bool,
    eligible: bool,
    question: bool,
) -> (Option<Panel>, Option<rules_help::Tab>) {
    let shortcuts = question && eligible && !escape && !help && panel != Some(Panel::Appearance);
    let next = appearance_panel::route(
        panel,
        help || (shortcuts && panel.is_none()),
        appearance,
        escape,
        eligible,
    );
    (next, shortcuts.then_some(rules_help::Tab::Shortcuts))
}

fn help_clock_transition(current: Option<Panel>, next: Option<Panel>) -> Option<bool> {
    let was_help = current == Some(Panel::Help);
    let show_help = next == Some(Panel::Help);
    (was_help != show_help).then_some(show_help)
}

fn active_rules(
    variant: CatalogVariant,
    mode: ScoringMode,
) -> solgame_core::engine::registry::RuleText {
    let mut rules = variant.metadata().rules;
    if mode == ScoringMode::Vegas {
        let stock = match variant {
            CatalogVariant::DrawOne => Some(
                "Turn one card at a time. Vegas allows one pass through the stock, with no recycling.",
            ),
            CatalogVariant::DrawThree => Some(
                "Turn up to three cards at a time. Vegas allows three passes through the stock, including the first pass.",
            ),
            _ => None,
        };
        if let Some(stock) = stock {
            rules.stock = stock;
            rules.tip = "Vegas uses simulated points. Each deal starts at −52; each card in a foundation earns 5 points.";
        }
    }
    rules
}

/// Keep the board-only hidden-header mask out of the independently projected library.
fn routed_left_presses(
    press: bool,
    menu_consumed: bool,
    toolbar: bool,
    board_y: f32,
) -> (bool, bool) {
    let modal_press = press && !menu_consumed;
    (
        modal_press && (toolbar || board_y >= chrome::HEADER),
        modal_press,
    )
}

#[derive(Clone, Copy)]
struct HelpFrame(viewport::ModalFrame);

impl HelpFrame {
    fn new(client: Vec2) -> Self {
        Self(viewport::ModalFrame::new(client, vec2(860., 613.), 440.))
    }

    // Keep the existing logical content origin; hand input and painting the
    // exact same positions, independent of the board and library cameras.
    fn pointer(self, cursor: Vec2) -> Vec2 {
        self.0.pointer(cursor) + vec2(70., 36.)
    }

    fn body(self) -> Rect {
        Rect {
            h: HELP_BODY.h + self.height_delta(),
            ..HELP_BODY
        }
    }

    fn close(self, picker: bool) -> Rect {
        let button = if picker {
            PICKER_RULES_CLOSE
        } else {
            HELP_CLOSE
        };
        Rect {
            y: button.y + self.height_delta(),
            ..button
        }
    }

    fn height_delta(self) -> f32 {
        self.0.size.y - 613.
    }

    fn clicked_close(self, cursor: Vec2, pressed: bool, picker: bool) -> bool {
        pressed && self.close(picker).contains(self.pointer(cursor))
    }
}

fn render_rules_dialog(
    variant: CatalogVariant,
    mode: ScoringMode,
    help_tab: Option<rules_help::Tab>,
    scroll: &rules_help::RulesScroll,
    shortcuts: &rules_help::RulesScroll,
    cursor: Vec2,
    projection: HelpFrame,
) {
    use rules_help::Tab;
    let mouse = projection.pointer(cursor);
    let body = projection.body();
    let origin = vec2(70., 36.);
    let mut camera = projection.0.camera();
    camera.target += origin;
    let bounds = Rect {
        x: projection.0.bounds().x + origin.x,
        y: projection.0.bounds().y + origin.y,
        ..projection.0.bounds()
    };
    push_camera_state();
    set_camera(&camera);
    draw_rectangle(
        bounds.x,
        bounds.y,
        bounds.w,
        bounds.h,
        Color::new(0.03, 0.06, 0.04, 0.83),
    );
    plate(
        Rect::new(70., 36., projection.0.size.x, projection.0.size.y),
        12.,
        rgb(palette().surface),
    );
    let (heading, title_x) = if help_tab.is_some() {
        ("Help", 184.)
    } else {
        ("Rules", 196.)
    };
    words(heading, 102., 86., 27., rgb(palette().muted));
    let title = variant.title();
    let size = (28. * (636. - title_x) / art::text_width(title, 28.))
        .min(28.)
        .floor();
    words(title, title_x, 86., size, rgb(palette().accent));
    if let Some(tab) = help_tab {
        for (candidate, label, rect) in [
            (Tab::Rules, "Rules", HELP_RULES),
            (Tab::Shortcuts, "Shortcuts", HELP_SHORTCUTS),
        ] {
            shortcut_button(rect, label, 19., mouse);
            if tab == candidate {
                frame(rect, rgb(palette().accent));
            }
        }
    }
    match help_tab.unwrap_or(Tab::Rules) {
        Tab::Rules => scroll.draw(active_rules(variant, mode), body),
        Tab::Shortcuts => {
            let common = variant.common_shortcuts();
            let specific = variant.specific();
            let start = shortcuts.shortcut_start(common.len() + specific.len(), body);
            for (index, &(key, action)) in common
                .iter()
                .chain(specific)
                .skip(start)
                .take(rules_help::shortcut_capacity(body))
                .enumerate()
            {
                let y = body.y + 18. + index as f32 * rules_help::SHORTCUT_ROW;
                let key_size = (18. * 210. / art::text_width(key, 18.).max(1.))
                    .min(18.)
                    .floor();
                words(key, 102., y, key_size, rgb(palette().accent));
                let width = art::text_width(action, 18.).max(1.);
                let size = (18. * (556. / width).min(1.)).floor();
                words(action, 334., y, size, rgb(palette().ink));
            }
        }
    }
    let (hint, label) = match help_tab {
        None => (
            "Wheel or arrows: scroll · F2 or Esc: back to games",
            "Back to games",
        ),
        Some(Tab::Rules) => (
            "Tab: Shortcuts · Wheel or arrows: scroll · F1 or Esc: close",
            "Close",
        ),
        Some(Tab::Shortcuts) => (
            "Tab: Rules · Wheel or arrows: scroll · F1 or Esc: close",
            "Close",
        ),
    };
    words(
        hint,
        102.,
        621. + projection.height_delta(),
        17.,
        rgb(palette().muted),
    );
    shortcut_button(projection.close(help_tab.is_none()), label, 20., mouse);
    pop_camera_state();
}

fn render_history(
    statistics: &statistics::Statistics,
    recent: &Result<Vec<Win>, String>,
    summary: Option<&Result<Summary, String>>,
    replay: &history_replay::Selection,
) {
    let frame = history_frame();
    let mouse = frame.cursor();
    frame.paint(|| {
        frame.scrim(Color::new(0.03, 0.06, 0.04, 0.83));
        history_body(statistics, recent, summary, replay, mouse);
    });
}

fn history_body(
    statistics: &statistics::Statistics,
    recent: &Result<Vec<Win>, String>,
    summary: Option<&Result<Summary, String>>,
    replay: &history_replay::Selection,
    mouse: Vec2,
) {
    plate(HISTORY_PANEL, 12., rgb(palette().surface));
    let title = if summary.is_some() {
        "Statistics"
    } else {
        "Past deals"
    };
    words(title, 183., 148., 36., rgb(palette().accent));
    words("Local history only", 184., 178., 18., rgb(palette().muted));
    shortcut_button(
        HISTORY_VIEW,
        if summary.is_some() {
            "Past deals (Tab)"
        } else {
            "Summary (Tab)"
        },
        18.,
        mouse,
    );
    if let Some(summary) = summary {
        statistics.draw(summary, mouse);
        shortcut_button(HISTORY_CLOSE, "Close", 20., mouse);
        return;
    } else {
        shortcut_button(HISTORY_FILTER, &statistics.filter_label(), 18., mouse);
        shortcut_button(HISTORY_GAME, statistics.game_label(), 16., mouse);
        match recent {
            Ok(wins) if wins.is_empty() => {
                words(
                    "No recorded deals here yet.",
                    184.,
                    240.,
                    24.,
                    rgb(palette().ink),
                );
            }
            Ok(wins) => {
                words("Game", 184., 220., 20., rgb(palette().accent));
                words("Deal", 370., 220., 20., rgb(palette().accent));
                words("Time", 663., 220., 18., rgb(palette().accent));
                words("Moves", 748., 220., 17., rgb(palette().accent));
                words("Started (UTC)", 539., 220., 16., rgb(palette().accent));
                words("Result / score", 812., 220., 16., rgb(palette().accent));
                let start = replay.start();
                for (index, win) in wins
                    .iter()
                    .enumerate()
                    .skip(start)
                    .take(history_replay::PAGE)
                {
                    let rect = history_replay::row(index - start);
                    if replay.index() == index || rect.contains(mouse) {
                        plate(
                            rect,
                            4.,
                            rgb(if replay.index() == index {
                                palette().selected
                            } else {
                                palette().bar
                            }),
                        );
                    }
                    let y = rect.y + 23.;
                    let name = win.deal.variant.title();
                    let seconds = win.elapsed_ms / 1000;
                    words(name, 184., y, 18., rgb(palette().ink));
                    let seed = win.deal.seed.to_string();
                    words(
                        &seed,
                        370.,
                        y,
                        (16. * (155. / art::text_width(&seed, 16.).max(1.)).min(1.)).floor(),
                        rgb(palette().ink),
                    );
                    if let Some(date) = statistics.dates.get(index) {
                        words(date, 539., y, 16., rgb(palette().ink));
                    }
                    words(
                        &format!("{}:{:02}", seconds / 60, seconds % 60),
                        663.,
                        y,
                        18.,
                        rgb(palette().ink),
                    );
                    words(&win.moves.to_string(), 748., y, 18., rgb(palette().ink));
                    let outcome = statistics.outcomes.get(index).copied();
                    let score = match outcome {
                        Some(Outcome::Lost | Outcome::Abandoned) => {
                            outcome.map(|o| o.label().to_owned()).unwrap_or_default()
                        }
                        _ => win.score.map_or("Won".into(), RecordedScore::label),
                    };
                    let size =
                        (16. * (128. / art::text_width(&score, 16.).max(1.)).min(1.)).floor();
                    words(&score, 812., y, size, rgb(palette().ink));
                }
            }
            Err(_) => {
                words(
                    "Could not read local history. Your deal is unchanged.",
                    184.,
                    240.,
                    21.,
                    rgb(palette().ink),
                );
                words(
                    "Check accessibility of the Solgame data directory.",
                    184.,
                    270.,
                    18.,
                    rgb(palette().muted),
                );
            }
        }
    }
    shortcut_button(HISTORY_CLOSE, "Close", 20., mouse);
    let page_hint;
    let status = if let (None, Ok(wins)) = (summary, recent) {
        if let Some(win) = wins.get(replay.index()) {
            if history_replay::replay_profile(win.deal).is_some() {
                shortcut_button(
                    history_replay::BUTTON,
                    if replay.armed() {
                        "Confirm replay"
                    } else {
                        "Replay deal (Enter)"
                    },
                    18.,
                    mouse,
                );
                if replay.armed() {
                    "Replace the current deal? Esc cancels."
                } else {
                    page_hint = format!(
                        "↑ ↓ or scroll · Deal {} of {}",
                        replay.index() + 1,
                        wins.len()
                    );
                    &page_hint
                }
            } else {
                "This older shuffle version cannot be replayed."
            }
        } else {
            "F5 or Esc: return to the deal"
        }
    } else {
        "F5 or Esc: return to the deal"
    };
    words(status, 184., 552., 16., rgb(palette().muted));
}

fn accept_checkpoint(dialogs: &mut Dialogs, request: CheckpointCommand) -> bool {
    dialogs.confirm(request, appearance::confirm_abandon())
}

enum PreparedCheckpoint {
    Klondike(Table),
    FreeCell(FreeTable),
    Spider(SpiderTable),
    Pyramid(PyramidTable),
    FortyThieves(GenericTable),
}

impl PreparedCheckpoint {
    fn load(
        store: &Store,
        history: &std::io::Result<History>,
        unrecorded_win: bool,
    ) -> Result<Self, String> {
        let saved = store
            .load_any()
            .map_err(|e| e.to_string())?
            .ok_or("No local checkpoint found")?;
        Self::prepare(saved, history, unrecorded_win)
    }
    fn prepare(
        saved: solgame_app::resume::Saved,
        history: &std::io::Result<History>,
        unrecorded_win: bool,
    ) -> Result<Self, String> {
        if unrecorded_win {
            return Err("A win could not be recorded this session".into());
        }
        let history = history.as_ref().map_err(ToString::to_string)?;
        let (checkpoint, restored) = match saved {
            solgame_app::resume::Saved::Generic(save)
                if solgame_app::spec_game::SpecGame::from_id(save.deal.game.as_str()).is_some() =>
            {
                return GenericTable::from_save(save, history)
                    .map(Self::FortyThieves)
                    .map_err(|e| e.to_string());
            }
            solgame_app::resume::Saved::Generic(save)
                if solgame_app::save_bridge::profile_of(save.deal.game.as_str()).is_none() =>
            {
                return Table::from_save(save, history)
                    .map(Self::Klondike)
                    .map_err(|e| e.to_string());
            }
            solgame_app::resume::Saved::Generic(save) => {
                let checkpoint = solgame_app::save_bridge::save_to_checkpoint(&save)
                    .map_err(|e| e.to_string())?;
                let restored = checkpoint.replay().map_err(|e| e.to_string())?;
                (checkpoint, restored)
            }
        };
        if history
            .get(checkpoint.attempt)
            .map_err(|e| e.to_string())?
            .is_some()
        {
            return Err("This saved attempt already won; start a fresh deal".into());
        }
        match restored {
            Resumed::Klondike(_) => {
                return Err("Klondike saves resume through the shared engine".into());
            }
            Resumed::FreeCell(game) => {
                FreeTable::from_checkpoint(checkpoint, game).map(Self::FreeCell)
            }
            Resumed::Spider(game) => {
                SpiderTable::from_checkpoint(checkpoint, game).map(Self::Spider)
            }
            Resumed::Pyramid(game) => {
                PyramidTable::from_checkpoint(checkpoint, game, history).map(Self::Pyramid)
            }
            Resumed::Golf(_) => return Err("Golf saves resume through the shared engine".into()),
        }
        .map_err(|e| e.to_string())
    }

    fn install(
        self,
        table: &mut Table,
        free: &mut Option<FreeTable>,
        spider: &mut Option<SpiderTable>,
        pyramid: &mut Option<PyramidTable>,
    ) {
        // A replayed deal must not announce its last replayed move as new.
        solgame_app::announcer::forget_moves();
        let scoring = table.next_scoring();
        *free = None;
        *spider = None;
        *pyramid = None;
        table.forty = None;
        match self {
            Self::FortyThieves(active) => table.forty = Some(Box::new(active)),
            Self::Klondike(active) => *table = active,
            Self::FreeCell(active) => *free = Some(active),
            Self::Spider(active) => *spider = Some(active),
            Self::Pyramid(active) => *pyramid = Some(active),
        }
        table.set_next_scoring(scoring);
    }
}

fn checkpoint_input(
    pending: Option<CheckpointCommand>,
    save_key: bool,
    resume_key: bool,
    escape: bool,
    filtered_click: bool,
    mouse: Vec2,
    dialog_mouse: Vec2,
) -> (Option<CheckpointCommand>, bool) {
    if escape {
        return (None, true);
    }
    if filtered_click
        && pending.is_some()
        && (CHECKPOINT_CANCEL.contains(dialog_mouse) || !CHECKPOINT_PANEL.contains(dialog_mouse))
    {
        return (None, true);
    }
    let shortcut = if save_key {
        Some((chrome::Tool::Save.code(), false))
    } else if resume_key {
        Some((chrome::Tool::Resume.code(), false))
    } else {
        None
    };
    let clicked = if !filtered_click {
        None
    } else if let Some(command) = pending {
        CHECKPOINT_CONFIRM
            .contains(dialog_mouse)
            .then_some(command.tool())
    } else if SAVE_RECT.contains(mouse) {
        Some(chrome::Tool::Save)
    } else if RESUME_RECT.contains(mouse) {
        Some(chrome::Tool::Resume)
    } else {
        None
    };
    let commands = host::Commands {
        enabled: &[chrome::Tool::Save, chrome::Tool::Resume],
        toggles: &[],
    };
    (
        commands
            .resolve(clicked, shortcut)
            .and_then(CheckpointCommand::from_tool),
        false,
    )
}

fn checkpoint_dialog(request: CheckpointCommand) {
    let frame = checkpoint_frame();
    let mouse = frame.cursor();
    frame.paint(|| {
        frame.scrim(Color::new(0.03, 0.06, 0.04, 0.83));
        checkpoint_body(request, mouse);
    });
}

fn checkpoint_body(request: CheckpointCommand, mouse: Vec2) {
    plate(CHECKPOINT_PANEL, 12., rgb(palette().surface));
    let (heading, keys, confirm) = match request {
        CheckpointCommand::Save => (
            "Save current deal",
            "F11 confirms · Esc cancels",
            "Save deal",
        ),
        CheckpointCommand::Resume => (
            "Continue saved deal",
            "F12 confirms · Esc cancels",
            "Continue deal",
        ),
    };
    words(heading, 266., 289., 31., rgb(palette().accent));
    words(request.prompt(), 266., 325., 20., rgb(palette().ink));
    words(keys, 266., 351., 17., rgb(palette().muted));
    shortcut_button(CHECKPOINT_CANCEL, "Cancel", 20., mouse);
    shortcut_button(CHECKPOINT_CONFIRM, confirm, 20., mouse);
}

fn abandoned_on_replacement(
    previous: Option<(AttemptId, Option<Win>)>,
    current: Option<(AttemptId, Option<Win>)>,
) -> Option<Win> {
    let (previous, record) = previous?;
    if current.is_some_and(|(current, _)| current == previous) {
        return None;
    }
    record
}

fn save_win(history: &std::io::Result<History>, win: Win, reduced_motion: bool) -> bool {
    let before = history
        .as_ref()
        .ok()
        .and_then(|store| store.summary().ok())
        .map(|summary| summary.for_variant(win.deal.variant));
    let saved = history
        .as_ref()
        .map_err(ToString::to_string)
        .and_then(|store| store.record(win).map_err(|error| error.to_string()));
    let ok = saved.is_ok();
    let recorded = matches!(saved, Ok(true));
    if let Err(error) = saved {
        eprintln!("Could not save local game history: {error}");
    }
    win_dialog::set_celebrating(!reduced_motion);
    win_dialog::open(win, before, ok, recorded);
    ok
}

fn checkpoint_message(message: &str) {
    chrome::message(message);
}

fn command(table: &mut Table, action: Action, confirm: &mut Option<Action>) -> bool {
    if action == Action::Redo && !table.can_redo() {
        return false;
    }
    if action == Action::Rules && !matches!(table.game.layout(), KlondikeLayout::Classic) {
        return false;
    }
    if action == Action::Finish {
        *confirm = None;
        table.toggle_finish();
        return false;
    }
    table.stop_finish();
    if action == Action::Auto {
        *confirm = None;
        table.toggle_autoplay();
        return false;
    }
    if action == Action::Redo {
        table.redo();
        *confirm = None;
        return false;
    }
    if action == Action::Undo {
        *confirm = None;
        table.undo();
        return false;
    }
    if !replacement_allowed(table.game.rules(), action, *confirm) {
        *confirm = Some(action);
        return false;
    }
    let seed = table.game.seed();
    let mut profile =
        if action == Action::New && matches!(table.game.layout(), KlondikeLayout::Classic) {
            appearance::default_draw()
        } else {
            table.game.draw_profile()
        };
    if action == Action::Rules {
        profile = match profile {
            DrawProfile::One => DrawProfile::Three,
            DrawProfile::Three => DrawProfile::One,
        };
    }
    if action == Action::Restart {
        table.restart_deal();
    } else {
        table.replace_deal(seed.wrapping_add(1), profile);
    }
    *confirm = None;
    true
}
use solgame_app::host::{self, CheckpointCommand, Dialogs, PlayKeyEffect, shared_keys};

fn shared_auto_key(
    pressed: impl Fn(KeyCode) -> bool,
    pressed_count: usize,
    left_down: bool,
) -> bool {
    pressed_count == 1 && pressed(chrome::Tool::Auto.code()) && !left_down
}

#[cfg(test)]
#[test]
fn trefoil_f7_arms_the_shared_auto_controller_without_guessing() {
    assert_eq!(chrome::Tool::Auto.code(), KeyCode::F7);
    let pressed = |key| key == KeyCode::F7;
    assert!(!shared_auto_key(pressed, 1, true));
    assert!(!shared_auto_key(pressed, 2, false));
    let mut table = GenericTable::new("trefoil", 0).unwrap();
    table
        .execute(EngineAction::Move {
            from: ZoneId(10),
            to: ZoneId(2),
            count: 1,
        })
        .unwrap();
    if shared_auto_key(pressed, 1, false) {
        table.toggle_autoplay();
    }
    table.advance_autoplay(1., false);
    assert!(table.autoplay_enabled());
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(
        table.message,
        "Waiting for a complete finish. Redeals are manual."
    );
}

/// At most one game action per keyboard frame, including simultaneous presses.
fn play_keys(table: &mut Table, pressed: impl Fn(KeyCode) -> bool, shift: bool) -> PlayKeyEffect {
    use KeyCode::*;
    if pressed(chrome::Tool::Finish.code()) {
        table.toggle_finish();
    } else if pressed(chrome::Tool::Auto.code()) {
        table.toggle_autoplay();
    } else if pressed(Q) {
        table.quick_move();
    } else if let Some(nav) = navigation(&pressed, shift) {
        match nav {
            Navigation::Activate => table.activate(table.focus),
            Navigation::Pile(d) => table.change_pile(d),
            Navigation::Depth(d) => table.change_depth(d),
        }
    } else if table.game.has_stock() && pressed(D) {
        if dispatch(table, SessionCommand::Draw).is_err() {
            table.report_draw_rejection();
        }
        return PlayKeyEffect::KeepFocusVisibility;
    } else {
        return PlayKeyEffect::Unhandled;
    }
    PlayKeyEffect::ShowFocus
}

#[cfg(test)]
mod input_tests {
    use super::*;

    #[test]
    fn shared_group_shortcuts_select_with_space_and_confirm_with_enter() {
        let mut t = GenericTable::new("elevens", 7).unwrap();
        let zones = t.game.spec().zones_of(ZoneRole::Tableau);
        for zone in [zones[6], zones[8]] {
            t.focus = GenericSpot { zone, index: 0 };
            assert_eq!(
                shared_keys(&mut t, |key| key == KeyCode::Space, false),
                PlayKeyEffect::ShowFocus
            );
        }
        assert_eq!(t.group_selection(), &[zones[6], zones[8]]);
        assert_eq!(t.game.move_count(), 0);
        assert_eq!(
            shared_keys(&mut t, |key| key == KeyCode::Enter, false),
            PlayKeyEffect::ShowFocus
        );
        assert!(t.group_selection().is_empty());
        assert_eq!(t.game.move_count(), 1);
    }

    #[test]
    fn shared_stock_shortcut_preserves_mouse_or_keyboard_visibility_even_when_empty() {
        for initial in [false, true] {
            let mut t = GenericTable::new("forty-thieves", 33).unwrap();
            let zone = t.game.spec().zones_of(ZoneRole::Tableau)[0];
            let point = GenericBoard::new(&t.game, generic_layout(&t))
                .card_rects(&t.game, zone)
                .last()
                .unwrap()
                .center();
            let spot = generic_hit(&t, point).unwrap();
            t.activate(spot);
            assert_eq!(t.focus, spot);
            let stock = t.game.spec().first_of(ZoneRole::Stock).unwrap();
            let n = t.game.zone(stock).len();
            assert!(n > 0);
            let mut keys = initial;
            for step in 1..=n + 1 {
                assert!(
                    shared_keys(&mut t, |k| k == KeyCode::D, false)
                        .apply_focus_visibility(&mut keys)
                );
                assert_eq!(keys, initial);
                assert_eq!(t.focus, spot);
                assert_eq!(t.game.zone(stock).len(), n.saturating_sub(step));
                assert_eq!(t.game.move_count(), step.min(n));
            }
            for key in [KeyCode::Tab, KeyCode::Left, KeyCode::Enter] {
                keys = false;
                assert!(shared_keys(&mut t, |k| k == key, false).apply_focus_visibility(&mut keys));
                assert!(keys);
            }
        }
    }

    #[test]
    fn stock_shortcut_keeps_the_existing_focus_visibility_and_draws_once() {
        for initial in [false, true] {
            let mut table = Table::with_draw_profile(5, DrawProfile::Three);
            let stock = table.game.stock_len();
            let focus = Spot::Column(2, 2);
            table.focus = focus;
            let mut keys = initial;
            let effect = play_keys(&mut table, |k| k == KeyCode::D, false);
            assert!(effect.apply_focus_visibility(&mut keys));
            assert_eq!(effect, PlayKeyEffect::KeepFocusVisibility);
            assert_eq!(keys, initial);
            assert_eq!(table.focus, focus);
            assert_eq!(table.game.move_count(), 1);
            assert_eq!(table.game.stock_len(), stock - 3);
        }
    }

    #[test]
    fn rejected_stock_shortcut_is_handled_without_showing_unrelated_focus() {
        let mut table = Table::classic(5, DrawProfile::Three, ScoringMode::Vegas);
        for _ in 0..26 {
            table.draw();
        }
        assert!(table.vegas_stock_exhausted());
        let focus = Spot::Column(2, 2);
        table.focus = focus;
        let mut keys = false;
        let effect = play_keys(&mut table, |k| k == KeyCode::D, false);
        assert!(effect.apply_focus_visibility(&mut keys));
        assert_eq!(effect, PlayKeyEffect::KeepFocusVisibility);
        assert!(!keys);
        assert_eq!(table.focus, focus);
        assert_eq!(table.game.move_count(), 26);
        assert_eq!(table.message, "All Vegas stock passes used.");
    }

    #[test]
    fn concurrent_play_keys_cannot_draw_a_second_card() {
        let mut table = Table::new(5);
        let stock = table.game.stock_len();
        table.focus = Spot::Column(2, 2);
        let effect = play_keys(&mut table, |k| matches!(k, KeyCode::Q | KeyCode::D), false);
        let mut keys = false;
        assert!(effect.apply_focus_visibility(&mut keys));
        assert!(keys);
        assert_eq!(table.game.move_count(), 1);
        assert_eq!(table.game.stock_len(), stock);
        table.focus = Spot::Stock;
        let effect = play_keys(
            &mut table,
            |k| matches!(k, KeyCode::Enter | KeyCode::D),
            false,
        );
        let mut keys = false;
        assert!(effect.apply_focus_visibility(&mut keys));
        assert!(keys);
        assert_eq!(table.game.move_count(), 2);
        assert_eq!(table.game.stock_len(), stock - 1);
    }
}
fn tick_klondike_automation(table: &mut Table, next_auto: &mut f64, now: f64, blocked: bool) {
    if blocked {
        *next_auto = now + 0.22;
    } else if now >= *next_auto && (table.is_finishing() || table.autoplay) {
        if table.is_finishing() {
            table.tick_finish();
        } else {
            table.tick_autoplay();
        }
        *next_auto = now + 0.22;
    }
}

fn board_enabled(confirm: Option<Action>, celebration_active: bool) -> bool {
    confirm.is_none() && !celebration_active
}

/// Display and grouping identity of the window on Linux; a desktop entry should
/// use the same value as `StartupWMClass`.
const APP_ID: &str = "Solgame";

fn settings() -> Conf {
    let (window_width, window_height) = window_size::initial_size();
    Conf {
        window_title: "Solgame".to_owned(),
        window_width,
        window_height,
        window_resizable: true,
        high_dpi: true,
        platform: macroquad::miniquad::conf::Platform {
            // X11 WM_CLASS and Wayland app_id: what panels, docks and task switchers
            // show and group by. Miniquad's default is "miniquad-application".
            linux_wm_class: APP_ID,
            linux_backend: if std::env::var_os("DISPLAY").is_none()
                && std::env::var_os("WAYLAND_DISPLAY").is_some()
            {
                macroquad::miniquad::conf::LinuxBackend::WaylandOnly
            } else {
                macroquad::miniquad::conf::LinuxBackend::X11WithWaylandFallback
            },
            ..Default::default()
        },
        ..Default::default()
    }
}
fn start_seed() -> u64 {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--seed" {
            if let Some(seed) = args.next().and_then(|v| v.parse().ok()) {
                return seed;
            }
        }
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
/// The patience on the board, from whichever table is active.
fn patience_of(
    table: &Table,
    free: Option<&FreeTable>,
    pyramid: Option<&PyramidTable>,
    spider: Option<&SpiderTable>,
) -> CatalogVariant {
    if let Some(active) = &table.forty {
        catalog_for_table(active)
    } else if pyramid.is_some() {
        CatalogVariant::Pyramid
    } else if let Some(active) = spider {
        CatalogVariant::from_spider(active.game.profile())
    } else if let Some(active) = free {
        CatalogVariant::from_freecell(active.game.profile())
    } else {
        CatalogVariant::from_klondike_game(&table.game)
    }
}

/// Whether Auto is on for the table that is active.
fn active_autoplay(
    table: &Table,
    free: Option<&FreeTable>,
    pyramid: Option<&PyramidTable>,
    spider: Option<&SpiderTable>,
) -> bool {
    if let Some(active) = &table.forty {
        active.autoplay_enabled()
    } else if let Some(active) = pyramid {
        active.autoplay_enabled()
    } else if let Some(active) = spider {
        active.autoplay_enabled()
    } else if let Some(active) = free {
        active.autoplay_enabled()
    } else {
        table.autoplay_enabled()
    }
}

/// Give a fresh deal the Auto choice the player's policy asks for (#506).
fn apply_auto_policy(
    table: &mut Table,
    free: &mut Option<FreeTable>,
    spider: &mut Option<SpiderTable>,
    pyramid: &mut Option<PyramidTable>,
    session_auto: &mut bool,
) {
    let patience = patience_of(table, free.as_ref(), pyramid.as_ref(), spider.as_ref());
    let current = active_autoplay(table, free.as_ref(), pyramid.as_ref(), spider.as_ref());
    if let Some(wanted) = auto_policy::change_for_new_deal(patience.favorite_key(), current) {
        *session_auto = wanted;
        inherit_active_autoplay(
            table,
            free.as_mut(),
            pyramid.as_mut(),
            spider.as_mut(),
            wanted,
            true,
        );
    }
}

/// Only the currently active table receives the armed session preference.
fn inherit_active_autoplay(
    klondike: &mut Table,
    free: Option<&mut FreeTable>,
    pyramid: Option<&mut PyramidTable>,
    spider: Option<&mut SpiderTable>,
    choice: bool,
    new_deal: bool,
) {
    // When another controller owns the board, the dormant Klondike
    // table must not retain an armed timer or an unfinished plan.
    klondike.stop_finish();
    klondike.inherit_autoplay(
        choice,
        new_deal
            && free.is_none()
            && pyramid.is_none()
            && spider.is_none()
            && klondike.forty.is_none(),
    );
    if let Some(free) = free {
        free.inherit_autoplay(choice, new_deal);
    }
    if let Some(pyramid) = pyramid {
        pyramid.inherit_autoplay(choice, new_deal);
    }
    if let Some(spider) = spider {
        spider.inherit_autoplay(choice, new_deal);
    }
    if let Some(active) = &mut klondike.forty {
        active.inherit_autoplay(choice, new_deal);
    }
}

fn replace_catalog_deal(
    table: &mut Table,
    free: &mut Option<FreeTable>,
    spider: &mut Option<SpiderTable>,
    pyramid: &mut Option<PyramidTable>,
    variant: CatalogVariant,
) {
    let Some(profile) = variant.checkpoint_profile() else {
        return;
    };
    let seed = pyramid
        .as_ref()
        .map(|active| active.game().seed())
        .or_else(|| spider.as_ref().map(|active| active.game.seed()))
        .or_else(|| free.as_ref().map(|active| active.game.seed()))
        .unwrap_or_else(|| {
            table
                .forty
                .as_ref()
                .map_or_else(|| table.game.seed(), |active| active.game.seed())
        })
        .wrapping_add(1);
    launch_deal(table, free, spider, pyramid, profile, seed);
}

#[cfg(test)]
#[test]
fn vegas_options_select_the_same_catalog_game_and_restore_its_own_slot() -> std::io::Result<()> {
    use solgame_core::engine::klondike::{KLONDIKE_DRAW3, VEGAS_DRAW3};
    let dir = std::env::temp_dir().join(format!("solgame-vegas-slot-{}", std::process::id()));
    let history = Ok(History::new(dir.join("history")));
    let checkpoint = Store::new(dir.join("checkpoint"));
    let slot = |id: &str| Store::in_dir(&dir.join("slots"), id);
    let mut table = Table::classic(5, DrawProfile::Three, ScoringMode::Vegas);
    let (mut free, mut spider, mut pyramid) = (None, None, None);
    assert_eq!(
        CatalogVariant::from_klondike_game(&table.game),
        CatalogVariant::DrawThree
    );
    let variant = CatalogVariant::from_klondike_game(&table.game);
    assert_eq!(
        deal_picker::current_identity(variant, table.game.seed(), table.scoring_mode()),
        "Klondike Vegas · Draw 3 #5"
    );
    table.set_next_scoring(ScoringMode::Standard);
    assert_eq!(
        deal_picker::current_identity(variant, table.game.seed(), table.scoring_mode()),
        "Klondike Vegas · Draw 3 #5"
    );
    assert_eq!(
        deal_picker::next_title(variant, table.next_scoring()),
        "Klondike Standard · Draw 3"
    );

    assert!(
        active_rules(CatalogVariant::DrawThree, table.scoring_mode())
            .stock
            .contains("three passes")
    );
    table.draw();
    let vegas = table.save()?;
    assert_eq!(vegas.deal.game.as_str(), VEGAS_DRAW3);
    checkpoint.save_generic(&vegas)?;
    let change = switch_game_with_autosave(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::FreeCell,
        &history,
        false,
        &slot,
        true,
    )
    .unwrap();
    assert!(change.saved && !change.resumed);
    let active_free = free.as_ref().unwrap();
    let free_variant = CatalogVariant::from_freecell(active_free.game.profile());
    assert_eq!(
        deal_picker::current_identity(free_variant, active_free.game.seed(), table.scoring_mode()),
        format!("{} #{}", free_variant.title(), active_free.game.seed())
    );
    assert!(slot(VEGAS_DRAW3)?.exists());
    assert!(!slot(KLONDIKE_DRAW3)?.exists());
    table.set_next_scoring(ScoringMode::Standard);
    let change = switch_game_with_autosave(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::DrawThree,
        &history,
        false,
        &slot,
        true,
    )
    .unwrap();
    assert!(!change.resumed);
    assert_eq!(table.scoring_mode(), ScoringMode::Standard);
    assert_eq!(table.save()?.deal.game.as_str(), KLONDIKE_DRAW3);
    let classic = Table::classic(5, DrawProfile::Three, ScoringMode::Standard);
    assert_eq!(
        deal_picker::current_identity(variant, classic.game.seed(), classic.scoring_mode()),
        format!("{} #5", variant.title())
    );
    assert!(slot(VEGAS_DRAW3)?.exists());

    PreparedCheckpoint::load(&checkpoint, &history, false)
        .map_err(std::io::Error::other)?
        .install(&mut table, &mut free, &mut spider, &mut pyramid);
    assert_eq!(table.scoring_mode(), ScoringMode::Vegas);
    assert_eq!(table.next_scoring(), ScoringMode::Standard);
    assert_eq!(table.save()?.attempt, vegas.attempt);

    table.set_next_scoring(ScoringMode::Vegas);
    assert_eq!(
        deal_picker::next_title(variant, table.next_scoring()),
        "Klondike Vegas · Draw 3"
    );
    launch_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CheckpointProfile::Klondike(DrawProfile::Three),
        77,
    );
    assert_eq!(table.save()?.deal.game.as_str(), VEGAS_DRAW3);
    assert_eq!(table.game.seed(), 77);
    let _ = switch_game_with_autosave(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::FreeCell,
        &history,
        false,
        &slot,
        true,
    )
    .unwrap();
    let change = switch_game_with_autosave(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::DrawThree,
        &history,
        false,
        &slot,
        true,
    )
    .unwrap();
    assert!(change.resumed);
    assert_eq!(table.save()?.attempt, vegas.attempt);
    assert!(!slot(VEGAS_DRAW3)?.exists());
    std::fs::remove_dir_all(dir)
}

#[cfg(test)]
#[test]
fn returning_to_a_mark_restores_that_position_keeps_the_attempt_and_swaps_back()
-> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-mark-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let history = Ok(History::new(dir.join("history")));
    let mut table = Table::new(5);
    let (mut free, mut spider, mut pyramid) = (None, None, None);
    let save = |table: &Table| current_save(table, &None, &None, &None).unwrap();
    table.draw();
    let attempt = table.attempt_state().0;
    let marked = save(&table);
    assert_eq!(marked.actions.len(), 1);
    // A branch: two more stock draws after the mark.
    table.draw();
    table.draw();
    let branch = save(&table);
    assert_eq!(branch.actions.len(), 3);
    // Return to the mark: the same attempt, the marked position, Undo and Redo still work.
    let mut restore = |table: &mut Table, saved: solgame_core::engine::save::SaveGame| {
        PreparedCheckpoint::prepare(solgame_app::resume::Saved::Generic(saved), &history, false)
            .unwrap()
            .install(table, &mut free, &mut spider, &mut pyramid);
    };
    restore(&mut table, marked.clone());
    assert_eq!(save(&table), marked);
    assert_eq!(table.attempt_state().0, attempt);
    table.undo();
    assert_eq!(save(&table).actions.len(), 0);
    table.redo();
    assert_eq!(save(&table), marked);
    // Returning again swaps back to where the branch was.
    restore(&mut table, branch.clone());
    assert_eq!(save(&table), branch);
    assert_eq!(table.attempt_state().0, attempt);
    // No result was written for any of this.
    assert!(history.as_ref().unwrap().attempts(None)?.is_empty());
    let _ = std::fs::remove_dir_all(dir);
    Ok(())
}

#[cfg(test)]
#[test]
fn switching_games_keeps_each_deal_in_its_own_slot_and_never_abandons_it() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-autosave-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let history = Ok(History::new(dir.join("history")));
    let slot = |id: &str| Store::in_dir(&dir.join("saves"), id);
    let mut table = Table::new(5);
    let (mut free, mut spider, mut pyramid) = (None, None, None);
    macro_rules! go {
        ($variant:expr) => {
            switch_game_with_autosave(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                $variant,
                &history,
                false,
                &slot,
                true,
            )
            .unwrap()
        };
    }
    // Klondike with one real move (a stock draw), then on to FreeCell.
    table.draw();
    let klondike = current_save(&table, &free, &spider, &pyramid).unwrap();
    assert_eq!(klondike.actions.len(), 1);
    let first = go!(CatalogVariant::FreeCell);
    assert_eq!(
        first,
        SwitchOutcome {
            saved: true,
            resumed: false
        }
    );
    assert!(free.is_some());
    assert!(slot(klondike.deal.game.as_str())?.exists());
    // An untouched deal is not worth keeping.
    let second = go!(CatalogVariant::DrawOne);
    assert_eq!(
        second,
        SwitchOutcome {
            saved: false,
            resumed: true
        }
    );
    let back = current_save(&table, &free, &spider, &pyramid).unwrap();
    assert_eq!(back, klondike, "same deal, actions and attempt come back");
    assert!(free.is_none());
    assert!(
        !slot(klondike.deal.game.as_str())?.exists(),
        "resumed slot is cleared"
    );
    // Choosing the game already on the table is a fresh deal, not a resume.
    let same = go!(CatalogVariant::DrawOne);
    assert_eq!(same, SwitchOutcome::default());
    assert_ne!(
        current_save(&table, &free, &spider, &pyramid).unwrap(),
        klondike
    );
    assert!(Store::in_dir(&dir, "../escape").is_err());
    std::fs::remove_dir_all(dir)
}

#[cfg(test)]
#[test]
fn unsupported_generic_checkpoint_does_not_replace_the_current_deal() -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("solgame-reject-generic-{}", std::process::id()));
    let store = Store::new(path.join("checkpoint"));
    let history = Ok(History::new(path.join("history")));
    let mut foreign = GenericTable::new("forty-thieves", 71)?.save()?;
    foreign.deal.game = solgame_core::engine::GameId::new("unregistered-test-profile");
    let bytes = foreign.encode().map_err(std::io::Error::other)?;
    std::fs::create_dir_all(&path)?;
    std::fs::write(path.join("checkpoint"), &bytes)?;
    let mut table = Table::new(33);
    let (mut free, mut spider, mut pyramid) = (None, None, None);
    launch_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CheckpointProfile::Spec(forty_thieves()),
        33,
    );
    let before = table.forty.as_ref().unwrap().save()?;
    let result = PreparedCheckpoint::load(&store, &history, false);
    assert!(result.is_err());
    if let Ok(saved) = result {
        saved.install(&mut table, &mut free, &mut spider, &mut pyramid);
    }
    assert_eq!(table.forty.as_ref().unwrap().save()?, before);
    assert_eq!(std::fs::read(path.join("checkpoint"))?, bytes);
    Ok(())
}

#[cfg(test)]
#[test]
fn forty_thieves_catalog_numbered_deal_save_resume_and_history_share_an_identity()
-> std::io::Result<()> {
    use solgame_app::history::{Attempt, Deal};
    let root = std::env::temp_dir().join(format!("solgame-forty-launch-{}", std::process::id()));
    let history = Ok(History::new(root.join("history")));
    let store = Store::new(root.join("checkpoint"));
    let mut legacy = Table::new(0);
    let (mut free, mut spider, mut pyramid) = (None, None, None);
    replace_catalog_deal(
        &mut legacy,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::Spec(forty_thieves()),
    );
    assert_eq!(legacy.forty.as_ref().unwrap().game.seed(), 1);
    launch_deal(
        &mut legacy,
        &mut free,
        &mut spider,
        &mut pyramid,
        CheckpointProfile::Spec(forty_thieves()),
        33,
    );
    let active = legacy.forty.as_mut().unwrap();
    active.draw();
    let save = active.save()?;
    store.save_generic(&save)?;
    let saved = PreparedCheckpoint::load(&store, &history, false).map_err(std::io::Error::other)?;
    launch_deal(
        &mut legacy,
        &mut free,
        &mut spider,
        &mut pyramid,
        CheckpointProfile::FreeCell,
        8,
    );
    assert!(free.is_some());
    assert!(legacy.forty.is_none());
    saved.install(&mut legacy, &mut free, &mut spider, &mut pyramid);
    assert!(free.is_none());
    let active = legacy.forty.as_ref().unwrap();
    assert_eq!(active.game.seed(), 33);
    assert_eq!(active.game.move_count(), 1);
    assert_eq!(active.save()?.attempt, save.attempt);
    let deal = Deal {
        variant: Variant::Spec(forty_thieves()),
        seed: 33,
        shuffle_version: 1,
    };
    assert_eq!(
        history_replay::replay_profile(deal),
        Some(CheckpointProfile::Spec(forty_thieves()))
    );
    let win = Attempt::start(deal).won(104);
    let history = history?;
    history.record(win)?;
    assert_eq!(history.get(win.attempt)?, Some(win));
    let klondike = Table::new(71).save()?;
    store.save_generic(&klondike)?;
    let history = Ok(history);
    PreparedCheckpoint::load(&store, &history, false)
        .map_err(std::io::Error::other)?
        .install(&mut legacy, &mut free, &mut spider, &mut pyramid);
    assert!(legacy.forty.is_none());
    assert_eq!(legacy.save()?, klondike);
    let freecell = FreeTable::new(72).checkpoint()?;
    store.save(&freecell)?;
    PreparedCheckpoint::load(&store, &history, false)
        .map_err(std::io::Error::other)?
        .install(&mut legacy, &mut free, &mut spider, &mut pyramid);
    assert!(legacy.forty.is_none());
    assert_eq!(free.as_ref().unwrap().game.seed(), 72);
    let encoded = solgame_app::save_bridge::checkpoint_to_save(&freecell)?;
    store.save_generic(&encoded)?;
    PreparedCheckpoint::load(&store, &history, false)
        .map_err(std::io::Error::other)?
        .install(&mut legacy, &mut free, &mut spider, &mut pyramid);
    assert!(legacy.forty.is_none());
    assert_eq!(free.as_ref().unwrap().game.seed(), 72);

    Ok(())
}

/// The active deal in the generic save format, whichever table holds it.
fn current_save(
    table: &Table,
    free: &Option<FreeTable>,
    spider: &Option<SpiderTable>,
    pyramid: &Option<PyramidTable>,
) -> Result<solgame_core::engine::save::SaveGame, String> {
    if let Some(active) = &table.forty {
        return active.save().map_err(|e| e.to_string());
    }
    let checkpoint = if let Some(active) = pyramid {
        active.checkpoint()
    } else if let Some(active) = spider {
        active.checkpoint()
    } else if let Some(active) = free {
        active.checkpoint()
    } else {
        return table.save().map_err(|e| e.to_string());
    }
    .map_err(|e| e.to_string())?;
    solgame_app::save_bridge::checkpoint_to_save(&checkpoint).map_err(|e| e.to_string())
}

/// Identity and, for an unfinished deal with moves, the record of the active attempt.
fn active_attempt_state(
    table: &Table,
    free: &Option<FreeTable>,
    spider: &Option<SpiderTable>,
    pyramid: &Option<PyramidTable>,
) -> (solgame_app::history::AttemptId, Option<Win>) {
    if let Some(active) = &table.forty {
        active.attempt_state()
    } else if let Some(active) = pyramid {
        active.attempt_state()
    } else if let Some(active) = spider {
        active.attempt_state()
    } else if let Some(active) = free {
        active.attempt_state()
    } else {
        table.attempt_state()
    }
}

/// Result of switching games with automatic per-game saves.
#[derive(Debug, Default, PartialEq, Eq)]
struct SwitchOutcome {
    /// The deal being left was stored in its game's slot (so it is not abandoned).
    saved: bool,
    /// A stored deal of the target game was resumed instead of a fresh one.
    resumed: bool,
}

/// Switch to `variant`. A different game keeps the deal in progress in its own
/// slot and resumes the target game's slot when one exists; choosing the game
/// already on the table starts a fresh deal as before.
#[allow(clippy::too_many_arguments)]
fn switch_game_with_autosave(
    table: &mut Table,
    free: &mut Option<FreeTable>,
    spider: &mut Option<SpiderTable>,
    pyramid: &mut Option<PyramidTable>,
    variant: CatalogVariant,
    history: &std::io::Result<History>,
    unrecorded_win: bool,
    slot: &dyn Fn(&str) -> std::io::Result<Store>,
    resume: bool,
) -> Result<SwitchOutcome, String> {
    let mut outcome = SwitchOutcome::default();
    let target = autosave::id(variant, table.next_scoring());
    let active = live_rules(table, free, spider, pyramid);
    let same = target == active.spec().id.as_str();
    if !same
        && active.outcome() == GenericOutcome::Playing
        && active_attempt_state(table, free, spider, pyramid)
            .1
            .is_some()
    {
        let save = current_save(table, free, spider, pyramid)?;
        let store = slot(save.deal.game.as_str()).map_err(|e| e.to_string())?;
        autosave::keep(&store, &save)?;
        outcome.saved = true;
    }
    let store = slot(target).map_err(|e| e.to_string())?;
    if resume && !same {
        if let Some(saved) = autosave::take(&store, target, history, unrecorded_win)? {
            saved.install(table, free, spider, pyramid);
            outcome.resumed = true;
            return Ok(outcome);
        }
    } else if let Err(e) = autosave::discard(&store, target) {
        eprintln!("Unreadable save preserved: {e}");
    }
    replace_catalog_deal(table, free, spider, pyramid, variant);
    Ok(outcome)
}

fn live_rules<'a>(
    table: &'a Table,
    free: &'a Option<FreeTable>,
    spider: &'a Option<SpiderTable>,
    pyramid: &'a Option<PyramidTable>,
) -> &'a RuleGame {
    if let Some(t) = &table.forty {
        &t.game
    } else if let Some(t) = pyramid {
        t.game().rules()
    } else if let Some(t) = spider {
        t.game.rules()
    } else if let Some(t) = free {
        t.game.rules()
    } else {
        table.game.rules()
    }
}

fn catalog_for_table(active: &GenericTable) -> CatalogVariant {
    crate::variant::VARIANTS
        .iter()
        .copied()
        .find(|item| item.history_variant() == active.variant())
        .expect("generic game has a catalog entry")
}

fn launch_deal(
    table: &mut Table,
    free: &mut Option<FreeTable>,
    spider: &mut Option<SpiderTable>,
    pyramid: &mut Option<PyramidTable>,
    profile: CheckpointProfile,
    seed: u64,
) {
    let scoring = table.next_scoring();
    *free = None;
    *spider = None;
    *pyramid = None;
    table.forty = None;
    match profile {
        CheckpointProfile::Spec(game) => {
            table.forty = Some(Box::new(
                GenericTable::new(game.id(), seed).expect("registered spec game"),
            ));
        }
        CheckpointProfile::SpiderTwo => {
            *spider = Some(SpiderTable::with_profile(
                seed,
                solgame_app::spider_game::SpiderProfile::TwoSuit,
            ));
        }
        CheckpointProfile::Spiderette => {
            *spider = Some(SpiderTable::with_profile(
                seed,
                solgame_app::spider_game::SpiderProfile::Spiderette,
            ))
        }
        CheckpointProfile::SpiderFour => {
            *spider = Some(SpiderTable::with_profile(
                seed,
                solgame_app::spider_game::SpiderProfile::FourSuit,
            ));
        }
        CheckpointProfile::GolfNonWrapping => {
            table.forty = Some(Box::new(
                GenericTable::new(solgame_core::engine::golf::GOLF_NON_WRAPPING, seed)
                    .expect("Golf is a registered game"),
            ));
        }
        CheckpointProfile::PyramidSinglePass => *pyramid = Some(PyramidTable::new(seed)),
        CheckpointProfile::FreeCell => *free = Some(FreeTable::new(seed)),
        CheckpointProfile::Seahaven => {
            *free = Some(FreeTable::with_profile(
                seed,
                solgame_core::freecell::Profile::Seahaven,
            ))
        }
        CheckpointProfile::EightOff => {
            *free = Some(FreeTable::with_profile(
                seed,
                solgame_core::freecell::Profile::EightOff,
            ))
        }
        CheckpointProfile::Bakers => {
            *free = Some(FreeTable::with_profile(
                seed,
                solgame_core::freecell::Profile::Bakers,
            ))
        }
        CheckpointProfile::SpiderOne => *spider = Some(SpiderTable::new(seed)),
        CheckpointProfile::Klondike(profile) => *table = Table::classic(seed, profile, scoring),
        CheckpointProfile::Thoughtful => *table = Table::thoughtful(seed),
        CheckpointProfile::Whitehead => *table = Table::whitehead(seed),
        CheckpointProfile::Easthaven => *table = Table::easthaven(seed),
        CheckpointProfile::Yukon => *table = Table::yukon(seed),
        CheckpointProfile::Russian => *table = Table::russian(seed),
    }
    table.set_next_scoring(scoring);
}

#[cfg(test)]
#[test]
fn simple_simon_compound_move_uses_native_drag_and_enter_routes() {
    let (from, to, parked) = (ZoneId(0), ZoneId(8), ZoneId(9));
    let setup = EngineAction::Move {
        from: parked,
        to: from,
        count: 1,
    };
    let mixed = EngineAction::CompoundMove { from, to, count: 2 };
    for keyboard in [false, true] {
        let mut active = GenericTable::new("simple-simon", 1).unwrap();
        active.execute(setup).unwrap();
        let board = GenericBoard::new(&active.game, generic_layout(&active));
        let source_cards = board.card_rects(&active.game, from);
        let start = source_cards[source_cards.len() - 2].point() + vec2(5., 5.);
        let end = board.card_rects(&active.game, to).last().unwrap().center();
        let source = generic_hit(&active, start).unwrap();
        let target = generic_hit(&active, end).unwrap();
        assert_eq!((source.zone, target.zone), (from, to));
        if keyboard {
            for spot in [source, target] {
                active.focus = spot;
                assert_eq!(
                    shared_keys(&mut active, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = generic_held(&active, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                generic_hit(&active, p)
            }) {
                Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                _ => panic!("a visible mixed run should use the normal drag release"),
            }
        }
        assert_eq!(active.save().unwrap().actions, [setup, mixed]);
    }
}

#[cfg(test)]
#[test]
fn emperor_compound_uses_visible_drag_and_keyboard_with_exact_source_flip() -> std::io::Result<()> {
    use solgame_core::engine::{Event, ZoneRole, forty_thieves::EMPEROR, save::SaveGame};
    use solgame_core::{Rank, Suit};

    let history = History::new(std::env::temp_dir().join("solgame-emperor-compound-history"));
    let prep = [(2, 3), (0, 3), (0, 1), (0, 4), (9, 2), (9, 8), (0, 9)];
    let setup = |f, t| EngineAction::Move {
        from: f,
        count: 1,
        to: t,
    };
    for keyboard in [false, true] {
        let mut active = GenericTable::new(EMPEROR, 25)?;
        let columns = active.game.spec().zones_of(ZoneRole::Tableau);
        let (from, to, buffer) = (columns[4], columns[3], columns[0]);
        for (f, t) in prep {
            active.execute(setup(columns[f], columns[t])).unwrap();
        }
        let before = active.game.clone();
        let old_save = active.save()?;
        let old_bytes = old_save.encode().unwrap();
        assert_eq!(before.deal_id().rules_revision, 1);
        assert!(old_bytes.ends_with(&[1, 10, 0, 19, 0, 1]));
        assert_eq!(
            SaveGame::decode(&old_bytes).unwrap().replay().unwrap(),
            before
        );
        let pile = before.zone(from);
        let at = pile.len() - 2;
        assert!(!pile[at - 1].face_up);
        assert_eq!(
            (pile[at].card.rank, pile[at].card.suit),
            (Rank::Four, Suit::Spades)
        );
        assert_eq!(
            (pile[at + 1].card.rank, pile[at + 1].card.suit),
            (Rank::Three, Suit::Diamonds)
        );
        assert!(before.zone(buffer).is_empty());
        assert_eq!(
            columns
                .iter()
                .filter(|&&id| before.zone(id).is_empty())
                .count(),
            1
        );
        assert!(!before.can_lift(from, 2));
        assert!(!before.can_lift_compound(from, 3));
        assert!(!before.can_apply(EngineAction::Move { from, to, count: 2 }));
        let compound = EngineAction::CompoundMove { from, to, count: 2 };
        assert!(before.can_apply(compound));
        assert!(!before.legal_actions().contains(&compound));
        // A different exposed run in the same legal position starts with
        // a red Queen, but the adjacent-rank King is also red.
        let wrong_from = columns[8];
        let wrong_to = columns[7];
        let wrong_pile = before.zone(wrong_from);
        let queen = wrong_pile[wrong_pile.len() - 2].card;
        let king = before.zone(wrong_to).last().unwrap().card;
        assert_eq!((queen.rank, queen.suit), (Rank::Queen, Suit::Hearts));
        assert_eq!((king.rank, king.suit), (Rank::King, Suit::Hearts));
        assert!(before.can_lift_compound(wrong_from, 2));
        assert!(!before.can_apply(EngineAction::CompoundMove {
            from: wrong_from,
            to: wrong_to,
            count: 2,
        }));
        assert!(!before.can_apply(EngineAction::CompoundMove {
            from,
            to: buffer,
            count: 2
        }));
        let mut no_buffer = before.clone();
        no_buffer.apply(setup(columns[1], buffer)).unwrap();
        assert!(!no_buffer.can_apply(compound));
        let mut primitive = before.clone();
        let _ = primitive.apply(setup(from, buffer)).unwrap();
        let middle = primitive.apply(setup(from, to)).unwrap();
        assert_eq!(
            middle,
            [
                Event::CardsMoved { from, to, count: 1 },
                Event::CardFlipped {
                    zone: from,
                    index: (at - 1) as u16,
                    face_up: true
                },
            ]
        );
        primitive.apply(setup(buffer, to)).unwrap();
        let mut atomic = before.clone();
        assert_eq!(
            atomic.apply(compound).unwrap(),
            [
                Event::CardsMoved { from, to, count: 2 },
                Event::CardFlipped {
                    zone: from,
                    index: (at - 1) as u16,
                    face_up: true
                },
            ]
        );
        for index in 0..before.spec().zones.len() {
            let zone = ZoneId(index as u16);
            assert_eq!(atomic.zone(zone), primitive.zone(zone));
        }

        let board = GenericBoard::new(&active.game, generic_layout(&active));
        let start = board.card_rects(&active.game, from)[at].point() + vec2(5., 5.);
        let end = board.card_rects(&active.game, to).last().unwrap().center();
        let source = generic_hit(&active, start).unwrap();
        let target = generic_hit(&active, end).unwrap();
        assert_eq!((source.zone, source.index, target.zone), (from, at, to));
        if keyboard {
            for spot in [source, target] {
                active.focus = spot;
                assert_eq!(
                    shared_keys(&mut active, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = generic_held(&active, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                generic_hit(&active, p)
            }) {
                Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                _ => panic!("a supported Emperor run should reach the shared drag release"),
            }
        }
        assert_eq!(active.game, atomic);
        let mut expected = old_save.actions;
        expected.push(compound);
        let bytes = active.save()?.encode().unwrap();
        assert!(bytes.ends_with(&[8, 14, 0, 13, 0, 2]));
        let saved = SaveGame::decode(&bytes).unwrap();
        assert_eq!(saved.actions, expected);
        let mut resumed = GenericTable::from_save(saved, &history)?;
        assert_eq!(resumed.game, active.game);
        resumed.undo();
        assert_eq!(resumed.game, before);
        assert!(!resumed.game.zone(from)[at - 1].face_up);
        resumed.redo();
        assert_eq!(resumed.game, atomic);
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn maria_buffered_stack_uses_native_input_and_replays() -> std::io::Result<()> {
    use solgame_core::engine::{ZoneRole, forty_thieves::MARIA, save::SaveGame};
    use solgame_core::{Rank, Suit};

    let history = History::new(std::env::temp_dir().join("solgame-maria-buffered-history"));
    let step = |from, to| EngineAction::Move { from, to, count: 1 };
    for keyboard in [false, true] {
        let mut active = GenericTable::new(MARIA, 20)?;
        let columns = active.game.spec().zones_of(ZoneRole::Tableau);
        for to in [1, 0, 8, 7] {
            active.execute(step(columns[5], columns[to])).unwrap();
        }
        let (from, spare, to) = (columns[6], columns[5], columns[7]);
        let before = active.game.clone();
        let at = before.zone(from).len() - 2;
        for (c, rank, suit) in [
            (before.zone(from)[at].card, Rank::Jack, Suit::Hearts),
            (before.zone(from)[at + 1].card, Rank::Ten, Suit::Spades),
            (
                before.zone(to).last().unwrap().card,
                Rank::Queen,
                Suit::Spades,
            ),
        ] {
            assert_eq!((c.rank, c.suit), (rank, suit));
        }
        assert_eq!(
            columns
                .iter()
                .filter(|&&id| before.zone(id).is_empty())
                .count(),
            1
        );
        assert!(before.zone(spare).is_empty());
        let ordinary = EngineAction::Move { from, to, count: 2 };
        assert!(!before.can_apply(ordinary));
        let compound = EngineAction::CompoundMove { from, to, count: 2 };
        assert!(before.can_apply(compound));
        let mut proof = before.clone();
        for action in [step(from, spare), step(from, to), step(spare, to)] {
            proof.apply(action).unwrap();
        }
        let board = GenericBoard::new(&active.game, generic_layout(&active));
        let start = board.card_rects(&active.game, from)[at].point() + vec2(5., 5.);
        let end = board.card_rects(&active.game, to).last().unwrap().center();
        let source = generic_hit(&active, start).unwrap();
        let target = generic_hit(&active, end).unwrap();
        assert_eq!((source.zone, source.index, target.zone), (from, at, to));
        if keyboard {
            for spot in [source, target] {
                active.focus = spot;
                assert_eq!(
                    shared_keys(&mut active, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = generic_held(&active, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                generic_hit(&active, p)
            }) {
                Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                _ => panic!("a supported Maria run should reach the shared drag release"),
            }
        }
        assert_eq!(active.game.view(), proof.view());
        let bytes = active.save()?.encode().unwrap();
        let save = SaveGame::decode(&bytes).unwrap();
        assert_eq!(save.actions.last(), Some(&compound));
        let mut resumed = GenericTable::from_save(save, &history)?;
        assert_eq!(resumed.game, active.game);
        resumed.undo();
        assert_eq!(resumed.game, before);
        resumed.redo();
        assert_eq!(resumed.game, active.game);
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn castles_in_spain_uses_shared_drag_and_keyboard_with_source_reveal() -> std::io::Result<()> {
    use solgame_core::engine::{ZoneId, streets_and_alleys::CASTLES_IN_SPAIN};

    let (from, spare, to) = (ZoneId(5), ZoneId(10), ZoneId(12));
    let single = |from, to| EngineAction::Move { from, to, count: 1 };
    for keyboard in [false, true] {
        let mut active = GenericTable::new(CASTLES_IN_SPAIN, 50)?;
        for dest in [ZoneId(15), ZoneId(5), ZoneId(9), to] {
            active.execute(single(spare, dest)).unwrap();
        }
        let before = active.game.clone();
        let at = before.zone(from).len() - 2;
        assert!(!before.zone(from)[at - 1].face_up);
        let mut proof = before.clone();
        for action in [single(from, spare), single(from, to), single(spare, to)] {
            proof.apply(action).unwrap();
        }
        let board = GenericBoard::new(&active.game, generic_layout(&active));
        let start = board.card_rects(&active.game, from)[at].point() + vec2(5., 5.);
        let end = board.card_rects(&active.game, to).last().unwrap().center();
        let source = generic_hit(&active, start).unwrap();
        let target = generic_hit(&active, end).unwrap();
        assert_eq!((source.zone, source.index, target.zone), (from, at, to));
        if keyboard {
            for spot in [source, target] {
                active.focus = spot;
                assert_eq!(
                    shared_keys(&mut active, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = generic_held(&active, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                generic_hit(&active, p)
            }) {
                Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                _ => panic!("a supported Castle run should reach the shared drag release"),
            }
        }
        assert_eq!(active.game.view(), proof.view());
        assert!(active.game.zone(from)[at - 1].face_up);
        assert_eq!(
            active.save()?.actions.last(),
            Some(&EngineAction::CompoundMove { from, to, count: 2 })
        );
        active.undo();
        assert_eq!(active.game.view(), before.view());
        active.redo();
        assert_eq!(active.game.view(), proof.view());
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn whitehead_uses_native_drag_and_enter_for_one_verified_buffered_move() -> std::io::Result<()> {
    use solgame_core::engine::save::SaveGame;
    use solgame_core::{Destination, Move, Rank, Source};

    let history = History::new(std::env::temp_dir().join("solgame-whitehead-buffered-history"));
    let step = |from, to| EngineAction::Move { from, to, count: 1 };

    for keyboard in [false, true] {
        let mut table = Table::whitehead(38);
        // From a genuine seeded deal, open the sole spare column by placing
        // the 10 of spades on the jack of clubs.
        table.drag_transfer(Spot::Column(0, 0), Spot::Column(3, 3));
        assert_eq!(table.game.move_count(), 1);
        assert!(table.game.column(0).is_empty());
        let before = table.game.clone();
        let columns = before.rules().spec().zones_of(ZoneRole::Tableau);
        let source_column = before.column(3);
        let index = source_column.len() - 2;
        assert_eq!(source_column[index].card.rank, Rank::Jack);
        assert_eq!(source_column[index].card.suit, Suit::Clubs);
        assert_eq!(source_column[index + 1].card.rank, Rank::Ten);
        assert_eq!(source_column[index + 1].card.suit, Suit::Spades);
        assert_eq!(before.column(4).last().unwrap().card.rank, Rank::Queen);
        assert_eq!(before.column(4).last().unwrap().card.suit, Suit::Clubs);
        assert_eq!(
            columns
                .iter()
                .filter(|&&id| before.rules().zone(id).is_empty())
                .count(),
            1
        );

        let from = Source::Tableau { column: 3, index };
        let to = Destination::Tableau(4);
        assert!(!before.can_apply(Move::Transfer { from, to }));
        assert!(before.can_pick_up_whitehead(3, index));
        let compound = EngineAction::CompoundMove {
            from: columns[3],
            to: columns[4],
            count: 2,
        };
        assert!(!before.rules().legal_actions().contains(&compound));
        assert!(!before.rules().can_apply(EngineAction::CompoundMove {
            from: columns[3],
            to: columns[0],
            count: 2,
        }));
        let spot = Spot::Column(3, index);
        assert!(!table.quick_at(spot, false, true));
        assert_eq!(table.game, before);

        let mut proof = before.rules().clone();
        for action in [
            step(columns[3], columns[0]),
            step(columns[3], columns[4]),
            step(columns[0], columns[4]),
        ] {
            proof.apply(action).unwrap();
        }
        let start = column_layout(&table.game, 3)[index].point() + vec2(5., 5.);
        let end = column_layout(&table.game, 4).last().unwrap().center();
        let source = hit(&table, start).unwrap();
        let target = hit(&table, end).unwrap();
        assert_eq!(source, spot);
        if keyboard {
            for at in [source, target] {
                table.focus = at;
                assert_eq!(
                    play_keys(&mut table, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = klondike_held(&table, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                hit(&table, p)
            }) {
                Some(Gesture::Transfer(source, target)) => table.drag_transfer(source, target),
                _ => panic!("a Whitehead stack should reach the native drag release"),
            }
        }
        assert_eq!(table.game.rules().view(), proof.view());
        assert_eq!(table.game.move_count(), 2);
        let after = table.game.clone();
        let save = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
        assert_eq!(save.deal, before.rules().deal_id());
        assert_eq!(save.actions.last(), Some(&compound));
        let mut resumed = Table::from_save(save, &history)?;
        assert_eq!(resumed.game, after);
        resumed.undo();
        assert_eq!(resumed.game, before);
        resumed.redo();
        assert_eq!(resumed.game, after);
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn wildflower_compound_drag_and_enter_keep_the_shared_replay_exact() -> std::io::Result<()> {
    use solgame_core::engine::{flower_garden::WILDFLOWER, save::SaveGame};
    // First 30 ordinary actions of the independently tested seed-7 win.
    let prefix = [
        (0, 1, 1),
        (0, 22, 1),
        (10, 22, 1),
        (5, 0, 1),
        (5, 22, 1),
        (4, 22, 1),
        (20, 22, 1),
        (8, 4, 1),
        (1, 4, 2),
        (1, 0, 1),
        (0, 3, 1),
        (2, 1, 1),
        (0, 2, 1),
        (0, 4, 1),
        (3, 4, 2),
        (0, 4, 1),
        (5, 0, 1),
        (5, 24, 1),
        (6, 24, 1),
        (13, 4, 1),
        (18, 4, 1),
        (1, 4, 1),
        (3, 1, 1),
        (3, 2, 1),
        (3, 22, 1),
        (19, 3, 1),
        (7, 3, 1),
        (0, 3, 1),
        (5, 0, 1),
        (5, 0, 1),
    ];
    let history = History::new(std::env::temp_dir().join("solgame-wildflower-compound-history"));
    let (from, to, buffer) = (ZoneId(2), ZoneId(0), ZoneId(5));
    let mixed = EngineAction::CompoundMove { from, to, count: 2 };
    for keyboard in [false, true] {
        let mut active = GenericTable::new(WILDFLOWER, 7)?;
        let mut piles = active.game.spec().zones_of(ZoneRole::Tableau);
        let bouquet = active.game.spec().zones_of(ZoneRole::Reserve);
        piles.extend(&bouquet);
        piles.extend(active.game.spec().zones_of(ZoneRole::Foundation));
        for (f, t, count) in prefix {
            active
                .execute(EngineAction::Move {
                    from: piles[f],
                    to: piles[t],
                    count,
                })
                .unwrap();
        }
        let previous = active.save()?;
        let old_bytes = previous.encode().unwrap();
        assert!(old_bytes.ends_with(&[1, 5, 0, 0, 0, 1]));
        assert_eq!(
            SaveGame::decode(&old_bytes).unwrap().replay().unwrap(),
            active.game
        );
        assert_eq!(active.game.deal_id().rules_revision, 1);
        assert!(
            !active
                .game
                .can_apply(EngineAction::Move { from, to, count: 2 })
        );
        assert!(active.game.can_apply(mixed));
        assert!(active.game.zone(buffer).is_empty());
        assert!(
            !active
                .game
                .legal_actions()
                .iter()
                .any(|action| matches!(action, EngineAction::CompoundMove { .. }))
        );
        let old = active.game.clone();
        let occupied_bouquet = bouquet
            .into_iter()
            .find(|&zone| !old.zone(zone).is_empty())
            .unwrap();
        for rejected in [
            EngineAction::CompoundMove {
                from,
                to: buffer,
                count: 2,
            },
            EngineAction::CompoundMove {
                from: occupied_bouquet,
                to,
                count: 1,
            },
            EngineAction::CompoundMove {
                from,
                to: occupied_bouquet,
                count: 2,
            },
        ] {
            assert!(active.execute(rejected).is_err());
            assert_eq!(active.game, old);
            assert_eq!(active.save()?.actions, previous.actions);
        }
        let mut primitive = old.clone();
        for (from, to) in [(from, buffer), (from, to), (buffer, to)] {
            primitive
                .apply(EngineAction::Move { from, to, count: 1 })
                .unwrap();
        }
        let board = GenericBoard::new(&active.game, generic_layout(&active));
        let source_cards = board.card_rects(&active.game, from);
        let start = source_cards[source_cards.len() - 2].point() + vec2(5., 5.);
        let end = board.card_rects(&active.game, to).last().unwrap().center();
        let source = generic_hit(&active, start).unwrap();
        let target = generic_hit(&active, end).unwrap();
        assert_eq!((source.zone, target.zone), (from, to));
        if keyboard {
            for spot in [source, target] {
                active.focus = spot;
                assert_eq!(
                    shared_keys(&mut active, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = generic_held(&active, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                generic_hit(&active, p)
            }) {
                Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                _ => panic!("a visible mixed run should use the normal drag release"),
            }
        }
        assert_eq!(active.game.view(), primitive.view());
        assert_eq!(active.game.move_count(), prefix.len() + 1);
        assert!(active.game.zone(buffer).is_empty());
        let saved = active.save()?;
        assert_eq!(saved.actions.last(), Some(&mixed));
        assert_eq!(&saved.actions[..prefix.len()], previous.actions.as_slice());
        let new_bytes = saved.encode().unwrap();
        assert!(new_bytes.ends_with(&[8, 2, 0, 0, 0, 2]));
        let mut restored =
            GenericTable::from_save(SaveGame::decode(&new_bytes).unwrap(), &history)?;
        assert_eq!(restored.game, active.game);
        restored.undo();
        assert_eq!(restored.game.view(), old.view());
        assert_eq!(restored.save()?.actions, previous.actions);
        restored.redo();
        assert_eq!(restored.game, active.game);
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn mixed_native_spider_drags_and_enter_replay_through_compact_checkpoints() -> std::io::Result<()> {
    use solgame_app::{
        resume::{Action as SavedAction, Resumed, Saved, Store},
        save_bridge,
        spider_game::SpiderProfile,
    };
    use solgame_core::spider::Action as Move;
    let prep = [
        (8, 4, 1),
        (8, 2, 1),
        (8, 4, 1),
        (8, 7, 1),
        (2, 3, 1),
        (8, 0, 1),
    ];
    let small = [(2, 3, 1), (0, 1, 1), (5, 3, 1)];
    let reveal = [(1, 3, 1), (1, 5, 1), (6, 1, 1), (6, 2, 1), (0, 6, 1)];
    let cases: [(_, _, &[_], _, _, _); 4] = [
        (SpiderProfile::TwoSuit, 695, &prep, 4, 0, 8),
        (SpiderProfile::FourSuit, 695, &prep, 4, 0, 8),
        (SpiderProfile::Spiderette, 10, &small, 3, 1, 0),
        (SpiderProfile::Spiderette, 1, &reveal, 5, 2, 0),
    ];
    let dir = std::env::temp_dir().join(format!("solgame-spider-compound-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    for (profile, seed, prefix, from, to, buffer) in cases {
        for keyboard in [false, true] {
            let mut active = SpiderTable::with_profile(seed, profile);
            for &(f, t, n) in prefix {
                let index = active.game.columns()[f].len() - n;
                active.transfer(
                    SpiderSpot(Zone::Column(f), index),
                    SpiderSpot(Zone::Column(t), 0),
                );
            }
            let previous = active.checkpoint()?;
            assert_eq!(previous.actions.len(), prefix.len());
            assert!(
                previous
                    .actions
                    .iter()
                    .all(|action| matches!(action, SavedAction::Spider(Move::Move { .. })))
            );
            let store = Store::new(dir.join(format!("{profile:?}-{keyboard}")));
            store.save(&previous)?;
            let (old, Resumed::Spider(old_game)) = store.load()?.unwrap() else {
                panic!("Spider checkpoint");
            };
            assert_eq!(old, previous);
            assert_eq!(old_game.rules().view(), active.game.rules().view());
            let mut primitive = old_game.clone();
            for (f, t) in [(from, buffer), (from, to), (buffer, to)] {
                let index = primitive.columns()[f].len() - 1;
                primitive
                    .apply(Move::Move {
                        from: f,
                        index,
                        to: t,
                    })
                    .unwrap();
            }
            let before = active.game.rules().view();
            let index = active.game.columns()[from].len() - 2;
            assert!(!active.game.can_transfer(from, index, to));
            assert!(active.game.can_compound_transfer(from, index, to));
            assert!(
                !active.game.can_compound_transfer(from, index, buffer),
                "destination cannot double as the sole buffer"
            );
            assert!(!active.game.can_compound_transfer(from, index, from));
            let bad = (0..active.game.columns().len())
                .find(|&col| {
                    col != from
                        && col != buffer
                        && active.game.columns()[col].last().is_some_and(|top| {
                            top.rank.value() != active.game.columns()[from][index].rank.value() + 1
                        })
                })
                .unwrap();
            assert!(!active.game.can_compound_transfer(from, index, bad));
            let from_rects = active.layout().column(&active.game, from);
            let start = from_rects[index].point() + vec2(5., 5.);
            let end = active
                .layout()
                .column(&active.game, to)
                .last()
                .unwrap()
                .center();
            let source = spider_hit(&active, start).unwrap();
            let target = spider_hit(&active, end).unwrap();
            assert_eq!(source, SpiderSpot(Zone::Column(from), index));
            let mut rejected = old_game.clone();
            assert!(rejected.apply_compound(from, index, buffer).is_err());
            assert_eq!(rejected.rules().view(), before);
            let mut hidden = old_game.clone();
            assert!(!hidden.can_lift_compound(2, 0) || profile == SpiderProfile::Spiderette);
            assert!(hidden.apply_compound(2, 0, to).is_err());
            assert_eq!(hidden.rules().view(), before);
            if keyboard {
                for spot in [source, target] {
                    active.focus = spot;
                    assert!(matches!(
                        navigation(|key| key == KeyCode::Enter, false),
                        Some(Navigation::Activate)
                    ));
                    spider_activate(&mut active, spot, &mut DealMotion::default(), true);
                }
            } else {
                let held = spider_held(&active, source, start).unwrap();
                assert_eq!(held.rects().len(), 2);
                match release(Some((source, start)), end, Some(&held), |point| {
                    spider_hit(&active, point)
                }) {
                    Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                    _ => panic!("visible mixed stack should reach native transfer"),
                }
            }
            assert_eq!(
                active.game.rules().view(),
                primitive.rules().view(),
                "{profile:?}"
            );
            assert_eq!(active.game.rules().move_count(), prefix.len() + 1);
            if profile == SpiderProfile::Spiderette && seed == 1 {
                assert!(!old_game.columns()[from][index - 1].face_up);
                assert!(active.game.columns()[from][index - 1].face_up);
            }
            let saved = active.checkpoint()?;
            assert_eq!(
                saved.actions.last(),
                Some(&SavedAction::SpiderCompound { from, index, to })
            );
            assert_eq!(&saved.actions[..prefix.len()], previous.actions.as_slice());
            store.save(&saved)?;
            let Some(Saved::Generic(generic)) = store.load_any()? else {
                panic!("legacy Spider checkpoint converts to generic save");
            };
            assert!(matches!(
                generic.actions.last(),
                Some(solgame_core::engine::Action::CompoundMove { count: 2, .. })
            ));
            assert_eq!(generic.replay().unwrap(), *active.game.rules());
            assert_eq!(save_bridge::save_to_checkpoint(&generic)?, saved);
            // The writer must also accept a compound checkpoint already in its slot.
            store.save(&saved)?;
            let (restored, Resumed::Spider(game)) = store.load()?.unwrap() else {
                panic!("Spider restore");
            };
            assert_eq!(restored, saved);
            assert_eq!(game.rules(), active.game.rules());
            let mut resumed = SpiderTable::from_checkpoint(restored, game)?;
            resumed.undo();
            assert_eq!(resumed.game.rules().view(), old_game.rules().view());
            assert_eq!(resumed.checkpoint()?.actions, previous.actions);
            resumed.redo();
            assert_eq!(resumed.game.rules(), active.game.rules());
        }
    }
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[cfg(test)]
#[test]
fn four_suit_drag_uses_the_registered_generic_run_predicate() {
    use solgame_app::spider_game::SpiderProfile;
    let spot = |column, index| SpiderSpot(Zone::Column(column), index);
    let mut table = SpiderTable::with_profile(42, SpiderProfile::FourSuit);
    let only = spot(1, 5);
    assert!(spider_held(&table, only, Vec2::ZERO).is_some());
    table.transfer(only, spot(3, 5));
    let mixed = spot(3, 5);
    assert!(spider_held(&table, mixed, Vec2::ZERO).is_none());
    let before = table.checkpoint().unwrap();
    table.transfer(mixed, spot(2, 0));
    assert_eq!(table.checkpoint().unwrap().actions, before.actions);
    assert_eq!(table.game.columns()[3].len(), 7);

    let mut table = SpiderTable::with_profile(0, SpiderProfile::FourSuit);
    table.transfer(spot(3, 5), spot(1, 5));
    let suited = spot(1, 5);
    assert!(spider_held(&table, suited, Vec2::ZERO).is_some());
    table.transfer(suited, spot(4, 4));
    let target = &table.game.columns()[4];
    assert_eq!(target.len(), 7);
    assert_eq!(target[5].suit, target[6].suit);
    assert_eq!(target[5].rank.value(), target[6].rank.value() + 1);
    assert_eq!(table.checkpoint().unwrap().actions.len(), 2);
}

#[cfg(test)]
#[test]
fn two_suit_catalog_and_new_replay_keep_profile_and_seed() {
    use solgame_app::spider_game::{SpiderGame as Game, SpiderProfile as Profile};
    let mut table = Table::with_draw_profile(u64::MAX, DrawProfile::Three);
    let mut free = None;
    let mut spider = None;
    let mut pyramid = None;
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::SpiderTwoSuit,
    );
    let active = spider.as_mut().unwrap();
    assert_eq!(active.game.profile(), Profile::TwoSuit);
    assert_eq!(active.game.seed(), 0);
    active.activate(SpiderSpot(Zone::Stock, 0));
    let mut confirm = None;
    assert!(!spider_command(active, Action::Restart, &mut confirm));
    assert!(spider_command(active, Action::Restart, &mut confirm));
    assert_eq!(active.game.seed(), 0);
    assert_eq!(active.game.profile(), Profile::TwoSuit);
    assert_eq!(
        active.game.columns(),
        Game::with_profile(0, Profile::TwoSuit).columns()
    );
    assert!(!spider_command(active, Action::New, &mut confirm));
    assert!(spider_command(active, Action::New, &mut confirm));
    assert_eq!(active.game.seed(), 1);
    assert_eq!(active.game.profile(), Profile::TwoSuit);
    assert_eq!(
        active.game.columns(),
        Game::with_profile(1, Profile::TwoSuit).columns()
    );
    assert_eq!(active.attempt_state().1, None);
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::SpiderOneSuit,
    );
    let active = spider.as_ref().unwrap();
    assert_eq!(active.game.seed(), 2);
    assert_eq!(active.game.profile(), Profile::OneSuit);
    assert_eq!(active.game.columns(), Game::new(2).columns());
    assert_eq!(active.attempt_state().1, None);
}

#[cfg(test)]
#[test]
fn history_replay_launches_exact_historical_profile_seed_and_fresh_attempt() {
    use solgame_app::history::{Attempt, Deal, Variant};
    let mut table = Table::with_draw_profile(42, DrawProfile::Three);
    table.draw();
    let previous = table.save().unwrap();
    let golf = Variant::from_game_id(solgame_core::engine::golf::GOLF_NON_WRAPPING)
        .expect("Golf is a registered game");
    let original = Attempt::start(Deal {
        variant: golf,
        shuffle_version: CheckpointProfile::GolfNonWrapping.shuffle_version(),
        seed: 0,
    })
    .won(51);
    let mut free = None;
    let mut spider = None;
    let mut pyramid = None;
    let mut replay = history_replay::Selection::default();
    assert!(replay.request(&[original]).is_none());
    let (profile, seed) = replay.request(&[original]).unwrap();
    launch_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        profile,
        seed,
    );
    let active = table.forty.as_ref().expect("Golf runs on the shared table");
    assert_eq!(active.game.spec().id.as_str(), "golf-non-wrapping");
    assert_eq!(active.game.seed(), original.deal.seed);
    let save = active.save().unwrap();
    assert!(save.actions.is_empty());
    let attempt = active.attempt_state().0;
    assert_ne!(attempt, original.attempt);
    assert_ne!(
        attempt,
        solgame_app::history::AttemptId::from_bytes(&previous.attempt).unwrap()
    );
    assert_eq!(original.moves, 51);
}

#[cfg(test)]
#[test]
fn two_suit_history_replay_starts_fresh_attempt_and_abandons_only_the_old_one() {
    use solgame_app::history::{Attempt, Deal};
    use solgame_app::spider_game::{SpiderGame as Game, SpiderProfile as Profile};

    let mut table = Table::with_draw_profile(42, DrawProfile::Three);
    let mut free = None;
    let mut spider = Some(SpiderTable::with_profile(73, Profile::TwoSuit));
    let mut pyramid = None;
    let active = spider.as_mut().unwrap();
    let untouched = active.attempt_state();
    assert!(untouched.1.is_none());
    active.activate(SpiderSpot(Zone::Stock, 0));
    let played = active.attempt_state();
    assert_eq!(played.0, untouched.0);
    assert_eq!(played.1.unwrap().deal.variant, Variant::SpiderTwo);
    assert!(abandoned_on_replacement(Some(played), Some(played)).is_none());

    let recorded = Attempt::start(Deal {
        variant: Variant::SpiderTwo,
        shuffle_version: CheckpointProfile::SpiderTwo.shuffle_version(),
        seed: 777,
    })
    .won(66);
    let mut replay = history_replay::Selection::default();
    assert!(replay.request(&[recorded]).is_none());
    let (profile, seed) = replay.request(&[recorded]).unwrap();
    launch_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        profile,
        seed,
    );
    let active = spider.unwrap();
    assert_eq!(active.game.profile(), Profile::TwoSuit);
    assert_eq!(active.game.seed(), recorded.deal.seed);
    assert_eq!(
        active.game.columns(),
        Game::with_profile(777, Profile::TwoSuit).columns()
    );
    let fresh = active.attempt_state();
    assert_ne!(fresh.0, recorded.attempt);
    assert!(fresh.1.is_none());
    let abandoned = abandoned_on_replacement(Some(played), Some(fresh)).unwrap();
    assert_eq!(abandoned.attempt, played.0);
    assert_eq!(abandoned.deal.seed, 73);
    assert_eq!(abandoned.moves, 1);
}

#[cfg(test)]
#[test]
fn catalog_seed_follows_current_attempt_and_selects_exact_variant() {
    let mut table = Table::with_draw_profile(u64::MAX, DrawProfile::Three);
    table.draw();
    let original = table.save().unwrap();
    let mut free = None;
    let mut spider = None;
    let mut pyramid = None;
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::SpiderOneSuit,
    );
    assert_eq!(spider.as_ref().map(|active| active.game.seed()), Some(0));
    assert!(free.is_none());
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::FreeCell,
    );
    assert_eq!(free.as_ref().map(|active| active.game.seed()), Some(1));
    assert!(spider.is_none());
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::DrawOne,
    );
    assert_eq!(table.game.seed(), 2);
    assert_eq!(table.game.draw_profile(), DrawProfile::One);
    assert!(free.is_none() && spider.is_none());
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::DrawThree,
    );
    assert_eq!(table.game.seed(), 3);
    assert_eq!(table.game.draw_profile(), DrawProfile::Three);
    let new_attempt = table.save().unwrap();
    assert_ne!(original.attempt, new_attempt.attempt);
    assert_eq!(original.actions.len(), 1);
    assert!(new_attempt.actions.is_empty());
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::Pyramid,
    );
    assert_eq!(pyramid.as_ref().map(|active| active.game().seed()), Some(4));
    assert!(free.is_none() && spider.is_none());
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::SpiderOneSuit,
    );
    assert_eq!(spider.as_ref().map(|active| active.game.seed()), Some(5));
    assert!(pyramid.is_none());
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::from_favorite_key("golf").expect("the old Golf key still resolves"),
    );
    assert_eq!(
        table.forty.as_ref().map(|active| active.game.seed()),
        Some(6)
    );
    assert!(spider.is_none());
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        &mut pyramid,
        CatalogVariant::DrawOne,
    );
    assert!(table.forty.is_none());
    assert_eq!(table.game.seed(), 7);
}

fn exit_requested() -> bool {
    is_quit_requested()
        || ((is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
            && is_key_pressed(chrome::Tool::Exit.code()))
}

async fn choose_opening_game(
    look: Appearance,
    history: &std::io::Result<History>,
    resume_failed: bool,
) -> Option<(Option<PreparedCheckpoint>, Option<CatalogVariant>)> {
    // Without a deal to resume (zero moves, finished, or resume disabled) the
    // picker still opens on the patience played last, not on Klondike.
    let default = recent_games::opening_choice(
        &recent_games::load(),
        CatalogVariant::from_klondike(look.draw),
    );
    let opening_picker = || {
        let mut picker = Catalog::opening(default);
        picker.load_slots(look.scoring);
        picker
    };
    let mut picker = Some(opening_picker());
    let choose_button = Rect::new(W * 0.5 - 130., H * 0.5 - 21., 260., 42.);
    let mut resume_failed = resume_failed;
    look.publish();
    loop {
        if exit_requested() {
            return None;
        }
        viewport::scroll();
        let viewport = Viewport::new(vec2(screen_width(), screen_height()), vec2(W, H));
        set_camera(&viewport.camera());
        let mouse = viewport.pointer(Vec2::from(mouse_position()));
        let click = is_mouse_button_pressed(MouseButton::Left);
        clear_background(if view_options::current().contrast {
            BLACK
        } else {
            look.table.margin()
        });
        if !view_options::current().contrast {
            look.table.draw(viewport::visible());
        }
        if let Some(chooser) = &mut picker {
            let frame = catalog::Frame::new(vec2(screen_width(), screen_height()));
            let cursor = Vec2::from(mouse_position());
            match chooser.input(frame, cursor, click, history) {
                CatalogAction::Replace(variant) => {
                    let id = autosave::id(variant, look.scoring);
                    if view_options::current().autosave {
                        let slot = Store::for_game(id).map_err(|e| e.to_string());
                        if chooser.resume {
                            match slot.and_then(|s| autosave::take(&s, id, history, false)) {
                                Ok(Some(saved)) => {
                                    next_frame().await;
                                    return Some((Some(saved), None));
                                }
                                Ok(None) => resume_failed = true,
                                Err(e) => {
                                    eprintln!("Could not restore {id}: {e}");
                                    resume_failed = true;
                                }
                            }
                            chooser.draw_with_notice(
                                frame,
                                cursor,
                                Some("Could not resume the saved deal. Choose New deal to start fresh."),
                            );
                            next_frame().await;
                            continue;
                        }
                        if let Err(e) = slot.and_then(|s| autosave::discard(&s, id)) {
                            eprintln!("Keeping unreadable save for {id}: {e}");
                        }
                    }
                    next_frame().await;
                    return Some((None, Some(variant)));
                }
                CatalogAction::Close => picker = None,
                CatalogAction::KeepOpen => chooser.draw_with_notice(
                    frame,
                    cursor,
                    resume_failed.then_some(
                        "Could not resume the last deal. Its saved file was left untouched.",
                    ),
                ),
            }
        } else {
            chrome::message(if resume_failed {
                "Could not resume the last deal. Its saved file was left untouched."
            } else {
                "Select a game to begin. Ctrl+Q quits."
            });
            shortcut_button(choose_button, "Select game (F10)", 21., mouse);
            if shortcut(is_key_pressed(KeyCode::F10), click, mouse, choose_button) {
                picker = Some(opening_picker());
            }
        }
        next_frame().await;
    }
}

#[macroquad::main(settings)]
async fn main() {
    let _card_art = shared_card_art::RendererLifetime::start(
        std::env::args_os().any(|arg| arg == "--shared-card-art"),
    );
    art::load_fonts();
    view_options::load();
    motion_speed::load();
    spacing_setting::load();
    auto_policy::load();
    prevent_quit();
    let mut look = Appearance::load();
    let history = History::for_user();
    let explicit_seed = std::env::args().skip(1).any(|arg| arg == "--seed");
    let (checkpoint, selection) = if explicit_seed {
        (None, None)
    } else {
        match autosave::restore_last(view_options::current().autosave, &history) {
            Ok(Some(saved)) => (Some(saved), None),
            result => {
                let failed = result.is_err();
                if let Err(error) = result {
                    eprintln!("Could not restore the last game: {error}");
                }
                let Some(choice) = choose_opening_game(look, &history, failed).await else {
                    return;
                };
                choice
            }
        }
    };
    let mut audio = sound::Player::load();
    let mut original = look;
    let mut table = Table::classic(start_seed(), look.draw, look.scoring);
    let mut free = None::<FreeTable>;
    let mut spider = None::<SpiderTable>;
    let mut pyramid = None::<PyramidTable>;
    let mut spider_down = None::<(SpiderSpot, Vec2)>;
    let mut generic_down = None::<(GenericSpot, Vec2)>;
    let mut switching = false;
    let mut catalog = None::<Catalog>;
    let mut free_down = None::<(FreeSpot, Vec2)>;
    let mut free_auto_click = false;
    let cli_reduced_motion = std::env::args().any(|arg| arg == "--reduced-motion");
    let mut reduced_motion = cli_reduced_motion;
    let mut cascade = victory::PileCascade::default();
    let mut victory = Victory::default();
    let mut free_victory = FreeVictory::default();
    let mut deal_motion = DealMotion::default();
    let mut foundation_motion = FoundationMotion::default();
    let mut deal_pointer = DealPointer::default();

    let mut quiet_resume = checkpoint.is_some();
    if let Some(saved) = checkpoint {
        saved.install(&mut table, &mut free, &mut spider, &mut pyramid);
    } else {
        if let Some(profile) = selection.and_then(CatalogVariant::checkpoint_profile) {
            let seed = table.game.seed();
            launch_deal(
                &mut table,
                &mut free,
                &mut spider,
                &mut pyramid,
                profile,
                seed,
            );
        }
        deal_motion.begin(reduced_motion || look.reduced_motion);
    }
    card_flight::with(|f| f.reset());
    let mut keys = false;
    let checkpoint_store = Store::for_user();
    let mut dialogs = Dialogs::new(host::WindowId(1));
    let mut picker = None::<deal_picker::Picker>;
    let mut panel = None;
    let mut appearance_focus = 0usize;
    let mut face_picker: Option<FacePicker> = None;
    let mut help_tab = rules_help::Tab::default();
    let mut rules_scroll = rules_help::RulesScroll::default();
    let mut shortcuts_scroll = rules_help::RulesScroll::default();
    let mut checkpoint_status = None;
    let mut unrecorded_win = false;
    let mut recent = None;
    let mut history_summary = None;
    let mut stats = statistics::Statistics::default();
    let mut history_selection = history_replay::Selection::default();
    let mut history_save_failed = false;
    let mut open_attempt = None;
    let mut confirm = None;
    let mut next_auto = 0.;
    let mut session_auto = look.auto_move;
    inherit_active_autoplay(
        &mut table,
        free.as_mut(),
        pyramid.as_mut(),
        spider.as_mut(),
        session_auto,
        !quiet_resume,
    );
    if !quiet_resume {
        apply_auto_policy(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            &mut session_auto,
        );
    }
    let mut down: Option<(Spot, Vec2)> = None;
    let mut clicks = table_input::Clicks::default();
    let subscriber = macroquad::input::utils::register_input_subscriber();
    let mut window = WindowInput {
        focused: true,
        question: false,
    };
    let mut manual_pause = pause::Pause::default();
    let mut peek: Option<card_peek::Peek> = None;
    let mut practice: Option<practice::Practice> = None;
    let mut overview = card_overview::Overview::default();
    let mut daily_panel: Option<daily::Daily> = None;
    let mut daily_launch = None;
    let mut notes_panel: Option<notes::Notes> = None;
    // A marked position of the deal on the board (#492): the attempt it
    // belongs to and its save. Returning swaps it with where the player was.
    let mut bookmark: Option<(
        solgame_app::history::AttemptId,
        solgame_core::engine::save::SaveGame,
    )> = None;
    let mut piles_panel: Option<piles::Piles> = None;
    let mut context: Option<context_menu::ContextMenu> = None;
    let mut last_auto = None;
    let mut last_loss = None;
    let mut last_played = None;
    let mut hints = Hints::default();
    let mut last_slot: Option<(String, bool)> = None;
    loop {
        if exit_requested() {
            break;
        }
        macroquad::input::utils::repeat_all_miniquad_input(&mut window, subscriber);
        // Consume once each frame, including frames dispatched to another
        // modal. Typing in a field cannot open Help later after that field closes.
        let question = std::mem::take(&mut window.question);
        let timing = dialogs.begin_frame(window.focused, get_time(), get_frame_time());
        let pending_checkpoint = dialogs.pending().map(|d| d.command);
        let pause = manual_pause.frozen(
            practice.is_some()
                || overview.open()
                || daily_panel.is_some()
                || notes_panel.is_some()
                || piles_panel.is_some()
                || context.is_some()
                || peek.is_some()
                || picker.is_some()
                || !dialogs.board_enabled(window.focused)
                || panel.is_some()
                || catalog.is_some()
                || recent.is_some()
                || confirm.is_some()
                || switching,
        );
        let stuck = if let Some(active) = &table.forty {
            (active.game.outcome() == GenericOutcome::Stuck).then(|| active.progress())
        } else if let Some(active) = &pyramid {
            active.is_stuck().then(|| active.progress())
        } else if let Some(active) = &spider {
            active.game.is_stuck().then(|| active.progress())
        } else if let Some(active) = &free {
            active.game.is_stuck().then(|| active.progress())
        } else {
            table.game.is_stuck().then(|| table.progress())
        };
        if let Some(active) = &mut table.forty {
            active.set_clock_paused(pause || stuck.is_some());
            if pause || stuck.is_some() {
                active.advance_autoplay(timing.now, true);
            }
        } else if let Some(active) = &mut pyramid {
            active.set_clock_paused(pause || stuck.is_some());
            if pause || stuck.is_some() {
                active.advance_autoplay(timing.now, true);
            }
        } else if let Some(active) = &mut spider {
            active.set_clock_paused(pause || stuck.is_some());
            if pause || stuck.is_some() {
                active.advance_autoplay(timing.now, true);
            }
        } else if let Some(active) = &mut free {
            active.set_clock_paused(pause || stuck.is_some());
        } else {
            table.set_clock_paused(pause || stuck.is_some());
        }
        if let Some(record) = stuck.filter(|r| Some(r.attempt) != last_loss) {
            last_loss = Some(record.attempt);
            if let Ok(history) = &history {
                if let Err(error) = history.record_lost(record) {
                    eprintln!("Could not record stuck deal: {error}");
                }
            }
        }
        let active_variant = patience_of(&table, free.as_ref(), pyramid.as_ref(), spider.as_ref());
        // Per-patience Auto memory (#506): note only a change the player made on
        // the same patience, never what a table merely started with.
        let auto_now = active_autoplay(&table, free.as_ref(), pyramid.as_ref(), spider.as_ref());
        chrome::set_auto(auto_now);
        if let Some((patience, before)) = last_auto {
            if patience == active_variant && before != auto_now {
                auto_policy::remember(active_variant.favorite_key(), auto_now);
            }
        }
        last_auto = Some((active_variant, auto_now));
        recent_games::observe_launch(&mut last_played, active_variant);
        // A deal replaced after at least one move, unwon, is recorded as abandoned.
        let state = Some(active_attempt_state(&table, &free, &spider, &pyramid));
        if let Some(record) = abandoned_on_replacement(open_attempt, state) {
            if let Ok(history) = &history {
                if let Err(error) = history.record_abandoned(record) {
                    eprintln!("Could not save abandoned deal: {error}");
                }
            }
        }
        if let Some((id, _)) = state {
            let rules = live_rules(&table, &free, &spider, &pyramid);
            if view_options::current().autosave {
                let game = rules.spec().id.as_str();
                if let Some((previous, was_won)) = last_slot.as_ref() {
                    if (previous == game && !was_won && rules.is_won())
                        || (rules.move_count() == 0
                            && open_attempt.is_some_and(|(old, _)| old != id))
                    {
                        if let Ok(store) = Store::for_game(game) {
                            if let Err(e) = autosave::discard(&store, game) {
                                eprintln!("Keeping unreadable save: {e}");
                            }
                        }
                    }
                }
                last_slot = Some((game.to_owned(), rules.is_won()));
            }
            if std::mem::take(&mut quiet_resume) {
                audio.remember(id, rules.move_count(), stuck.is_some());
            } else {
                audio.observe(id, rules.move_count(), stuck.is_some(), rules.is_won());
            }
        }
        // A fresh deal under a non-default Auto policy (#506). Deals that were
        // resumed with moves keep what they saved.
        if let (Some((id, _)), Some((old, _))) = (state, open_attempt) {
            if id != old && live_rules(&table, &free, &spider, &pyramid).move_count() == 0 {
                apply_auto_policy(
                    &mut table,
                    &mut free,
                    &mut spider,
                    &mut pyramid,
                    &mut session_auto,
                );
            }
        }
        open_attempt = state;
        if let Some(example) = &mut practice {
            if example.frame(look, window.focused) {
                practice = None;
            }
            next_frame().await;
            continue;
        }
        look.publish();
        reduced_motion = cli_reduced_motion || look.reduced_motion;
        if panel != Some(Panel::Help) {
            viewport::scroll();
        }
        let client = vec2(screen_width(), screen_height());
        let viewport = Viewport::new(client, vec2(W, H));
        set_camera(&viewport.camera());
        let (mx, my) = mouse_position();
        let cursor = vec2(mx, my);
        let mouse = viewport.pointer(cursor);
        free_victory.select(free.as_ref().map(|table| table.attempt_state().0));
        let free_celebrating = free_victory.busy();
        let victory_busy = victory.active() || free_celebrating;
        win_dialog::set_celebrating(victory_busy);
        if pause || is_key_pressed(KeyCode::Escape) {
            hints.clear();
        }
        let raw_press = is_mouse_button_pressed(MouseButton::Left);
        if pause
            || overview.open()
            || !get_keys_pressed().is_empty()
            || deal_motion.active()
            || victory_busy
        {
            clicks = table_input::Clicks::default();
        }
        // Render the live table behind a modal without dispatching board input.
        macro_rules! draw_board {
            () => {{
                if let Some(active) = &table.forty {
                    render_generic(active, keys, confirm, look, DealMotion::default());
                } else if let Some(active) = &pyramid {
                    render_pyramid(active, keys, confirm, look, deal_motion);
                } else if let Some(active) = &spider {
                    render_spider(active, keys, confirm, false, look, DealMotion::default());
                } else if let Some(active) = &free {
                    render_free(
                        active,
                        keys,
                        confirm,
                        false,
                        look,
                        DealMotion::default(),
                        &free_victory.cascade,
                    );
                } else {
                    render(&table, keys, confirm, look, &victory, DealMotion::default());
                }
            }};
        }
        // The scratch board has deliberately different hitboxes. Any pointer
        // gesture begun on it may dismiss the animation but never play a card.
        // Keyboard commands can continue immediately against the settled board.
        if let Some(active) = &mut free {
            if active.supermove_frame().is_some() {
                let hold = is_mouse_button_down(MouseButton::Left);
                let release = is_mouse_button_released(MouseButton::Left);
                let pointer = raw_press
                    || hold
                    || release
                    || is_mouse_button_pressed(MouseButton::Right)
                    || is_mouse_button_pressed(MouseButton::Middle)
                    || mouse_wheel().1 != 0.;
                let skip = pointer
                    || pause
                    || reduced_motion
                    || !motion_speed::animated()
                    || !get_keys_pressed().is_empty();
                active.advance_supermove(get_frame_time(), skip);
                if pointer || active.supermove_frame().is_some() {
                    let _ = deal_pointer.filter_left(true, raw_press, hold, release);
                    free_down = None;
                    held::take();
                    clicks = table_input::Clicks::default();
                    draw_board!();
                    present().await;
                    continue;
                }
            }
        }

        if let Some(active) = peek.as_mut() {
            if !window.focused || active.dismiss() {
                peek = None;
                draw_board!();
            } else if !active.draw(look.face, || draw_board!()) {
                peek = None;
            }
            present().await;
            continue;
        }
        // The player's own Pause (#493): nothing but Resume is dispatched, so the
        // resuming press can never also move a card.
        if manual_pause.active() {
            if pause::Pause::resume_requested(raw_press) {
                manual_pause.clear();
                chrome::message("Resumed.");
            }
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            held::take();
            draw_board!();
            if manual_pause.active() {
                pause::draw();
                chrome::message("Paused. Press P, Enter or Space to resume.");
            }
            present().await;
            continue;
        }
        // The card overview (#497) shows the board with the chosen card outlined;
        // like Pause it is modal, so no gesture can fire while it is open.
        if overview.open() {
            if overview.input(raw_press) {
                overview.close();
            } else {
                overview.locate();
            }
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            held::take();
            draw_board!();
            if overview.open() {
                overview.draw(live_rules(&table, &free, &spider, &pyramid));
            }
            present().await;
            continue;
        }
        // The play-area menu (#491): modal, so its clicks and keys never reach a card.
        if let Some(menu) = &mut context {
            if let context_menu::Outcome::Close = menu.input(mouse, raw_press) {
                context = None;
            }
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            held::take();
            draw_board!();
            if let Some(menu) = &context {
                menu.draw();
            }
            present().await;
            continue;
        }
        // The pile overview (#494) is a read-only modal.
        if let Some(panel) = &mut piles_panel {
            if let piles::Outcome::Close = panel.input(raw_press) {
                piles_panel = None;
            }
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            held::take();
            draw_board!();
            if let Some(panel) = &piles_panel {
                panel.draw();
            }
            present().await;
            continue;
        }
        // Private notes (#503): modal, so typing never reaches the game.
        if let Some(panel) = &mut notes_panel {
            if let notes::Outcome::Close = panel.input(raw_press) {
                notes_panel = None;
            }
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            held::take();
            draw_board!();
            if let Some(panel) = &notes_panel {
                panel.draw();
            }
            present().await;
            continue;
        }
        // The daily patience calendar (#504) is modal like the overview.
        if let Some(dialog) = &mut daily_panel {
            match dialog.input(raw_press) {
                daily::Outcome::Waiting => {}
                daily::Outcome::Close => daily_panel = None,
                daily::Outcome::Play(day) => {
                    let (variant, seed) = daily::challenge(day);
                    daily_launch = variant.checkpoint_profile().map(|p| (p, seed, None));
                    if daily_launch.is_some() {
                        daily::note_attempt(day);
                    }
                    daily_panel = None;
                }
            }
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            held::take();
            draw_board!();
            if let Some(dialog) = &daily_panel {
                dialog.draw();
            }
            present().await;
            continue;
        }
        // A click that skips a cascade cannot also activate New game.
        if win_dialog::pending() {
            let skip = raw_press || is_key_pressed(KeyCode::Escape);
            let busy = victory_busy || cascade.active();
            win_dialog::set_celebrating(busy);
            if busy {
                let dt = get_frame_time();
                if victory.active() {
                    victory.update(true, reduced_motion, skip, dt);
                }
                if free_celebrating {
                    if skip {
                        free_victory.dismiss();
                    } else {
                        card_flight::with(|f| f.begin(get_time(), !reduced_motion));
                        free_victory.update(
                            true,
                            true,
                            card_flight::with(|f| f.active()),
                            reduced_motion,
                            dt,
                        );
                    }
                }
                cascade.advance(dt, skip || reduced_motion);
            } else {
                win_dialog::input(raw_press);
            }
            draw_board!();
            if free_celebrating {
                let _card_art = shared_card_art::for_freecell();
                draw_flights(look.face);
            }
            for (card, r) in cascade.cards() {
                face_themed(r, card, look.face);
            }
            present().await;
            continue;
        }
        let raw_hold = is_mouse_button_down(MouseButton::Left);
        let raw_release = is_mouse_button_released(MouseButton::Left);
        let (left_pressed, left_down, left_released) = deal_pointer.filter_left(
            deal_motion.active() || free_celebrating,
            raw_press,
            raw_hold,
            raw_release,
        );
        // The menu bar sits above the game: it consumes its own clicks, and a chosen
        // item acts as a click on the matching toolbar button.
        let menu = chrome::menu_input(
            mouse,
            raw_press,
            (!pause || confirm.is_some())
                && !victory_busy
                && face_picker.is_none()
                && panel != Some(Panel::Help),
        );
        let pause_menu = menu.tool == Some(chrome::Tool::Pause);
        let overview_menu = menu.tool == Some(chrome::Tool::Overview);
        let may_interrupt = !pause
            && !victory_busy
            && !deal_motion.active()
            && !cascade.active()
            && stuck.is_none()
            && face_picker.is_none();
        if menu.tool == Some(chrome::Tool::Practice)
            || (may_interrupt && !menu.pauses_auto && practice::shortcut())
        {
            draw_board!();
            if may_interrupt && !card_flight::with(|f| f.active()) {
                down = None;
                free_down = None;
                spider_down = None;
                generic_down = None;
                held::take();
                clicks = table_input::Clicks::default();
                practice = Some(practice::Practice::new());
            } else {
                chrome::message("Can't start practice right now.");
            }
            present().await;
            continue;
        }
        // Inspect an overlapping face before dispatching the play-area
        // menu. A miss still belongs to the menu, never to quick move.
        if may_interrupt
            && !menu.pauses_auto
            && !menu.consumed
            && menu.tool.is_none()
            && !raw_press
            && !raw_hold
            && !raw_release
            && down.is_none()
            && free_down.is_none()
            && generic_down.is_none()
            && spider_down.is_none()
            && held::current().is_none()
            && !card_flight::with(|f| f.active())
        {
            if let Some(mut request) = card_peek::Peek::request(mouse) {
                clicks = table_input::Clicks::default();
                if request.draw(look.face, || draw_board!()) {
                    peek = Some(request);
                    present().await;
                    continue;
                }
                if matches!(request, card_peek::Peek::Keyboard(_)) {
                    present().await;
                    continue;
                }
            }
        }
        if overview_menu || (!menu.pauses_auto && card_overview::Overview::key_pressed()) {
            if overview.request(may_interrupt) {
                overview.locate();
                down = None;
                free_down = None;
                spider_down = None;
                generic_down = None;
                held::take();
                hints.clear();
                draw_board!();
                present().await;
                continue;
            }
            if overview_menu {
                draw_board!();
                chrome::message("Can't open the card overview right now.");
                present().await;
                continue;
            }
        }
        if context_menu::open_requested() && may_interrupt && !menu.pauses_auto {
            context = Some(context_menu::ContextMenu::open(mouse));
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            held::take();
            hints.clear();
            draw_board!();
            present().await;
            continue;
        }
        if menu.tool == Some(chrome::Tool::Piles) {
            if may_interrupt {
                piles_panel = Some(piles::Piles::open(
                    active_variant.title(),
                    live_rules(&table, &free, &spider, &pyramid),
                ));
                down = None;
                free_down = None;
                spider_down = None;
                generic_down = None;
                held::take();
                hints.clear();
            } else {
                chrome::message("Can't list the piles right now.");
            }
            draw_board!();
            present().await;
            continue;
        }
        {
            let attempt = active_attempt_state(&table, &free, &spider, &pyramid).0;
            let marked = bookmark.as_ref().is_some_and(|(id, _)| *id == attempt);
            if !marked {
                bookmark = None;
            }
            chrome::set_bookmark(active_variant.checkpoint_profile().is_some(), marked);
        }
        if menu.tool == Some(chrome::Tool::Mark) {
            if may_interrupt && active_variant.checkpoint_profile().is_some() {
                let attempt = active_attempt_state(&table, &free, &spider, &pyramid).0;
                chrome::message(match current_save(&table, &free, &spider, &pyramid) {
                    Ok(save) => {
                        bookmark = Some((attempt, save));
                        "Position marked. Return to mark brings you back."
                    }
                    Err(_) => "Can't mark this position.",
                });
            } else {
                chrome::message("Can't mark right now.");
            }
            draw_board!();
            present().await;
            continue;
        }
        if menu.tool == Some(chrome::Tool::ReturnToMark) {
            let result: Result<(), String> = if may_interrupt {
                (|| {
                    let (attempt, saved) = bookmark.clone().ok_or("No mark on this deal")?;
                    if active_attempt_state(&table, &free, &spider, &pyramid).0 != attempt {
                        return Err("The mark belongs to another deal".to_owned());
                    }
                    let here = current_save(&table, &free, &spider, &pyramid)?;
                    PreparedCheckpoint::prepare(
                        solgame_app::resume::Saved::Generic(saved),
                        &history,
                        unrecorded_win,
                    )?
                    .install(&mut table, &mut free, &mut spider, &mut pyramid);
                    inherit_active_autoplay(
                        &mut table,
                        free.as_mut(),
                        pyramid.as_mut(),
                        spider.as_mut(),
                        session_auto,
                        false,
                    );
                    victory = Victory::default();
                    deal_motion = DealMotion::default();
                    foundation_motion.clear();
                    history_save_failed = false;
                    down = None;
                    free_down = None;
                    spider_down = None;
                    generic_down = None;
                    held::take();
                    hints.clear();
                    // Where the player was becomes the mark, so returning again undoes the jump.
                    bookmark = Some((attempt, here));
                    Ok(())
                })()
            } else {
                Err("Can't return right now.".into())
            };
            chrome::message(match result {
                Ok(()) => "Returned to the mark. Return again to come back here.",
                Err(error) => {
                    eprintln!("Return to mark: {error}");
                    "Could not return to the mark. This deal is unchanged."
                }
            });
            draw_board!();
            present().await;
            continue;
        }
        if menu.tool == Some(chrome::Tool::Notes) {
            if may_interrupt {
                notes_panel = Some(notes::Notes::open(
                    active_variant.favorite_key(),
                    active_variant.title(),
                    live_rules(&table, &free, &spider, &pyramid).seed(),
                ));
                while get_char_pressed().is_some() {}
                down = None;
                free_down = None;
                spider_down = None;
                generic_down = None;
                held::take();
                hints.clear();
            } else {
                chrome::message("Can't open notes right now.");
            }
            draw_board!();
            present().await;
            continue;
        }
        if menu.tool == Some(chrome::Tool::Daily) {
            if may_interrupt {
                let wins = history
                    .as_ref()
                    .ok()
                    .and_then(|store| store.all_wins().ok())
                    .unwrap_or_default();
                daily_panel = Some(daily::Daily::new(
                    daily::today(),
                    daily::Record::new(
                        daily::load_attempts(),
                        wins.iter().map(|w| (w.deal.variant, w.deal.seed)).collect(),
                    ),
                ));
                down = None;
                free_down = None;
                spider_down = None;
                generic_down = None;
                held::take();
                hints.clear();
            } else {
                chrome::message("Can't open the daily patience right now.");
            }
            draw_board!();
            present().await;
            continue;
        }
        if pause_menu || (!menu.pauses_auto && pause::key_pressed()) {
            if manual_pause.request(may_interrupt) {
                down = None;
                free_down = None;
                spider_down = None;
                generic_down = None;
                held::take();
                hints.clear();
                draw_board!();
                present().await;
                continue;
            }
            if pause_menu {
                // Refused: say so and leave any drag or hint alone.
                draw_board!();
                chrome::message("Can't pause right now.");
                present().await;
                continue;
            }
        }
        match menu.tool {
            Some(chrome::Tool::Exit) => break,
            Some(chrome::Tool::Speed) => {
                chrome::message(motion_speed::cycle().label());
                draw_board!();
                present().await;
                continue;
            }
            Some(chrome::Tool::Spacing) => {
                chrome::message(spacing_setting::cycle().label());
                draw_board!();
                present().await;
                continue;
            }
            Some(chrome::Tool::AutoStart) => {
                chrome::message(auto_policy::cycle().label());
                draw_board!();
                present().await;
                continue;
            }
            Some(tool @ (chrome::Tool::Sound | chrome::Tool::Volume)) => {
                audio.change(tool == chrome::Tool::Volume);
                draw_board!();
                present().await;
                continue;
            }
            Some(
                tool @ (chrome::Tool::Autosave
                | chrome::Tool::Toolbar
                | chrome::Tool::Status
                | chrome::Tool::Fullscreen
                | chrome::Tool::Contrast
                | chrome::Tool::ZoomIn
                | chrome::Tool::ZoomOut
                | chrome::Tool::ZoomReset),
            ) => {
                view_options::toggle(tool);
                draw_board!();
                present().await;
                continue;
            }
            _ => {}
        }
        if menu.pauses_auto {
            // Menus consume the entire frame, including dismissal; their Auto
            // command is explicit, but may not move a card on that frame.
            if let Some(active) = &mut table.forty {
                if menu.tool == Some(chrome::Tool::Auto)
                    && !pause
                    && !deal_motion.active()
                    && !victory_busy
                    && face_picker.is_none()
                {
                    active.toggle_autoplay();
                    session_auto = active.autoplay_enabled();
                }
                active.advance_autoplay(timing.now, true);
            } else if let Some(active) = &mut pyramid {
                if menu.tool == Some(chrome::Tool::Auto)
                    && !pause
                    && !deal_motion.active()
                    && !victory_busy
                    && face_picker.is_none()
                {
                    active.toggle_autoplay();
                    session_auto = active.autoplay_enabled();
                }
                active.advance_autoplay(timing.now, true);
            } else if let Some(active) = &mut spider {
                if menu.tool == Some(chrome::Tool::Auto)
                    && !pause
                    && !deal_motion.active()
                    && !victory_busy
                    && face_picker.is_none()
                {
                    active.toggle_autoplay();
                    session_auto = active.autoplay_enabled();
                }
                active.advance_autoplay(timing.now, true);
            }
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            held::take();
            draw_board!();
            present().await;
            continue;
        }
        let win_choice = win_dialog::take_choice();
        let (left_pressed, modal_pressed) = routed_left_presses(
            left_pressed,
            menu.consumed,
            view_options::current().toolbar,
            mouse.y,
        );
        // A won deal needs no second press: pre-arm the confirmation, then click once.
        let win_tool = match win_choice {
            Some(win_dialog::Choice::New) => {
                confirm = Some(Action::New);
                Some(chrome::Tool::New)
            }
            Some(win_dialog::Choice::Replay) => {
                confirm = Some(Action::Restart);
                Some(chrome::Tool::Replay)
            }
            Some(win_dialog::Choice::Statistics) => Some(chrome::Tool::History),
            _ => None,
        };
        let exit = if left_pressed
            && stuck.is_some()
            && look.show_stuck
            && !pause
            && !deal_motion.active()
        {
            chrome::stuck_tool(mouse)
        } else {
            None
        };
        let (mouse, left_pressed) = match menu.tool.or(exit).or(win_tool) {
            Some(chrome::Tool::SelectDeal | chrome::Tool::CopyDeal) => (mouse, false),
            Some(chrome::Tool::PileHelp) => {
                if panel.is_none()
                    && catalog.is_none()
                    && recent.is_none()
                    && pending_checkpoint.is_none()
                    && confirm.is_none()
                    && !switching
                    && !deal_motion.active()
                    && !victory_busy
                {
                    pile_help::toggle();
                }
                (mouse, false)
            }
            Some(tool) => (tool.rect().center(), true),
            None => (mouse, left_pressed),
        };
        let prev_held = held::take();
        let keys_pressed = get_keys_pressed();
        pile_help::observe_input(
            vec2(mx, my),
            [
                KeyCode::Tab,
                KeyCode::Left,
                KeyCode::Right,
                KeyCode::Up,
                KeyCode::Down,
                KeyCode::Enter,
                KeyCode::Space,
            ]
            .iter()
            .any(|key| keys_pressed.contains(key)),
        );

        let right_pressed = is_mouse_button_pressed(MouseButton::Right);
        let right_input = right_pressed || is_mouse_button_released(MouseButton::Right);
        let middle_or_wheel = is_mouse_button_pressed(MouseButton::Middle)
            || is_mouse_button_released(MouseButton::Middle)
            || mouse_wheel() != (0., 0.);
        let other_pointer_input = right_input || middle_or_wheel;
        let interrupted = !keys_pressed.is_empty() || raw_press || other_pointer_input;
        // Keep the pre-interruption motion state and the menu's consumed-close gate.
        // Another input in this frame must not act on the same board.
        let overlay = menu.pauses_auto
            || panel.is_some()
            || catalog.is_some()
            || recent.is_some()
            || pending_checkpoint.is_some()
            || confirm.is_some()
            || switching
            || victory_busy;
        clicks.update(
            get_time(),
            mouse,
            raw_press,
            overlay
                || menu.consumed
                || other_pointer_input
                || prev_held.is_some()
                || !keys_pressed.is_empty()
                || deal_motion.active(),
        );
        let right_allowed = look.input != InputStyle::Drag
            && right_click_allowed(
                right_pressed
                    && !is_key_down(KeyCode::LeftControl)
                    && !is_key_down(KeyCode::RightControl),
                overlay,
                raw_press
                    || raw_hold
                    || raw_release
                    || middle_or_wheel
                    || prev_held.is_some()
                    || down.is_some()
                    || free_down.is_some()
                    || generic_down.is_some()
                    || !keys_pressed.is_empty(),
                deal_motion.active(),
            );

        // Stop FreeCell even when input is consumed by a global overlay.
        // Only a deliberate, isolated toggle reaches the FreeCell toolbar below.
        let free_autoplay_toggle = free.is_some()
            && panel.is_none()
            && catalog.is_none()
            && recent.is_none()
            && pending_checkpoint.is_none()
            && confirm.is_none()
            && !switching
            && !victory_busy
            && !other_pointer_input
            && !left_released
            && ((keys_pressed.len() == 1
                && keys_pressed.contains(&chrome::Tool::Auto.code())
                && !raw_press
                && !left_down)
                || (keys_pressed.is_empty()
                    && left_pressed
                    && chrome::Tool::Auto.rect().contains(mouse)));
        // The release (or hold) belonging to the Auto button click is not a
        // new interruption. Every other pointer action still cancels it.
        if raw_press {
            free_auto_click = free_autoplay_toggle && left_pressed;
        }
        let other_left_input = (left_down || left_released) && !free_auto_click;
        if left_released || !is_mouse_button_down(MouseButton::Left) {
            free_auto_click = false;
        }
        if !free_autoplay_toggle && (interrupted || other_left_input) {
            if let Some(active) = &mut free {
                if interrupted {
                    active.stop_autoplay();
                } else {
                    active.pause_autoplay_timer();
                }
            }
        }
        // Preserve the pre-interruption motion state and physical input even
        // when an overlay or another shortcut consumes it before the board.
        let generic_auto_motion = deal_motion.active() || victory_busy || face_picker.is_some();
        if generic_auto_motion || interrupted || raw_hold || raw_release {
            if let Some(active) = &mut table.forty {
                active.advance_autoplay(timing.now, true);
            } else if let Some(active) = &mut pyramid {
                active.advance_autoplay(timing.now, true);
            } else if let Some(active) = &mut spider {
                active.advance_autoplay(timing.now, true);
            }
        }
        deal_motion.advance(timing.delta, interrupted);
        let control = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let open_picker = menu.tool == Some(chrome::Tool::SelectDeal)
            || control && is_key_pressed(chrome::Tool::SelectDeal.code());
        let copy = menu.tool == Some(chrome::Tool::CopyDeal)
            || control && is_key_pressed(chrome::Tool::CopyDeal.code());
        let deal_input = picker.is_some() || (!pause && !victory_busy && (open_picker || copy));
        let help_frame = HelpFrame::new(client);
        let help_mouse = help_frame.pointer(cursor);
        let help_key = shortcut(
            is_key_pressed(chrome::Tool::Help.code()),
            left_pressed && panel != Some(Panel::Help),
            mouse,
            HELP_RECT,
        ) || (panel == Some(Panel::Help)
            && help_frame.clicked_close(cursor, modal_pressed, false));
        // One (pointer, rect, press) triple, so the open panel's Close and the
        // toolbar's Look button can never be mixed up.
        let (look_pointer, look_rect, look_press) = if panel == Some(Panel::Appearance) {
            (
                appearance_panel::cursor(),
                appearance_panel::CLOSE,
                modal_pressed,
            )
        } else {
            (
                mouse,
                appearance_panel::BUTTON,
                left_pressed && panel != Some(Panel::Help),
            )
        };
        let appearance_key = shortcut(
            is_key_pressed(chrome::Tool::Look.code()),
            look_press,
            look_pointer,
            look_rect,
        );
        let escape = is_key_pressed(KeyCode::Escape);
        let help_can_open = !deal_input
            && catalog.is_none()
            && pending_checkpoint.is_none()
            && recent.is_none()
            && confirm.is_none()
            && !switching
            && !victory_busy;
        let question =
            question && window.focused && !menu.consumed && menu.tool.is_none() && !raw_hold;
        let (mut next_panel, requested_tab) = if face_picker.is_some() {
            (panel, None)
        } else {
            help_panel_route(
                panel,
                help_key,
                appearance_key,
                escape,
                help_can_open,
                question,
            )
        };
        if next_panel == Some(Panel::Appearance) && panel.is_none() {
            original = look;
            appearance_focus = 0;
        }
        let mut commit_options =
            panel == Some(Panel::Appearance) && next_panel.is_none() && !escape;
        if panel.is_some() || next_panel.is_some() {
            let was_help = panel == Some(Panel::Help);
            let show_help = next_panel == Some(Panel::Help);
            if help_clock_transition(panel, next_panel) == Some(true) {
                help_tab = rules_help::Tab::default();
                rules_scroll = rules_help::RulesScroll::for_help(active_variant);
                shortcuts_scroll = rules_help::RulesScroll::default();
            }
            if let Some(tab) = requested_tab {
                help_tab = tab;
            } else if was_help && show_help {
                let clicked_tab = if modal_pressed && HELP_RULES.contains(help_mouse) {
                    Some(rules_help::Tab::Rules)
                } else if modal_pressed && HELP_SHORTCUTS.contains(help_mouse) {
                    Some(rules_help::Tab::Shortcuts)
                } else {
                    None
                };
                help_tab.switch(is_key_pressed(KeyCode::Tab), clicked_tab);
                if help_tab == rules_help::Tab::Rules {
                    rules_scroll.input(
                        active_rules(active_variant, table.scoring_mode()),
                        help_frame.body(),
                    );
                } else {
                    shortcuts_scroll.input_shortcuts(
                        active_variant.common_shortcuts().len() + active_variant.specific().len(),
                        help_frame.body(),
                    );
                }
            }
            if let Some(picker) = &mut face_picker {
                match picker.input(modal_pressed) {
                    FacePickerAction::KeepOpen => {}
                    FacePickerAction::Cancel => face_picker = None,
                    FacePickerAction::Accept(theme) => {
                        face_picker = None;
                        if look.face != theme {
                            look.face = theme;
                        }
                    }
                }
            } else if panel == Some(Panel::Appearance) && next_panel == panel {
                let pressed = is_key_pressed;
                use KeyCode::*;
                if let Some(index) = [F2, F3, F4, M].into_iter().position(pressed) {
                    appearance_focus = index;
                    preview_choice(&mut look, index, false);
                } else if (pressed(Left) || pressed(Right))
                    && matches!(
                        appearance_focus,
                        9 | 10 | 14 | appearance_panel::SCORING | appearance_panel::INPUT
                    )
                {
                    preview_choice(&mut look, appearance_focus, pressed(Left));
                } else if pressed(Tab)
                    || pressed(Left)
                    || pressed(Right)
                    || pressed(Up)
                    || pressed(Down)
                {
                    let back = pressed(Left)
                        || pressed(Up)
                        || (pressed(Tab) && (is_key_down(LeftShift) || is_key_down(RightShift)));
                    appearance_focus = appearance_panel::tab_step(appearance_focus, back);
                } else if let Some((group, i)) =
                    modal_pressed.then(appearance_panel::segment_at).flatten()
                {
                    appearance_focus = group;
                    if group == 9 {
                        look.style = palette::Style::ALL[i];
                    } else if group == 14 {
                        look.four_colour = i == 1;
                    } else if group == appearance_panel::INPUT {
                        look.input = InputStyle::ALL[i];
                    } else if group == appearance_panel::SCORING {
                        look.scoring = appearance_panel::SCORE_MODES[i];
                    } else {
                        look.draw = [DrawProfile::One, DrawProfile::Three][i];
                    }
                } else if let Some(index) = if pressed(Enter) || pressed(Space) {
                    Some(appearance_focus)
                } else if modal_pressed {
                    appearance_panel::choice_at()
                } else {
                    None
                } {
                    appearance_focus = index;
                    match index {
                        1 => face_picker = Some(FacePicker::new(look.face)),
                        12 | 13 => {
                            commit_options = index == 13;
                            next_panel = None;
                        }
                        _ => preview_choice(&mut look, index, false),
                    }
                }
            }
            if panel == Some(Panel::Appearance) && next_panel.is_none() {
                if commit_options {
                    table.set_next_scoring(look.scoring);
                    if original.auto_move != look.auto_move {
                        session_auto = look.auto_move;
                        inherit_active_autoplay(
                            &mut table,
                            free.as_mut(),
                            pyramid.as_mut(),
                            spider.as_mut(),
                            session_auto,
                            true,
                        );
                    }
                    persist_appearance(look);
                } else {
                    look = original;
                }
            }
            look.publish();
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            panel = next_panel;
            next_auto = get_time() + 0.22;
            let variant = if let Some(active) = &table.forty {
                render_generic(active, keys, confirm, look, DealMotion::default());
                catalog_for_table(active)
            } else if let Some(active) = &pyramid {
                render_pyramid(active, keys, confirm, look, DealMotion::default());
                CatalogVariant::Pyramid
            } else if let Some(active) = &spider {
                render_spider(active, keys, confirm, false, look, DealMotion::default());
                CatalogVariant::from_spider(active.game.profile())
            } else if let Some(active) = &free {
                render_free(
                    active,
                    keys,
                    confirm,
                    false,
                    look,
                    DealMotion::default(),
                    &Victory::default(),
                );
                CatalogVariant::from_freecell(active.game.profile())
            } else {
                render(&table, keys, confirm, look, &victory, DealMotion::default());
                CatalogVariant::from_klondike_game(&table.game)
            };
            match panel {
                Some(Panel::Help) => render_rules_dialog(
                    variant,
                    table.scoring_mode(),
                    Some(help_tab),
                    &rules_scroll,
                    &shortcuts_scroll,
                    cursor,
                    help_frame,
                ),
                Some(Panel::Appearance) => {
                    if let Some(picker) = face_picker {
                        picker.draw(look);
                    } else {
                        appearance_panel::draw(look, appearance_focus);
                    }
                }
                None => {}
            }
            present().await;
            continue;
        }
        let (checkpoint_key, checkpoint_cancelled) = checkpoint_input(
            pending_checkpoint,
            is_key_pressed(chrome::Tool::Save.code()),
            is_key_pressed(chrome::Tool::Resume.code()),
            is_key_pressed(KeyCode::Escape),
            left_pressed,
            mouse,
            checkpoint_frame().cursor(),
        );
        if !deal_input
            && active_variant.checkpoint_profile().is_some()
            && catalog.is_none()
            && !switching
            && recent.is_none()
            && (pending_checkpoint.is_some()
                || (checkpoint_key.is_some() && confirm.is_none() && !victory_busy))
        {
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            if checkpoint_cancelled {
                if let Some(request) = dialogs.pending() {
                    dialogs.respond(request, host::DialogResult::Cancel);
                }
                checkpoint_status = None;
            } else if let Some(request) = checkpoint_key {
                if !accept_checkpoint(&mut dialogs, request) {
                    checkpoint_status = None;
                } else {
                    let result: Result<(), String> =
                        (|| {
                            let store = checkpoint_store.as_ref().map_err(ToString::to_string)?;
                            match request {
                                CheckpointCommand::Save => {
                                    let save = current_save(&table, &free, &spider, &pyramid)?;
                                    store.save_generic(&save).map_err(|e| e.to_string())?;
                                }
                                CheckpointCommand::Resume => {
                                    PreparedCheckpoint::load(store, &history, unrecorded_win)?
                                        .install(&mut table, &mut free, &mut spider, &mut pyramid);
                                    inherit_active_autoplay(
                                        &mut table,
                                        free.as_mut(),
                                        pyramid.as_mut(),
                                        spider.as_mut(),
                                        session_auto,
                                        false,
                                    );
                                    victory = Victory::default();
                                    deal_motion = DealMotion::default();
                                    foundation_motion.clear();
                                    history_save_failed = false;
                                }
                            }
                            Ok(())
                        })();
                    checkpoint_status = Some(match result {
                        Ok(()) if request == CheckpointCommand::Save => "Deal saved locally.",
                        Ok(()) => "Saved deal resumed.",
                        Err(error) => {
                            eprintln!("Checkpoint: {error}");
                            match request {
                                CheckpointCommand::Save => {
                                    "Could not confirm the save. This deal is unchanged."
                                }
                                CheckpointCommand::Resume => {
                                    "Could not resume a saved unfinished deal. This deal is unchanged."
                                }
                            }
                        }
                    });
                }
            }
            if let Some(active) = &table.forty {
                render_generic(active, keys, confirm, look, DealMotion::default());
            } else if let Some(active) = &pyramid {
                render_pyramid(active, keys, confirm, look, DealMotion::default());
            } else if let Some(active) = &spider {
                render_spider(active, keys, confirm, false, look, DealMotion::default());
            } else if let Some(active) = &free {
                render_free(
                    active,
                    keys,
                    confirm,
                    false,
                    look,
                    DealMotion::default(),
                    &Victory::default(),
                );
            } else {
                render(&table, keys, confirm, look, &victory, DealMotion::default());
            }
            if let Some(request) = dialogs.pending() {
                checkpoint_dialog(request.command);
            } else if let Some(status) = checkpoint_status {
                checkpoint_message(status);
            }
            next_auto = get_time() + 0.22;
            present().await;
            continue;
        }
        if get_last_key_pressed().is_some() || left_pressed {
            checkpoint_status = None;
        }
        let catalog_key = shortcut(
            is_key_pressed(chrome::Tool::Games.code())
                || ((pyramid.is_some() || table.forty.is_some())
                    && is_key_pressed(chrome::Tool::Change.code())),
            left_pressed,
            mouse,
            catalog::BUTTON,
        );
        if let Some(picker) = &mut catalog {
            let frame = catalog::Frame::new(vec2(screen_width(), screen_height()));
            let cursor = vec2(mx, my);
            match picker.input(frame, cursor, modal_pressed, &history) {
                CatalogAction::Close => {
                    catalog = None;
                    next_auto = get_time() + 0.22;
                }
                CatalogAction::KeepOpen => {}
                CatalogAction::Replace(variant) => {
                    let result = if view_options::current().autosave {
                        switch_game_with_autosave(
                            &mut table,
                            &mut free,
                            &mut spider,
                            &mut pyramid,
                            variant,
                            &history,
                            unrecorded_win,
                            &|id| Store::for_game(id),
                            picker.resume,
                        )
                    } else {
                        replace_catalog_deal(
                            &mut table,
                            &mut free,
                            &mut spider,
                            &mut pyramid,
                            variant,
                        );
                        Ok(SwitchOutcome::default())
                    };
                    let switched = match result {
                        Ok(switched) => switched,
                        Err(e) => {
                            eprintln!("Catalog switch failed: {e}");
                            picker.slot_error = true;
                            picker.draw(frame, cursor);
                            present().await;
                            continue;
                        }
                    };
                    if switched.saved {
                        // The attempt moved to a save slot; it was not abandoned.
                        open_attempt = None;
                    }
                    // Shared resume preserves the setting without arming Auto.
                    // Keep the existing behavior of the specialized controllers.
                    let arm_auto = (table.forty.is_none() && pyramid.is_none() && spider.is_none())
                        || !switched.resumed;
                    inherit_active_autoplay(
                        &mut table,
                        free.as_mut(),
                        pyramid.as_mut(),
                        spider.as_mut(),
                        session_auto,
                        arm_auto,
                    );
                    foundation_motion.clear();
                    deal_motion.begin(reduced_motion || switched.resumed);
                    card_flight::with(|f| f.reset());
                    confirm = None;
                    victory = Victory::default();
                    history_save_failed = false;
                    next_auto = get_time() + 0.22;
                    catalog = None;
                }
            }
            if let Some(active) = &table.forty {
                render_generic(active, keys, confirm, look, deal_motion);
            } else if let Some(active) = &pyramid {
                render_pyramid(active, keys, confirm, look, deal_motion);
            } else if let Some(spider) = &spider {
                render_spider(spider, keys, confirm, false, look, deal_motion);
            } else if let Some(free) = &free {
                render_free(
                    free,
                    keys,
                    confirm,
                    false,
                    look,
                    deal_motion,
                    &Victory::default(),
                );
            } else {
                render(&table, keys, confirm, look, &victory, deal_motion);
            }
            if let Some(picker) = &mut catalog {
                picker.draw(frame, cursor);
            }
            present().await;
            continue;
        }
        if !deal_input
            && catalog_key
            && !free_celebrating
            && recent.is_none()
            && pending_checkpoint.is_none()
            && confirm.is_none()
            && !switching
            && !is_key_pressed(KeyCode::Escape)
        {
            let mode = active_variant;
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            if let Some(active) = &table.forty {
                render_generic(active, keys, confirm, look, DealMotion::default());
            } else if let Some(active) = &pyramid {
                render_pyramid(active, keys, confirm, look, DealMotion::default());
            } else if let Some(spider) = &spider {
                render_spider(spider, keys, confirm, false, look, DealMotion::default());
            } else if let Some(free) = &free {
                render_free(
                    free,
                    keys,
                    confirm,
                    false,
                    look,
                    DealMotion::default(),
                    &Victory::default(),
                );
            } else {
                render(&table, keys, confirm, look, &victory, DealMotion::default());
            }
            while get_char_pressed().is_some() {}
            let mut picker = Catalog::new(match mode {
                CatalogVariant::DrawOne | CatalogVariant::DrawThree => {
                    CatalogVariant::from_klondike(look.draw)
                }
                other => other,
            });
            picker.load_slots(table.next_scoring());
            picker.draw(
                catalog::Frame::new(vec2(screen_width(), screen_height())),
                vec2(mx, my),
            );
            catalog = Some(picker);
            present().await;
            continue;
        }
        let history_mouse = history_frame().cursor();
        let history_key = shortcut(
            is_key_pressed(chrome::Tool::History.code()),
            left_pressed,
            if recent.is_some() {
                history_mouse
            } else {
                mouse
            },
            if recent.is_some() {
                HISTORY_CLOSE
            } else {
                HISTORY_RECT
            },
        );
        let escape = is_key_pressed(KeyCode::Escape);
        if deal_input
            || daily_launch.is_some()
            || recent.is_some()
            || (active_variant.checkpoint_profile().is_some()
                && history_key
                && !escape
                && confirm.is_none()
                && (!victory_busy || is_key_pressed(chrome::Tool::History.code())))
        {
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            let cancelled_replay = escape && (stats.cancel() || history_selection.cancel());
            let mut launch = daily_launch.take();
            if launch.is_some() {
                // A daily deal chosen in the calendar starts below.
            } else if deal_input {
                table.stop_finish();
                let seed = pyramid
                    .as_ref()
                    .map(|t| t.game().seed())
                    .or_else(|| spider.as_ref().map(|t| t.game.seed()))
                    .or_else(|| free.as_ref().map(|t| t.game.seed()))
                    .unwrap_or_else(|| {
                        table
                            .forty
                            .as_ref()
                            .map_or_else(|| table.game.seed(), |active| active.game.seed())
                    });
                if let Some(dialog) = &mut picker {
                    match dialog.input(left_pressed, appearance::confirm_abandon()) {
                        deal_picker::Outcome::Cancel => picker = None,
                        deal_picker::Outcome::Waiting => {}
                        deal_picker::Outcome::Start(seed) => {
                            launch = active_variant.checkpoint_profile().map(|p| (p, seed, None));
                            picker = None;
                        }
                    }
                } else if open_picker {
                    while get_char_pressed().is_some() {}
                    checkpoint_status = None;
                    picker = Some(deal_picker::Picker::new(seed));
                } else {
                    let identity =
                        deal_picker::current_identity(active_variant, seed, table.scoring_mode());
                    macroquad::miniquad::window::clipboard_set(&identity);
                    checkpoint_status = Some("Deal copied to clipboard.");
                }
            } else if recent.is_some() && (history_key || (escape && !cancelled_replay)) {
                recent = None;
                history_summary = None;
                history_selection = history_replay::Selection::default();
                next_auto = get_time() + 0.22;
            } else if recent.is_none() {
                stats.open(active_variant.history_variant());
                history_summary = Some(
                    history
                        .as_ref()
                        .map_err(ToString::to_string)
                        .and_then(|store| store.summary().map_err(|e| e.to_string())),
                );
                let loaded = history
                    .as_ref()
                    .map_err(ToString::to_string)
                    .and_then(|store| stats.load(store));
                if let Err(error) = &loaded {
                    eprintln!("Could not read local game history: {error}");
                }
                recent = Some(loaded);
            } else if !escape
                && shortcut(
                    is_key_pressed(KeyCode::Tab),
                    left_pressed,
                    history_mouse,
                    HISTORY_VIEW,
                )
            {
                history_selection.cancel();
                stats.cancel();
                history_summary = if history_summary.is_some() {
                    None
                } else {
                    let totals = history
                        .as_ref()
                        .map_err(ToString::to_string)
                        .and_then(|store| store.summary().map_err(|error| error.to_string()));
                    if let Err(error) = &totals {
                        eprintln!("Could not summarize local game history: {error}");
                    }
                    Some(totals)
                };
            } else if matches!(history_summary, Some(Ok(_))) && !escape {
                if let Ok(store) = &history {
                    if stats.input(history_mouse, left_pressed, store) {
                        history_summary = Some(store.summary().map_err(|e| e.to_string()));
                        recent = Some(stats.load(store));
                        history_selection = history_replay::Selection::default();
                    }
                }
            } else if history_summary.is_none() && !escape {
                if shortcut(
                    is_key_pressed(KeyCode::F),
                    left_pressed,
                    history_mouse,
                    HISTORY_FILTER,
                ) {
                    if let Ok(store) = &history {
                        stats.cycle_filter();
                        history_selection = history_replay::Selection::default();
                        recent = Some(stats.load(store));
                    }
                }
                if shortcut(
                    is_key_pressed(KeyCode::G),
                    left_pressed,
                    history_mouse,
                    HISTORY_GAME,
                ) {
                    if let Ok(store) = &history {
                        stats.only_current = !stats.only_current;
                        history_selection = history_replay::Selection::default();
                        recent = Some(stats.load(store));
                    }
                }
                if let Some(Ok(wins)) = &recent {
                    let up = is_key_pressed(KeyCode::Up) || mouse_wheel().1 > 0.;
                    let down_key = is_key_pressed(KeyCode::Down) || mouse_wheel().1 < 0.;
                    let replay_action =
                        if is_key_pressed(KeyCode::PageUp) || is_key_pressed(KeyCode::PageDown) {
                            history_selection.page(wins.len(), is_key_pressed(KeyCode::PageDown));
                            None
                        } else if up || down_key {
                            history_selection.step(wins.len(), !up);
                            None
                        } else if let Some(index) = left_pressed
                            .then(|| {
                                history_replay::row_at(
                                    &wins[history_selection.start()..],
                                    history_mouse,
                                )
                                .map(|i| i + history_selection.start())
                            })
                            .flatten()
                        {
                            history_selection.select(index);
                            None
                        } else if shortcut(
                            is_key_pressed(KeyCode::Enter),
                            left_pressed,
                            history_mouse,
                            history_replay::BUTTON,
                        ) {
                            history_selection.request(wins).map(|(profile, seed)| {
                                (profile, seed, history_selection.replay_scoring(wins))
                            })
                        } else {
                            if left_pressed {
                                history_selection.cancel();
                            }
                            None
                        };
                    launch = replay_action;
                }
            }
            if let Some((profile, seed, replay_mode)) = launch {
                let next_mode = table.next_scoring();
                if let Some(mode) = replay_mode {
                    table.set_next_scoring(mode);
                }
                launch_deal(
                    &mut table,
                    &mut free,
                    &mut spider,
                    &mut pyramid,
                    profile,
                    seed,
                );
                table.set_next_scoring(next_mode);
                inherit_active_autoplay(
                    &mut table,
                    free.as_mut(),
                    pyramid.as_mut(),
                    spider.as_mut(),
                    session_auto,
                    true,
                );
                foundation_motion.clear();
                deal_motion.begin(reduced_motion);
                card_flight::with(|f| f.reset());
                confirm = None;
                victory = Victory::default();
                history_save_failed = false;
                next_auto = get_time() + 0.22;
                recent = None;
                history_summary = None;
                history_selection = history_replay::Selection::default();
            }
            if let Some(active) = &table.forty {
                render_generic(active, keys, confirm, look, deal_motion);
            } else if let Some(active) = &pyramid {
                render_pyramid(active, keys, confirm, look, deal_motion);
            } else if let Some(active) = &spider {
                render_spider(active, keys, confirm, false, look, deal_motion);
            } else if let Some(active) = &free {
                render_free(
                    active,
                    keys,
                    confirm,
                    false,
                    look,
                    deal_motion,
                    &Victory::default(),
                );
            } else {
                render(&table, keys, confirm, look, &victory, deal_motion);
            }
            if deal_input {
                if let Some(dialog) = &picker {
                    dialog.draw(deal_picker::next_title(
                        active_variant,
                        table.next_scoring(),
                    ));
                } else if let Some(message) = checkpoint_status {
                    checkpoint_message(message);
                }
            } else if let Some(loaded) = &recent {
                render_history(&stats, loaded, history_summary.as_ref(), &history_selection);
            }
            present().await;
            continue;
        }
        let request_hint = !pause
            && !victory_busy
            && !deal_motion.active()
            && (is_key_pressed(chrome::Tool::Hint.code())
                || left_pressed && chrome::Tool::Hint.rect().contains(mouse));
        if request_hint {
            table.stop_finish();
            if let Some(active) = &mut table.forty {
                active.stop_finish();
            }
        }
        let left_pressed = left_pressed && !request_hint && !clicks.repeats_move(get_time(), mouse);
        if let Some(active) = &mut table.forty {
            use KeyCode::*;
            for (index, key) in [F2, F3, F4].into_iter().enumerate() {
                if is_key_pressed(key) {
                    cycle_appearance(&mut look, index);
                }
            }
            let pressed = is_key_pressed;
            let undo = pressed(U)
                || ((is_key_down(LeftControl) || is_key_down(RightControl))
                    && pressed(chrome::Tool::Undo.code()));
            let was_holding = prev_held.is_some();
            let auto_toggle = !pause
                && !generic_auto_motion
                && !other_pointer_input
                && !raw_release
                && !was_holding
                && generic_down.is_none()
                && (shared_auto_key(pressed, keys_pressed.len(), raw_press || raw_hold)
                    || (keys_pressed.is_empty()
                        && left_pressed
                        && chrome::Tool::Auto.rect().contains(mouse)));
            let action = if auto_toggle {
                Some(Action::Auto)
            } else if redo_pressed() {
                Some(Action::Redo)
            } else if undo {
                Some(Action::Undo)
            } else if pressed(chrome::Tool::Replay.code()) {
                Some(Action::Restart)
            } else if pressed(chrome::Tool::New.code()) {
                Some(Action::New)
            } else {
                BTNS.iter()
                    .find(|(action, _, x, w)| {
                        left_pressed
                            && (*action != Action::Redo || active.can_redo())
                            && matches!(
                                action,
                                Action::Undo | Action::Redo | Action::Restart | Action::New
                            )
                            && button_rect(*x, *w).contains(mouse)
                    })
                    .map(|button| button.0)
            };
            // Any command or key ends a drag; the cards go back.
            if pressed(Escape) || action.is_some() || !keys_pressed.is_empty() {
                generic_down = None;
            }
            if pressed(Escape) {
                if confirm.take().is_none() {
                    active.cancel();
                }
            } else if let Some(action) = action {
                match action {
                    Action::Auto => host::TableCommand::Auto.apply(active),
                    Action::Undo => {
                        host::TableCommand::Undo.apply(active);
                        confirm = None;
                    }
                    Action::Redo => {
                        host::TableCommand::Redo.apply(active);
                        confirm = None;
                    }
                    _ if replacement_allowed(&active.game, action, confirm) => {
                        let seed = active
                            .game
                            .seed()
                            .wrapping_add(u64::from(action == Action::New));
                        let choice = active.autoplay_enabled();
                        **active = GenericTable::new(active.game.spec().id.as_str(), seed)
                            .expect("registered shared game");
                        active.inherit_autoplay(choice, true);
                        deal_motion.begin(reduced_motion);
                        // The opening motion starts at the source, not at an old layout.
                        card_flight::with(|f| f.reset());
                        confirm = None;
                        history_save_failed = false;
                    }
                    _ => confirm = Some(action),
                }
            } else if confirm.is_none() {
                let effect = shared_keys(
                    active,
                    pressed,
                    is_key_down(LeftShift) || is_key_down(RightShift),
                );
                if !effect.apply_focus_visibility(&mut keys) {
                    if right_allowed {
                        if generic_hit(active, mouse).is_some_and(|spot| {
                            active.quick_move_at(
                                spot,
                                look.right_foundation.unwrap_or(false),
                                look.right_tableau,
                            )
                        }) {
                            keys = false;
                        }
                    } else if left_pressed {
                        keys = false;
                        generic_down = generic_hit(active, mouse).map(|spot| (spot, mouse));
                    }
                }
                // Not chained to the press: a quick click can land both in one frame.
                if left_released {
                    if let (Some(_), Some(lifted)) = (generic_down, &prev_held) {
                        launch_held(lifted, mouse);
                    }
                    let click = generic_release_is_click(
                        active,
                        generic_down.map(|(_, origin)| origin),
                        mouse,
                        prev_held.is_some(),
                    );
                    match release(generic_down.take(), mouse, prev_held.as_ref(), |p| {
                        generic_hit(active, p)
                    }) {
                        // A drag given up over its own pile is not a click.
                        Some(Gesture::Activate(spot)) if click => {
                            shared_click(active, spot, mouse, &mut clicks, look);
                        }
                        Some(Gesture::Transfer(from, to)) if look.input != InputStyle::Click => {
                            active.transfer(from, to)
                        }
                        _ => {}
                    }
                }
            }
            if left_released {
                // A release swallowed by a command or Escape ends the press too.
                generic_down = None;
            }
            if look.input != InputStyle::Click && left_down && confirm.is_none() {
                held::set(drag_held(
                    prev_held,
                    generic_down.map(|(_, press)| press),
                    mouse,
                    |press| generic_down.and_then(|(spot, _)| generic_held(active, spot, press)),
                ));
            }
            active.set_forced_reveals(look.forced_reveals);
            active.advance_autoplay(
                get_time(),
                pause
                    || generic_auto_motion
                    || interrupted
                    || raw_hold
                    || raw_release
                    || left_pressed
                    || was_holding
                    || generic_down.is_some()
                    || deal_motion.active()
                    || request_hint
                    || confirm.is_some(),
            );
            session_auto = active.autoplay_enabled();
            if let Some(win) = active.observe_win() {
                cascade = victory::PileCascade::new(
                    &active.game,
                    Some(generic_layout(active)),
                    reduced_motion,
                );
                history_save_failed = !save_win(&history, win, reduced_motion);
                unrecorded_win |= history_save_failed;
            }
            card_flight::with(|f| {
                f.set_back(look.back);
                f.begin(
                    get_time(),
                    !(reduced_motion || cascade.active() || deal_motion.active()),
                );
            });
            render_generic(active, keys, confirm, look, deal_motion);
            draw_flights(look.face);
            if history_save_failed {
                checkpoint_message(
                    "You won! Could not save local history. Your deal is unchanged.",
                );
            }
            if let Some(status) = checkpoint_status {
                checkpoint_message(status);
            }
            hints.render(
                request_hint,
                &active.game,
                Some(generic_layout(active)),
                None,
            );
            present().await;
            continue;
        }
        if let Some(active) = &mut pyramid {
            use KeyCode::*;
            for (index, key) in [F2, F3, F4].into_iter().enumerate() {
                if is_key_pressed(key) {
                    cycle_appearance(&mut look, index);
                }
            }
            let pressed = is_key_pressed;
            let undo = pressed(U)
                || ((is_key_down(LeftControl) || is_key_down(RightControl))
                    && pressed(chrome::Tool::Undo.code()));
            let clicked_action = || {
                BTNS.iter()
                    .find(|(action, _, x, w)| {
                        left_pressed
                            && (*action != Action::Redo || active.can_redo())
                            && matches!(
                                action,
                                Action::Undo | Action::Redo | Action::Restart | Action::New
                            )
                            && button_rect(*x, *w).contains(mouse)
                    })
                    .map(|button| button.0)
            };
            let auto_toggle = !pause
                && !generic_auto_motion
                && !other_pointer_input
                && !raw_release
                && prev_held.is_none()
                && ((keys_pressed.len() == 1
                    && pressed(chrome::Tool::Auto.code())
                    && !raw_press
                    && !raw_hold)
                    || (keys_pressed.is_empty()
                        && left_pressed
                        && chrome::Tool::Auto.rect().contains(mouse)));
            let action = if auto_toggle {
                Some(Action::Auto)
            } else if redo_pressed() {
                Some(Action::Redo)
            } else if undo {
                Some(Action::Undo)
            } else if pressed(chrome::Tool::Replay.code()) {
                Some(Action::Restart)
            } else if pressed(chrome::Tool::New.code()) {
                Some(Action::New)
            } else {
                clicked_action()
            };
            if pressed(Escape) {
                confirm = None;
                active.cancel();
            } else if let Some(action) = action {
                if action == Action::Auto {
                    active.toggle_autoplay();
                } else if action == Action::Redo {
                    active.redo();
                    confirm = None;
                } else if action == Action::Undo {
                    active.undo();
                    confirm = None;
                } else if replacement_allowed(active.game().rules(), action, confirm) {
                    native_redeal(
                        active,
                        action,
                        PyramidTable::replay,
                        PyramidTable::new_deal,
                        &mut deal_motion,
                        reduced_motion,
                    );
                    confirm = None;
                    history_save_failed = false;
                } else {
                    confirm = Some(action);
                }
            } else if confirm.is_none() {
                if pressed(Tab) || pressed(Left) || pressed(Right) {
                    keys = true;
                    active.step(
                        if pressed(Left)
                            || (pressed(Tab) && (is_key_down(LeftShift) || is_key_down(RightShift)))
                        {
                            -1
                        } else {
                            1
                        },
                    );
                } else if pressed(Up) || pressed(Down) {
                    keys = true;
                    active.vertical(pressed(Down) && !pressed(Up));
                } else if pressed(D) {
                    active.activate(PyramidSpot::Stock);
                } else if pressed(Enter) || pressed(Space) {
                    keys = true;
                    if let Some(spot) = active.focus() {
                        active.activate(spot);
                    }
                } else if left_pressed {
                    keys = false;
                    if let Some(spot) = pyramid_board::hit(&active.game().view(), mouse) {
                        pyramid_click(active, spot, look, &mut clicks);
                    }
                }
            }
            active.advance_autoplay(
                get_time(),
                pause
                    || generic_auto_motion
                    || interrupted
                    || raw_hold
                    || raw_release
                    || left_pressed
                    || prev_held.is_some()
                    || request_hint
                    || confirm.is_some(),
            );
            session_auto = active.autoplay_enabled();
            if let Some(win) = active.observe_win() {
                cascade = victory::PileCascade::new(active.game().rules(), None, reduced_motion);
                history_save_failed = !save_win(&history, win, reduced_motion);
                unrecorded_win |= history_save_failed;
            }
            render_pyramid(active, keys, confirm, look, deal_motion);
            if history_save_failed && active.game().outcome() == solgame_core::pyramid::Outcome::Won
            {
                checkpoint_message(
                    "You won! Could not save local history. Your deal is unchanged.",
                );
            }
            if let Some(status) = checkpoint_status {
                checkpoint_message(status);
            }
            hints.render(request_hint, active.game().rules(), None, None);
            present().await;
            continue;
        }
        let mode_key = is_key_pressed(chrome::Tool::Change.code())
            || (left_pressed && MODE_RECT.contains(mouse));
        if recent.is_none() && !is_key_pressed(KeyCode::Escape) && mode_key && !free_celebrating {
            confirm = None;
            down = None;
            free_down = None;
            spider_down = None;
            generic_down = None;
            if switching || !look.confirm_abandon {
                foundation_motion.clear();
                if let Some(previous) = spider.take() {
                    table = Table::classic(
                        previous.game.seed().wrapping_add(1),
                        table.game.draw_profile(),
                        look.scoring,
                    );
                } else if let Some(previous) = free.take() {
                    spider = Some(SpiderTable::new(previous.game.seed().wrapping_add(1)));
                } else {
                    free = Some(FreeTable::new(table.game.seed().wrapping_add(1)));
                }
                inherit_active_autoplay(
                    &mut table,
                    free.as_mut(),
                    pyramid.as_mut(),
                    spider.as_mut(),
                    session_auto,
                    true,
                );
                victory = Victory::default();
                history_save_failed = false;
                switching = false;
                next_auto = get_time() + 0.22;
                deal_motion.begin(reduced_motion);
                card_flight::with(|f| f.reset());
                present().await;
                continue;
            }
            switching = true;
        }
        if switching {
            if is_key_pressed(KeyCode::Escape) {
                switching = false;
            }
            if let Some(spider) = &spider {
                render_spider(
                    spider,
                    keys,
                    confirm,
                    switching,
                    look,
                    DealMotion::default(),
                );
            } else if let Some(free) = &free {
                render_free(
                    free,
                    keys,
                    confirm,
                    switching,
                    look,
                    DealMotion::default(),
                    &Victory::default(),
                );
            } else {
                render(&table, keys, confirm, look, &victory, DealMotion::default());
                if switching {
                    chrome::message("Start a new FreeCell deal? Press F9 again or Esc to cancel.");
                }
            }
            present().await;
            continue;
        }
        if let Some(free) = &mut free {
            use KeyCode::*;
            let before_move = free.progress();
            let was_won = free.game.is_won();
            free.set_supermove_speed(if reduced_motion || deal_motion.active() {
                0.
            } else {
                motion_speed::scale()
            });
            for (index, key) in [F2, F3, F4].into_iter().enumerate() {
                if is_key_pressed(key) {
                    cycle_appearance(&mut look, index);
                }
            }
            let pressed = is_key_pressed;
            let undo = pressed(U)
                || ((is_key_down(LeftControl) || is_key_down(RightControl))
                    && pressed(chrome::Tool::Undo.code()));
            let action = if redo_pressed() {
                Some(Action::Redo)
            } else if undo {
                Some(Action::Undo)
            } else if pressed(chrome::Tool::Replay.code()) {
                Some(Action::Restart)
            } else if pressed(chrome::Tool::New.code()) {
                Some(Action::New)
            } else {
                None
            };
            if pressed(Escape) {
                confirm = None;
                free.cancel();
                free_down = None;
            } else if let Some(action) = action {
                if free_command(free, action, &mut confirm) {
                    history_save_failed = false;
                    deal_motion.begin(reduced_motion);
                    card_flight::with(|f| f.reset());
                }
                free_down = None;
            } else if free_celebrating {
                free_down = None;
            } else if free_autoplay_toggle {
                keys = pressed(chrome::Tool::Auto.code());
                free_down = None;
                free.toggle_autoplay(get_time());
            } else if right_allowed {
                if quick_freecell(free, mouse, look) {
                    keys = false;
                }
            } else if left_pressed {
                keys = false;
                if let Some((action, _, _, _)) = BTNS.iter().find(|(a, _, x, w)| {
                    !matches!(a, Action::Auto | Action::Finish)
                        && button_rect(*x, *w).contains(mouse)
                }) {
                    if free_command(free, *action, &mut confirm) {
                        history_save_failed = false;
                        deal_motion.begin(reduced_motion);
                        card_flight::with(|f| f.reset());
                    }
                } else if confirm.is_none() {
                    free_down = free_hit(free, mouse).map(|spot| (spot, mouse));
                }
            } else if confirm.is_none() {
                if pressed(Q) {
                    keys = true;
                    free_down = None;
                    free.quick_move();
                } else if let Some(nav) =
                    navigation(pressed, is_key_down(LeftShift) || is_key_down(RightShift))
                {
                    keys = true;
                    free_down = None;
                    match nav {
                        Navigation::Pile(d) => free.step(d as isize),
                        Navigation::Depth(d) => free.depth(d as isize),
                        Navigation::Activate => free.activate(free.focus),
                    }
                }
            }
            if left_released && confirm.is_none() && !free_celebrating {
                if let (Some(_), Some(lifted)) = (free_down, &prev_held) {
                    launch_held(lifted, mouse);
                }
                match release(free_down.take(), mouse, prev_held.as_ref(), |p| {
                    free_hit(free, p)
                }) {
                    Some(Gesture::Activate(source)) => {
                        let exact = free_hit(free, mouse) == Some(source);
                        free_click(free, source, exact, &mut clicks, look);
                    }
                    Some(Gesture::Transfer(source, target)) if look.input != InputStyle::Click => {
                        free.transfer(source, target)
                    }
                    _ => {}
                }
            }
            if look.input != InputStyle::Click && left_down && confirm.is_none() {
                held::set(drag_held(
                    prev_held,
                    free_down.map(|(_, press)| press),
                    mouse,
                    |press| free_down.and_then(|(spot, _)| free_held(free, spot, press)),
                ));
            }
            if look.auto_move
                && session_auto
                && free.progress().attempt == before_move.attempt
                && free.progress().moves > before_move.moves
                && !free.game.is_won()
            {
                free.inherit_autoplay(true, true);
            }
            if !interrupted
                && !left_down
                && !left_released
                && confirm.is_none()
                && !deal_motion.active()
            {
                free.tick_autoplay(get_time());
            }
            session_auto = free.autoplay_enabled();
            if let Some(win) = free.observe_win() {
                history_save_failed = !save_win(&history, win, reduced_motion);
                unrecorded_win |= history_save_failed;
            }
            free_victory.select(Some(free.attempt_state().0));
            if !free.game.is_won() {
                free_victory.update(was_won, false, false, reduced_motion, 0.0);
            }
            let staged = free.supermove_frame().is_some();
            let gliding = !(reduced_motion
                || deal_motion.active()
                || free_victory.cascade.active()
                || staged);
            card_flight::with(|f| {
                if staged {
                    // Discard the usual slab glide, including any drag release.
                    f.reset();
                }
                f.set_back(look.back);
                f.begin(get_time(), gliding);
            });
            render_free(
                free,
                keys,
                confirm,
                false,
                look,
                deal_motion,
                &free_victory.cascade,
            );
            {
                let _card_art = shared_card_art::for_freecell();
                draw_flights(look.face);
            }
            let flights_active = card_flight::with(|f| f.active());
            free_victory.update(
                was_won,
                free.game.is_won(),
                flights_active,
                reduced_motion,
                get_frame_time(),
            );
            if history_save_failed && free.game.is_won() {
                checkpoint_message(
                    "You won! Could not save local history. Your deal is unchanged.",
                );
            }
            if let Some(status) = checkpoint_status {
                checkpoint_message(status);
            }
            if staged {
                hints.clear();
            } else {
                hints.render(request_hint, free.game.rules(), Some(free.layout()), None);
            }
            present().await;
            continue;
        }
        if let Some(spider) = &mut spider {
            use KeyCode::*;
            for (index, key) in [F2, F3, F4].into_iter().enumerate() {
                if is_key_pressed(key) {
                    cycle_appearance(&mut look, index);
                }
            }
            let pressed = is_key_pressed;
            let undo = pressed(U)
                || ((is_key_down(LeftControl) || is_key_down(RightControl))
                    && pressed(chrome::Tool::Undo.code()));
            let was_holding = prev_held.is_some();
            let auto_toggle = !pause
                && !generic_auto_motion
                && !other_pointer_input
                && !raw_release
                && !was_holding
                && spider_down.is_none()
                && ((keys_pressed.len() == 1
                    && pressed(chrome::Tool::Auto.code())
                    && !raw_press
                    && !raw_hold)
                    || (keys_pressed.is_empty()
                        && left_pressed
                        && chrome::Tool::Auto.rect().contains(mouse)));
            let action = if auto_toggle {
                Some(Action::Auto)
            } else if redo_pressed() {
                Some(Action::Redo)
            } else if undo {
                Some(Action::Undo)
            } else if pressed(chrome::Tool::Replay.code()) {
                Some(Action::Restart)
            } else if pressed(chrome::Tool::New.code()) {
                Some(Action::New)
            } else {
                None
            };
            if pressed(Escape) {
                confirm = None;
                spider.cancel();
                spider_down = None;
            } else if let Some(action) = action {
                if action == Action::Auto {
                    spider.toggle_autoplay();
                } else if action == Action::Redo {
                    spider_redo(spider, &mut confirm, &mut deal_motion, reduced_motion);
                } else if spider_command(spider, action, &mut confirm) {
                    history_save_failed = false;
                    deal_motion.begin(reduced_motion);
                    card_flight::with(|f| f.reset());
                }
                spider_down = None;
            } else if left_pressed {
                keys = false;
                spider_down = None;
                if let Some((action, _, _, _)) = BTNS.iter().find(|(a, _, x, w)| {
                    !matches!(a, Action::Auto | Action::Finish)
                        && button_rect(*x, *w).contains(mouse)
                }) {
                    if *action == Action::Redo {
                        spider_redo(spider, &mut confirm, &mut deal_motion, reduced_motion);
                    } else if spider_command(spider, *action, &mut confirm) {
                        history_save_failed = false;
                        deal_motion.begin(reduced_motion);
                        card_flight::with(|f| f.reset());
                    }
                } else if confirm.is_none() {
                    spider_down = spider_hit(spider, mouse).map(|spot| (spot, mouse));
                }
            } else if confirm.is_none() {
                if let Some(nav) =
                    navigation(pressed, is_key_down(LeftShift) || is_key_down(RightShift))
                {
                    keys = true;
                    spider_down = None;
                    match nav {
                        Navigation::Pile(d) => spider.step(d),
                        Navigation::Depth(d) => spider.depth(d),
                        Navigation::Activate => {
                            spider_activate(spider, spider.focus, &mut deal_motion, reduced_motion)
                        }
                    }
                }
            }
            // A fast click can deliver both edges in one frame. Commands
            // above discard the press, so only a board gesture can finish.
            if left_released && confirm.is_none() {
                match release(spider_down.take(), mouse, prev_held.as_ref(), |p| {
                    spider_hit(spider, p)
                }) {
                    Some(Gesture::Activate(source)) => {
                        spider_click(
                            spider,
                            source,
                            mouse,
                            look,
                            &mut clicks,
                            &mut deal_motion,
                            reduced_motion,
                        );
                    }
                    Some(Gesture::Transfer(source, target)) if look.input != InputStyle::Click => {
                        spider.transfer(source, target)
                    }
                    _ => {}
                }
            }
            if look.input != InputStyle::Click && left_down && confirm.is_none() {
                held::set(drag_held(
                    prev_held,
                    spider_down.map(|(_, press)| press),
                    mouse,
                    |press| spider_down.and_then(|(spot, _)| spider_held(spider, spot, press)),
                ));
            }
            spider.advance_autoplay(
                get_time(),
                pause
                    || generic_auto_motion
                    || interrupted
                    || raw_hold
                    || raw_release
                    || left_pressed
                    || was_holding
                    || spider_down.is_some()
                    || request_hint
                    || confirm.is_some()
                    || run_clear::active(),
            );
            session_auto = spider.autoplay_enabled();
            if let Some(win) = spider.observe_win() {
                cascade = victory::PileCascade::new(
                    spider.game.rules(),
                    Some(spider.layout()),
                    reduced_motion,
                );
                history_save_failed = !save_win(&history, win, reduced_motion);
                unrecorded_win |= history_save_failed;
            }
            let gliding = !(reduced_motion || deal_motion.active());
            run_clear::allow(gliding);
            card_flight::with(|f| {
                f.set_back(look.back);
                f.begin(get_time(), gliding);
            });
            render_spider(spider, keys, confirm, false, look, deal_motion);
            card_flight::with(|f| f.finish());
            if history_save_failed && spider.game.is_won() {
                checkpoint_message(
                    "You won! Could not save local history. Your deal is unchanged.",
                );
            }
            if let Some(status) = checkpoint_status {
                checkpoint_message(status);
            }
            hints.render(
                request_hint,
                spider.game.rules(),
                Some(spider.layout()),
                None,
            );
            present().await;
            continue;
        }
        for (index, key) in [KeyCode::F2, KeyCode::F3, KeyCode::F4]
            .into_iter()
            .enumerate()
        {
            if is_key_pressed(key) {
                cycle_appearance(&mut look, index);
            }
        }
        let before_move = table.progress();
        let before_foundations = FoundationMotion::lengths(&table.game);
        let mut suppress_foundation_motion = false;
        let skip = is_key_pressed(KeyCode::Escape);
        let celebration_active = victory.active();
        if celebration_active {
            down = None;
        }
        let mut key_effect = PlayKeyEffect::Unhandled;
        let change_draw = matches!(table.game.layout(), KlondikeLayout::Classic)
            && is_key_pressed(chrome::Tool::Draw.code());
        if skip {
            table.autoplay = false;
            table.cancel();
            confirm = None;
            down = None;
            key_effect = PlayKeyEffect::ShowFocus;
        } else if redo_pressed() {
            command(&mut table, Action::Redo, &mut confirm);
            key_effect = PlayKeyEffect::ShowFocus;
        } else if is_key_pressed(KeyCode::U)
            || ((is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
                && is_key_pressed(chrome::Tool::Undo.code()))
        {
            command(&mut table, Action::Undo, &mut confirm);
            suppress_foundation_motion = true;
            key_effect = PlayKeyEffect::ShowFocus;
        } else if is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::N) || (change_draw) {
            if command(
                &mut table,
                if is_key_pressed(KeyCode::R) {
                    Action::Restart
                } else if change_draw {
                    Action::Rules
                } else {
                    Action::New
                },
                &mut confirm,
            ) {
                next_auto = get_time() + 0.22;
                deal_motion.begin(reduced_motion);
                card_flight::with(|f| f.reset());
                suppress_foundation_motion = true;
            }
            key_effect = PlayKeyEffect::ShowFocus;
        } else if table.accepts_moves() && board_enabled(confirm, celebration_active) {
            key_effect = play_keys(
                &mut table,
                is_key_pressed,
                is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
            );
        }
        let keyboard_handled = key_effect.apply_focus_visibility(&mut keys);
        if keyboard_handled {
            down = None;
        }
        if !keyboard_handled && right_allowed && quick_klondike(&mut table, mouse, look) {
            keys = false;
        }
        if !keyboard_handled && left_pressed {
            keys = false;
            if let Some((a, _, _, _)) = BTNS
                .iter()
                .chain(
                    (matches!(table.game.layout(), KlondikeLayout::Classic))
                        .then_some(&RULES_BUTTON),
                )
                .find(|(_, _, x, w)| button_rect(*x, *w).contains(mouse))
            {
                if board_enabled(confirm, celebration_active)
                    || !matches!(a, Action::Auto | Action::Finish)
                {
                    if command(&mut table, *a, &mut confirm) {
                        next_auto = get_time() + 0.22;
                        deal_motion.begin(reduced_motion);
                        card_flight::with(|f| f.reset());
                        suppress_foundation_motion = true;
                    }
                    suppress_foundation_motion |= *a == Action::Undo;
                }
                down = None;
            } else if table.accepts_moves() && board_enabled(confirm, celebration_active) {
                table.stop_finish();
                down = hit(&table, mouse).map(|s| (s, mouse));
            }
        }
        if !keyboard_handled && board_enabled(confirm, celebration_active) && left_released {
            if let (Some(_), Some(lifted)) = (down, &prev_held) {
                launch_held(lifted, mouse);
            }
            match release(down.take(), mouse, prev_held.as_ref(), |p| hit(&table, p)) {
                Some(Gesture::Activate(source)) => {
                    let exact = hit(&table, mouse) == Some(source);
                    klondike_click(&mut table, source, exact, &mut clicks, look);
                }
                Some(Gesture::Transfer(source, target))
                    if look.input != InputStyle::Click
                        && source != Spot::Stock
                        && target != Spot::Stock =>
                {
                    table.drag_transfer(source, target);
                }
                _ => {}
            }
        }
        if look.input != InputStyle::Click
            && left_down
            && !keyboard_handled
            && board_enabled(confirm, celebration_active)
        {
            held::set(drag_held(
                prev_held,
                down.map(|(_, press)| press),
                mouse,
                |press| down.and_then(|(spot, _)| klondike_held(&table, spot, press)),
            ));
        }
        if look.auto_move
            && session_auto
            && before_move.attempt == table.progress().attempt
            && table.progress().moves > before_move.moves
            && !table.is_finishing()
        {
            table.inherit_autoplay(true, true);
        }
        let now = get_time();
        tick_klondike_automation(
            &mut table,
            &mut next_auto,
            now,
            menu.pauses_auto
                || right_input
                || keyboard_handled
                || get_last_key_pressed().is_some()
                || left_down
                || left_released
                || !board_enabled(confirm, celebration_active)
                || deal_motion.active(),
        );
        session_auto = table.autoplay_enabled();
        if let Some(win) = table.observe_win() {
            history_save_failed = !save_win(&history, win, reduced_motion);
            unrecorded_win |= history_save_failed;
        }
        victory.update(table.game.is_won(), reduced_motion, skip, get_frame_time());
        let gliding = !(reduced_motion || victory.active() || deal_motion.active());
        card_flight::with(|f| {
            f.set_back(look.back);
            f.begin(get_time(), gliding);
        });
        render(&table, keys, confirm, look, &victory, deal_motion);
        draw_flights(look.face);
        if suppress_foundation_motion || reduced_motion || victory.active() {
            foundation_motion.clear();
        } else {
            foundation_motion.observe(
                before_foundations,
                FoundationMotion::lengths(&table.game),
                now,
            );
            if confirm.is_none() {
                draw_foundation_motion(&foundation_motion, now);
            }
        }

        if let Some(status) = checkpoint_status {
            checkpoint_message(status);
        }
        if history_save_failed && table.game.is_won() && confirm.is_none() && !victory.active() {
            chrome::message("You won! Could not save local history. Your deal is unchanged.");
        }
        hints.render(
            request_hint,
            table.game.rules(),
            Some(LAYOUT),
            Some(waste_top(&table.game)),
        );
        present().await;
    }
    if view_options::current().autosave {
        let rules = live_rules(&table, &free, &spider, &pyramid);
        if rules.outcome() == GenericOutcome::Playing
            && active_attempt_state(&table, &free, &spider, &pyramid)
                .1
                .is_some()
        {
            let result = current_save(&table, &free, &spider, &pyramid).and_then(|save| {
                let store = Store::for_game(save.deal.game.as_str()).map_err(|e| e.to_string())?;
                autosave::keep(&store, &save)?;
                autosave::remember(&save).map_err(|e| e.to_string())
            });
            if let Err(e) = result {
                eprintln!("Could not save on exit: {e}");
                if let Err(error) = autosave::retire_readable_last() {
                    eprintln!("Could not retire the previous startup record: {error}");
                }
            }
        } else if let Err(e) = autosave::retire_readable_last() {
            eprintln!("Could not retire the previous startup record: {e}");
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn free_supermove_paint_uses_real_slot_and_fan_endpoints() {
        let mut table = FreeTable::new(7);
        let spot = |t: &FreeTable, column: usize, depth: usize| {
            FreeSpot(Zone::Column(column), t.game.columns()[column].len() - depth)
        };
        table.transfer(spot(&table, 3, 1), spot(&table, 2, 1));
        table.transfer(spot(&table, 0, 1), spot(&table, 2, 1));
        table.set_supermove_speed(1.);
        table.transfer(spot(&table, 2, 3), spot(&table, 4, 1));

        let mut stage = table.supermove_frame().unwrap();
        let layout = table.layout();
        let target = GenericBoard::new(stage.after, layout);
        let source = GenericBoard::new(stage.before, layout);
        let cells = stage.before.spec().zones_of(ZoneRole::Cell);
        assert_eq!(stage.to, cells[0]);
        assert_eq!(
            free_supermove_rect(&stage, layout),
            source.card_rects(stage.before, stage.from).last().copied()
        );
        stage.phase = 1.;
        assert_eq!(free_supermove_rect(&stage, layout), target.slot(cells[0]));

        table.advance_supermove(0.2002, false);
        let mut stage = table.supermove_frame().unwrap();
        let columns = stage.before.spec().zones_of(ZoneRole::Tableau);
        assert_eq!(stage.to, columns[4]);
        stage.phase = 1.;
        let target = GenericBoard::new(stage.after, layout);
        let rects = target.card_rects(stage.after, stage.to);
        assert!(rects.last().unwrap().y > rects[0].y);
        assert_eq!(free_supermove_rect(&stage, layout), rects.last().copied());
    }

    use super::*;

    #[test]
    fn freecell_reaches_victory_through_controller_and_waits_for_last_flight() {
        use solgame_core::freecell::Profile;
        let mut table = FreeTable::with_profile(3, Profile::Seahaven);
        let mut animation = FreeVictory::default();
        animation.select(Some(table.attempt_state().0));
        let steps: Vec<_> = include_str!("../../solgame-core/tests/fixtures/seahaven-seed-3.moves")
            .split_whitespace()
            .collect();
        let spot = |n: usize, table: &FreeTable| match n {
            0..=9 => FreeSpot(
                Zone::Column(n),
                table.game.columns()[n].len().saturating_sub(1),
            ),
            10..=13 => FreeSpot(Zone::Cell(n - 10), 0),
            14..=17 => FreeSpot(Zone::Foundation(Suit::ALL[n - 14]), 0),
            _ => panic!("bad fixture pile"),
        };
        let mut final_move = None;
        for (i, step) in steps.iter().enumerate() {
            let (src, dst) = step.split_once(':').unwrap();
            let from = spot(src.parse().unwrap(), &table);
            let to = spot(dst.parse().unwrap(), &table);
            let was_won = table.game.is_won();
            table.transfer(from, to);
            animation.update(was_won, table.game.is_won(), true, false, 1.0 / 60.0);
            assert!(!animation.cascade.active());
            if i + 1 == steps.len() {
                final_move = Some((from, to));
            } else {
                assert!(!animation.busy());
            }
        }
        assert!(table.game.is_won() && animation.busy());
        let won_history = table.observe_win().unwrap();
        animation.update(true, true, false, false, 1.0 / 60.0);
        assert!(animation.cascade.active());
        animation.update(true, true, false, false, 0.16);
        let card = animation.cascade.cards().next().unwrap();
        let actual = table
            .layout()
            .slot(Zone::Foundation(Suit::ALL[card.foundation]))
            .unwrap();
        let rendered = free_victory_rect(table.layout(), &card);
        assert_eq!((rendered.w, rendered.h), (actual.w, actual.h));
        assert_eq!(rendered.x, actual.x + card.dx * actual.w);
        assert_eq!(rendered.y, actual.y + card.dy * actual.h);
        animation.dismiss();
        animation.update(true, true, false, false, 0.2);
        assert!(!animation.busy());
        assert!(table.observe_win().is_none());

        // Undo is still atomic; moving the last card again can celebrate, but
        // does not record a duplicate win for this attempt.
        table.undo();
        animation.update(true, false, false, false, 0.0);
        assert!(table.can_redo());
        free_command(&mut table, Action::Redo, &mut None);
        assert!(table.game.is_won());
        assert!(table.observe_win().is_none());
        table.undo();
        let (from, to) = final_move.unwrap();
        table.transfer(from, to);
        assert!(table.game.is_won());
        animation.update(false, true, false, true, 0.0);
        animation.update(true, true, false, false, 0.2);
        assert!(!animation.busy());
        assert!(table.observe_win().is_none());
        assert_eq!(table.attempt_state().0, won_history.attempt);

        let mut restored_animation = FreeVictory::default();
        restored_animation.update(true, true, false, false, 0.0);
        assert!(!restored_animation.busy());
    }

    #[test]
    fn spider_stock_row_uses_authoritative_cards_and_shared_endpoints() {
        use solgame_app::spider_game::SpiderProfile as Profile;
        use solgame_core::spider::{Action as Move, COLUMN_COUNT};

        for profile in [Profile::OneSuit, Profile::TwoSuit] {
            let mut spider = SpiderTable::with_profile(42, profile);
            let mut expected = spider.game.clone();
            expected.apply(Move::DealRow).unwrap();
            let mut motion = DealMotion::default();
            spider_activate(&mut spider, SpiderSpot(Zone::Stock, 0), &mut motion, false);
            assert!(motion.is_spider_stock_row());
            assert_eq!(spider.game.columns(), expected.columns());
            assert_eq!(spider.game.stock_len(), 40);

            let deck = spider_stock_rect(&spider);
            let mut projected = Vec::new();
            for col in 0..COLUMN_COUNT {
                let target = *spider.layout().column(&spider.game, col).last().unwrap();
                assert_ne!(deck, target);
                let tail = *spider.game.columns()[col].last().unwrap();
                assert!(tail.face_up);
                assert_eq!(
                    motion.place(deck, col, COLUMN_COUNT, target),
                    Dealt::Waiting
                );
                projected.push((target, tail));
            }
            motion.advance(0.005, false);
            assert!(!paint_dealt(
                motion,
                deck,
                (0, COLUMN_COUNT),
                projected[0].0,
                spider_table::card_face(projected[0].1),
                projected[0].1.face_up,
            ));
            assert!(!paint_dealt(
                motion,
                deck,
                (1, COLUMN_COUNT),
                projected[1].0,
                spider_table::card_face(projected[1].1),
                projected[1].1.face_up,
            ));
            let flights = DEALING.with(|d| std::mem::take(&mut *d.borrow_mut()));
            assert_eq!(flights.len(), 1);
            let (origin, face) = flights[0];
            assert!((origin.x - deck.x).abs() < 5.);
            assert_eq!(face, Some(spider_table::card_face(projected[0].1)));

            for _ in 0..30 {
                motion.advance(0.05, false);
            }
            assert!(!motion.is_spider_stock_row());
            for (col, (target, _)) in projected.into_iter().enumerate() {
                assert_eq!(motion.place(deck, col, COLUMN_COUNT, target), Dealt::Landed);
            }
        }
    }

    #[test]
    fn spider_stock_invalid_reduced_undo_and_resume_do_not_start_animation() {
        let mut spider = SpiderTable::new(42);
        let mut motion = DealMotion::default();
        for _ in 0..5 {
            spider_activate(&mut spider, SpiderSpot(Zone::Stock, 0), &mut motion, true);
            assert!(!motion.active());
        }
        let checkpoint = spider.checkpoint().unwrap();
        let mut resumed = SpiderTable::from_checkpoint(checkpoint, spider.game.clone()).unwrap();
        spider_activate(&mut resumed, SpiderSpot(Zone::Stock, 0), &mut motion, false);
        assert_eq!(resumed.game.stock_len(), 0);
        assert!(!motion.active());
        assert!(!spider_command(&mut resumed, Action::Undo, &mut None));
        assert_eq!(resumed.game.stock_len(), 10);
        assert!(!motion.active());
    }

    #[test]
    fn pyramid_opening_uses_every_triangular_index_with_the_real_stock_origin() {
        let tiles: Vec<_> = pyramid_board::pyramid_rects().collect();
        assert_eq!(tiles.len(), solgame_core::pyramid::CELLS);
        for (index, (position, _)) in tiles.iter().enumerate() {
            assert_eq!(position.index(), index);
        }
        let mut motion = DealMotion::default();
        motion.begin(false);
        motion.advance(0.005, false);
        let stock = pyramid_board::stock_rect();
        let apex = tiles[0].1;
        let Dealt::Flying(rect) = motion.place(stock, 0, tiles.len(), apex) else {
            panic!("first flight should target the apex");
        };
        assert!(rect.x > stock.x && rect.x < apex.x);
        assert_eq!(
            motion.place(stock, 1, tiles.len(), tiles[1].1),
            Dealt::Waiting
        );
    }

    #[test]
    fn native_new_replay_and_reduced_motion_preserve_seeded_boards() {
        let mut motion = DealMotion::default();
        let mut pyramid = PyramidTable::new(42);
        let pyramid_opening = PyramidTable::new(42);
        native_redeal(
            &mut pyramid,
            Action::Restart,
            PyramidTable::replay,
            PyramidTable::new_deal,
            &mut motion,
            false,
        );
        assert!(motion.active());
        assert_eq!(pyramid.game().view(), pyramid_opening.game().view());
        native_redeal(
            &mut pyramid,
            Action::New,
            PyramidTable::replay,
            PyramidTable::new_deal,
            &mut motion,
            true,
        );
        assert_eq!(pyramid.game().seed(), 43);
        assert!(!motion.active());
    }

    #[test]
    fn pyramid_pile_labels_have_room_below_each_slot() {
        let stock = pyramid_board::stock_rect();
        let waste = pyramid_board::waste_rect();
        assert!(stock.right() < waste.left());
        let (name_y, count_y) = pyramid_pile_label_baselines(stock);
        assert_eq!(pyramid_pile_label_baselines(waste), (name_y, count_y));
        assert!(name_y - PYRAMID_PILE_NAME_SIZE > stock.bottom());
        assert!(count_y - PYRAMID_PILE_COUNT_SIZE > name_y);
        assert!(pyramid_board::pyramid_rects().all(|(_, card)| card.left() > waste.right()));
    }

    #[test]
    fn foundation_pulse_uses_committed_quick_move_and_autoplay_results() {
        for key in [KeyCode::Q, KeyCode::F7] {
            let mut table = Table::new(5);
            let mut pulse = FoundationMotion::default();
            let before = FoundationMotion::lengths(&table.game);
            if key == KeyCode::Q {
                table.activate(Spot::Column(2, 2)); // Exposed heart ace.
            }
            assert_eq!(
                play_keys(&mut table, |pressed| pressed == key, false),
                PlayKeyEffect::ShowFocus
            );
            if key == KeyCode::F7 {
                pulse.observe(before, FoundationMotion::lengths(&table.game), 1.0);
                assert_eq!(pulse.active(1.0).count(), 0); // Toggle alone is not a placement.
                table.tick_autoplay();
            }
            pulse.observe(before, FoundationMotion::lengths(&table.game), 1.1);
            let after = table.game.clone();
            assert_eq!(pulse.active(1.1).count(), 1);
            assert_eq!(after, table.game);
            table.undo();
            pulse.clear();
            assert_eq!(pulse.active(1.1).count(), 0);
            assert_eq!(before, FoundationMotion::lengths(&table.game));
        }
    }

    #[test]
    fn rules_require_confirmation_and_replay_keeps_profile() {
        let mut table = Table::new(42);
        let mut confirm = None;
        table.activate(Spot::Stock);
        let original = table.game.clone();
        command(&mut table, Action::Rules, &mut confirm);
        assert!(confirm == Some(Action::Rules));
        assert_eq!(table.game, original);
        command(&mut table, Action::Rules, &mut confirm);
        assert!(confirm.is_none());
        assert_eq!(table.game.draw_profile(), DrawProfile::Three);
        assert_eq!(table.history_deal().variant, Variant::KlondikeDrawThree);
        assert_eq!(table.history_deal().seed, table.game.seed());
        assert_eq!(table.game.seed(), 43);
        table.activate(Spot::Stock);
        assert_eq!(table.game.waste().len(), 3);
        command(&mut table, Action::Restart, &mut confirm);
        command(&mut table, Action::Restart, &mut confirm);
        assert_eq!(table.game.draw_profile(), DrawProfile::Three);
        assert_eq!(table.history_deal().variant, Variant::KlondikeDrawThree);
        assert_eq!(table.history_deal().seed, table.game.seed());
        assert_eq!(table.game.seed(), 43);
        assert!(table.game.waste().is_empty());
    }

    #[test]
    fn only_waste_top_is_interactive() {
        let mut table = Table::with_draw_profile(42, DrawProfile::Three);
        table.activate(Spot::Stock);
        table.activate(Spot::Stock);
        assert_eq!(table.game.waste().len(), 6);
        assert_eq!(waste_count(&table.game), 3);
        for i in [0, 1] {
            let r = waste_rect(&table.game, i);
            assert_eq!(hit(&table, vec2(r.x + 10., r.y + 10.)), None);
        }
        let r = waste_top(&table.game);
        assert_eq!(hit(&table, vec2(r.x + 10., r.y + 10.)), Some(Spot::Waste));
    }

    #[test]
    fn board_actions_are_blocked_during_win_animation_or_confirmation() {
        assert!(board_enabled(None, false));
        assert!(!board_enabled(None, true));
        assert!(!board_enabled(Some(Action::Restart), false));
        assert!(!board_enabled(Some(Action::Restart), true));
    }
}

#[cfg(test)]
mod shortcut_tests {
    use super::*;
    #[test]
    fn compact_chrome_leaves_playable_panels_clear_at_narrow_and_nominal_widths() {
        use solgame_app::board::{BoardLayout, TableauView};

        struct Dense;
        impl TableauView for Dense {
            fn column_count(&self) -> usize {
                1
            }
            fn face_up(&self, _: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
                std::iter::repeat_n(true, 13)
            }
        }

        for screen in [vec2(640., 720.), vec2(W, H)] {
            let viewport = Viewport::new(screen, vec2(W, H));
            let visible = viewport::visible();
            let screen_point =
                |point: Vec2| (point - vec2(visible.x, visible.y)) * (screen.x / visible.w);
            for tool in [chrome::Tool::New, chrome::Tool::Help, chrome::Tool::Draw] {
                assert!(
                    tool.rect()
                        .contains(viewport.pointer(screen_point(tool.rect().center())))
                );
            }

            let draw_three = Table::with_draw_profile(42, DrawProfile::Three);
            assert!(waste_rect(&draw_three.game, 0).top() > chrome::HEADER);
            for layout in [
                BoardLayout::KLONDIKE,
                BoardLayout::FREECELL,
                BoardLayout::SEAHAVEN,
                BoardLayout::EIGHT_OFF,
                BoardLayout::SPIDER,
                BoardLayout::SPIDERETTE,
            ] {
                assert!(layout.top > chrome::HEADER);
                let last = layout.column(&Dense, 0)[12];
                assert!(last.bottom() < chrome::message_top());
                let near_bottom = vec2(last.center().x, last.bottom() - 0.5);
                assert_eq!(
                    layout.hit_tableau(&Dense, viewport.pointer(screen_point(near_bottom))),
                    Some((0, 12))
                );
            }
            assert!(pyramid_board::pyramid_rects().all(|(_, card)| {
                card.top() > chrome::HEADER && card.bottom() < chrome::message_top()
            }));
        }
    }

    #[test]
    fn history_and_checkpoint_screens_fit_every_window_shape() {
        let inside = |panel: Rect, parts: &[Rect]| {
            for part in parts {
                assert!(
                    panel.contains(part.point()) && panel.contains(part.point() + part.size()),
                    "{part:?} leaves {panel:?}"
                );
            }
        };
        let mut history = vec![
            HISTORY_CLOSE,
            HISTORY_VIEW,
            HISTORY_FILTER,
            HISTORY_GAME,
            history_replay::BUTTON,
            statistics::RESET,
            statistics::ALL,
            statistics::row(0),
            statistics::row(statistics::ROWS - 1),
            history_replay::row(0),
            history_replay::row(history_replay::PAGE - 1),
        ];
        inside(HISTORY_PANEL, &history);
        history.push(HISTORY_PANEL);
        viewport::assert_modal_fits(
            |client| {
                viewport::ModalFrame::at(
                    client,
                    HISTORY_PANEL.size(),
                    HISTORY_PANEL.h,
                    HISTORY_PANEL.point(),
                )
            },
            &history,
        );
        let checkpoint = [CHECKPOINT_PANEL, CHECKPOINT_CANCEL, CHECKPOINT_CONFIRM];
        inside(CHECKPOINT_PANEL, &checkpoint[1..]);
        viewport::assert_modal_fits(
            |client| {
                viewport::ModalFrame::at(
                    client,
                    CHECKPOINT_PANEL.size(),
                    CHECKPOINT_PANEL.h,
                    CHECKPOINT_PANEL.point(),
                )
            },
            &checkpoint,
        );
    }

    #[test]
    fn checkpoint_buttons_use_the_dialog_pointer_not_the_board_pointer() {
        let confirm = CHECKPOINT_CONFIRM.center();
        let outside = vec2(-50., -50.);
        // A board-space point over Confirm does nothing if the dialog pointer is elsewhere.
        let press = |mouse, dialog_mouse| {
            let (command, cancelled) = checkpoint_input(
                Some(CheckpointCommand::Save),
                false,
                false,
                false,
                true,
                mouse,
                dialog_mouse,
            );
            (command.is_some(), cancelled)
        };
        assert_eq!(press(confirm, outside), (false, true));
        assert_eq!(press(outside, confirm), (true, false));
    }

    #[test]
    fn header_targets_never_overlap_toolbar_or_each_other() {
        let header = [
            MODE_RECT,
            catalog::BUTTON,
            HISTORY_RECT,
            HELP_RECT,
            appearance_panel::BUTTON,
            SAVE_RECT,
            RESUME_RECT,
        ];
        for (index, rect) in header.iter().enumerate() {
            assert!(rect.y + rect.h < chrome::HEADER);
            assert!(rect.x + rect.w < W);
            for other in header.iter().skip(index + 1) {
                assert!(!rect.overlaps(other));
            }
        }
    }

    #[test]
    fn checkpoint_mouse_route_uses_same_confirmation_and_consumes_dismissal() {
        let center = |r: Rect| vec2(r.x + r.w / 2., r.y + r.h / 2.);
        for (rect, command, save_key, resume_key) in [
            (SAVE_RECT, CheckpointCommand::Save, true, false),
            (RESUME_RECT, CheckpointCommand::Resume, false, true),
        ] {
            let press =
                |pending, mouse| checkpoint_input(pending, false, false, false, true, mouse, mouse);
            let initial = press(None, center(rect));
            assert!(
                initial
                    == checkpoint_input(
                        None,
                        save_key,
                        resume_key,
                        false,
                        false,
                        Vec2::ZERO,
                        Vec2::ZERO
                    )
            );
            assert!(initial == (Some(command), false));
            assert!(press(Some(command), center(CHECKPOINT_CONFIRM)) == initial);
            assert!(press(Some(command), center(CHECKPOINT_CANCEL)) == (None, true));
            assert!(press(Some(command), center(rect)) == (None, true));
            assert!(press(Some(command), vec2(30., 297.)) == (None, true));
            assert!(
                checkpoint_input(None, false, false, false, false, center(rect), center(rect))
                    == (None, false)
            );
        }
    }

    #[test]
    fn key_and_filtered_mouse_share_route_and_modal_close_only() {
        let center = |r: Rect| vec2(r.x + r.w / 2., r.y + r.h / 2.);
        for rect in [
            catalog::BUTTON,
            HISTORY_RECT,
            HISTORY_CLOSE,
            HISTORY_VIEW,
            HELP_RECT,
            HELP_CLOSE,
        ] {
            assert!(shortcut(true, false, Vec2::ZERO, rect));
            assert!(shortcut(false, true, center(rect), rect));
            assert!(!shortcut(false, false, center(rect), rect));
        }
        assert!(!shortcut(false, true, center(HISTORY_RECT), HISTORY_CLOSE));
        assert!(!shortcut(false, true, center(HISTORY_CLOSE), HISTORY_RECT));
    }
    #[test]
    fn two_suit_spider_checkpoint_replaces_only_after_confirmation() -> std::io::Result<()> {
        use solgame_app::spider_game::{SpiderGame as Game, SpiderProfile as Profile};
        use solgame_core::spider::Action as SpiderAction;
        let mut table = Table::with_draw_profile(42, DrawProfile::Three);
        table.draw();
        let klondike = table.save()?;
        let root =
            std::env::temp_dir().join(format!("solgame-two-suit-router-{:?}", klondike.attempt));
        let path = root.join("checkpoint");
        let store = Store::new(path.clone());
        let history = Ok(History::new(root.join("history")));
        let mut free = None;
        let mut spider = None;
        let mut pyramid = None;

        let mut original = SpiderTable::with_profile(42, Profile::TwoSuit);
        let action =
            solgame_core::spider::Game::with_profile(42, solgame_core::spider::Profile::TwoSuit)
                .legal_actions()
                .find(|action| {
                    let SpiderAction::Move { from, index, to } = *action else {
                        return false;
                    };
                    let piles = original.game.columns();
                    piles[from][index].suit != piles[to].last().unwrap().suit
                })
                .expect("fixture has a legal mixed-suit build");
        let SpiderAction::Move { from, to, index } = action else {
            unreachable!()
        };
        original.transfer(
            SpiderSpot(Zone::Column(from), index),
            SpiderSpot(Zone::Column(to), 0),
        );
        let mixed_columns = original.game.columns().to_vec();
        original.activate(SpiderSpot(Zone::Stock, 0));
        let checkpoint = original.checkpoint()?;
        assert_eq!(checkpoint.profile, CheckpointProfile::SpiderTwo);
        assert_eq!(
            checkpoint.actions,
            [
                solgame_app::resume::Action::Spider(action),
                solgame_app::resume::Action::Spider(SpiderAction::DealRow),
            ]
        );
        store.save_generic(&klondike)?;
        store.save(&checkpoint)?;

        let mut pending = Dialogs::new(host::WindowId(1));
        assert!(!accept_checkpoint(&mut pending, CheckpointCommand::Resume));
        assert!(spider.is_none());
        assert_eq!(table.save()?.attempt, klondike.attempt);
        assert!(accept_checkpoint(&mut pending, CheckpointCommand::Resume));
        PreparedCheckpoint::load(&store, &history, false)
            .unwrap()
            .install(&mut table, &mut free, &mut spider, &mut pyramid);
        let active = spider.as_mut().unwrap();
        assert_eq!(active.game.profile(), Profile::TwoSuit);
        assert_eq!(active.game.seed(), 42);
        assert_eq!(active.game.columns(), original.game.columns());
        assert_eq!(active.game.stock_len(), 40);
        assert_eq!(active.checkpoint()?.attempt, checkpoint.attempt);
        assert!(active.checkpoint()?.elapsed_ms >= checkpoint.elapsed_ms);
        let (attempt, open) = active.attempt_state();
        assert_eq!(attempt, checkpoint.attempt);
        let open = open.unwrap();
        assert_eq!(open.deal.variant, Variant::SpiderTwo);
        assert_eq!(open.moves, 2);
        assert!(open.elapsed_ms >= checkpoint.elapsed_ms);

        active.undo();
        assert_eq!(active.game.columns(), &mixed_columns);
        active.undo();
        assert_eq!(
            active.game.columns(),
            Game::with_profile(42, Profile::TwoSuit).columns()
        );
        assert!(active.checkpoint()?.actions.is_empty());

        let mut corrupt = std::fs::read(&path)?;
        corrupt.pop();
        std::fs::write(&path, &corrupt)?;
        assert!(PreparedCheckpoint::load(&store, &history, false).is_err());
        assert!(store.save_generic(&klondike).is_err());
        assert_eq!(std::fs::read(&path)?, corrupt);
        assert_eq!(active.checkpoint()?.attempt, checkpoint.attempt);
        std::fs::remove_file(path)?;
        std::fs::remove_dir(root)
    }
}

#[cfg(test)]
mod session_autoplay_tests {
    use super::*;
    use solgame_app::freecell_game::FreecellGame as FreeGame;

    #[test]
    fn new_klondike_keeps_choice_and_undo_pauses_without_replaying() {
        let seed = (0..256)
            .find(|&seed| {
                solgame_core::Game::new(seed + 1)
                    .safe_foundation_move()
                    .is_some()
            })
            .unwrap();
        let mut table = Table::new(seed);
        let mut confirm = None;
        assert_eq!(
            play_keys(&mut table, |key| key == KeyCode::F7, false),
            PlayKeyEffect::ShowFocus
        );
        assert!(table.autoplay_enabled() && table.autoplay);
        let old_attempt = table.attempt_state().0;
        assert!(!command(&mut table, Action::New, &mut confirm));
        assert_eq!(table.attempt_state().0, old_attempt);
        assert!(command(&mut table, Action::New, &mut confirm));
        assert_ne!(table.attempt_state().0, old_attempt);
        assert_eq!(table.game.seed(), seed + 1);
        assert_eq!(table.game.move_count(), 0);
        table.tick_finish();
        assert_eq!(table.game.move_count(), 0);
        assert!(table.autoplay_enabled() && table.autoplay);

        table.tick_autoplay();
        assert_eq!(table.game.move_count(), 1);
        assert!(!command(&mut table, Action::Undo, &mut confirm));
        assert!(table.autoplay_enabled());
        assert!(!table.autoplay);
        table.tick_autoplay();
        assert_eq!(table.game.move_count(), 0);
        assert!(
            AutoIndicator::new(table.autoplay_enabled(), table.autoplay) == AutoIndicator::Paused
        );

        // Explicit Off from a paused run, then a confirmed fresh deal stays Off.
        assert!(!command(&mut table, Action::Auto, &mut confirm));
        assert!(!table.autoplay_enabled());
        assert!(!command(&mut table, Action::New, &mut confirm));
        assert!(command(&mut table, Action::New, &mut confirm));
        table.tick_autoplay();
        assert_eq!(table.game.move_count(), 0);
        assert!(!table.autoplay_enabled() && !table.autoplay);
    }

    #[test]
    fn freecell_replacement_fresh_timer_does_not_inherit_the_cancelled_run() -> std::io::Result<()>
    {
        let seed = (0..256)
            .find(|&seed| FreeGame::new(seed + 1).safe_foundation_move().is_some())
            .unwrap();
        let mut free = FreeTable::new(seed);
        free.toggle_autoplay(0.);
        let first = free.attempt_state().0;
        assert!(free.autoplay());
        let mut confirm = None;
        assert!(!free_command(&mut free, Action::New, &mut confirm));
        assert_eq!(free.attempt_state().0, first);
        assert!(free.autoplay_enabled() && !free.autoplay());
        // Escape cancels the confirmation but must not revive the abandoned timer.
        free.cancel();
        confirm = None;
        free.tick_autoplay(50.);
        assert!(free.checkpoint()?.actions.is_empty());
        assert!(!free_command(&mut free, Action::New, &mut confirm));
        assert!(free_command(&mut free, Action::New, &mut confirm));
        assert_ne!(free.attempt_state().0, first);
        assert_eq!(free.game.seed(), seed + 1);
        assert!(free.autoplay_enabled() && !free.autoplay());

        // The confirmation's release is not a new action on the fresh board.
        free.pause_autoplay_timer();
        free.tick_autoplay(50.);
        assert!(free.autoplay());
        free.tick_autoplay(50.21);
        assert!(free.checkpoint()?.actions.is_empty());
        let mut expected = FreeGame::new(seed + 1);
        expected
            .apply(expected.safe_foundation_move().unwrap())
            .unwrap();
        free.tick_autoplay(50.23);
        assert_eq!(free.game, expected);
        assert_eq!(free.checkpoint()?.actions.len(), 1);
        free.undo();
        free.tick_autoplay(100.);
        assert!(free.autoplay_enabled() && !free.autoplay());
        assert!(free.checkpoint()?.actions.is_empty());

        // The first deliberate F7 after a pause means Off; the second arms On.
        free.toggle_autoplay(101.);
        assert!(!free.autoplay_enabled() && !free.autoplay());
        free.toggle_autoplay(102.);
        assert!(free.autoplay_enabled() && free.autoplay());
        Ok(())
    }

    #[test]
    fn shared_catalog_launch_inherits_auto_but_shared_resume_does_not_arm_it() {
        let mut table = Table::new(0);
        let (mut free, mut spider, mut pyramid) = (None, None, None);
        let variant =
            CatalogVariant::Spec(solgame_app::spec_game::SpecGame::from_id("alaska").unwrap());
        replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, variant);
        inherit_active_autoplay(&mut table, None, None, None, true, true);
        let active = table.forty.as_ref().unwrap();
        assert!(active.autoplay_enabled() && active.autoplay);
        assert!(
            AutoIndicator::new(active.autoplay_enabled(), active.autoplay) == AutoIndicator::On
        );
        inherit_active_autoplay(&mut table, None, None, None, true, false);
        let active = table.forty.as_mut().unwrap();
        active.advance_autoplay(100., false);
        assert!(active.autoplay_enabled() && !active.autoplay);
        assert_eq!(active.game.move_count(), 0);
        assert!(
            AutoIndicator::new(active.autoplay_enabled(), active.autoplay) == AutoIndicator::Paused
        );
    }

    #[test]
    fn native_pyramid_inherits_auto_but_loaded_attempts_stay_paused() {
        let mut table = Table::new(0);
        let mut pyramid = PyramidTable::new(0);
        inherit_active_autoplay(&mut table, None, Some(&mut pyramid), None, true, true);
        assert!(pyramid.autoplay_enabled() && pyramid.autoplay_running());
        assert!(!table.autoplay, "dormant Klondike does not run");
        inherit_active_autoplay(&mut table, None, Some(&mut pyramid), None, true, false);
        pyramid.advance_autoplay(100., false);
        assert!(pyramid.autoplay_enabled() && !pyramid.autoplay_running());
        assert_eq!(pyramid.game().move_count(), 0);
    }

    #[test]
    fn native_spider_inherits_auto_but_loaded_attempts_stay_paused() {
        let mut table = Table::new(0);
        let mut spider = SpiderTable::new(0);
        inherit_active_autoplay(&mut table, None, None, Some(&mut spider), true, true);
        assert!(spider.autoplay_enabled() && spider.autoplay_running());
        assert!(!table.autoplay, "dormant Klondike does not run");
        inherit_active_autoplay(&mut table, None, None, Some(&mut spider), true, false);
        spider.advance_autoplay(100., false);
        assert!(spider.autoplay_enabled() && !spider.autoplay_running());
        assert_eq!(spider.game.rules().move_count(), 0);
    }

    #[test]
    fn catalog_switch_keeps_auto_across_native_families() {
        let mut table = Table::new(0);
        let (mut free, mut spider, mut pyramid) = (None, None, None);
        let mut confirm = None;
        command(&mut table, Action::Auto, &mut confirm);
        let mut choice = table.autoplay_enabled();
        // These are the catalog replacement and inheritance calls made by the real input path.
        let mut select = |variant, choice| {
            replace_catalog_deal(&mut table, &mut free, &mut spider, &mut pyramid, variant);
            inherit_active_autoplay(
                &mut table,
                free.as_mut(),
                pyramid.as_mut(),
                spider.as_mut(),
                choice,
                true,
            );
            (
                free.as_ref().map(FreeTable::autoplay_enabled),
                spider.as_ref().map(|t| t.game.stock_len()),
                table.autoplay,
            )
        };
        assert_eq!(select(CatalogVariant::FreeCell, choice).0, Some(true));
        assert_eq!(
            select(CatalogVariant::Spiderette, choice),
            (None, Some(24), false)
        );
        assert_eq!(
            select(CatalogVariant::DrawThree, choice),
            (None, None, true)
        );
        assert_eq!(table.game.move_count(), 0);
        command(&mut table, Action::Auto, &mut confirm);
        choice = table.autoplay_enabled();
        assert!(!choice);
        replace_catalog_deal(
            &mut table,
            &mut free,
            &mut spider,
            &mut pyramid,
            CatalogVariant::Bakers,
        );
        inherit_active_autoplay(&mut table, free.as_mut(), None, None, choice, true);
        let free = free.as_mut().unwrap();
        free.tick_autoplay(1000.);
        assert!(!free.autoplay_enabled() && !free.autoplay());
        assert!(free.checkpoint().unwrap().actions.is_empty());
    }
}

#[cfg(test)]
mod right_click_tests {
    use super::*;
    use solgame_core::freecell::{Move as FreeMove, Pile as FreePile};

    fn two_klondike_aces() -> (Table, [(usize, usize); 2]) {
        (0..256)
            .map(Table::new)
            .find_map(|table| {
                let sources: Vec<_> = (0..7)
                    .filter_map(|column| {
                        let spot = table.game.column(column).len() - 1;
                        table
                            .game
                            .foundation_move(solgame_core::Source::Tableau {
                                column,
                                index: spot,
                            })
                            .map(|_| (column, spot))
                    })
                    .collect();
                (sources.len() >= 2).then(|| (table, [sources[0], sources[1]]))
            })
            .unwrap()
    }

    #[test]
    fn right_click_both_destinations() {
        let mut t = Table::new(36);
        let i = t.game.column(5).len() - 1;
        let from = solgame_core::Source::Tableau {
            column: 5,
            index: i,
        };
        let point = LAYOUT.column(&t.game, 5)[i].center();
        let mut expected = t.game.clone();
        expected
            .apply(t.game.foundation_move(from).unwrap())
            .unwrap();
        let mut look = Appearance {
            right_tableau: true,
            ..Appearance::default()
        };
        assert!(quick_klondike(&mut t, point, look));
        assert_eq!(t.game, expected);
        t.undo();
        look.right_foundation = Some(false);
        assert!(quick_klondike(&mut t, point, look));
        assert_ne!(t.game, expected);
    }

    #[test]
    fn klondike_right_click_uses_pointer_not_selection_and_has_normal_undo() {
        let (mut table, [a, b]) = two_klondike_aces();
        let clicked = LAYOUT.column(&table.game, b.0)[b.1].center();
        let initial = table.game.clone();
        let mut expected = initial.clone();
        let mv = initial
            .foundation_move(solgame_core::Source::Tableau {
                column: b.0,
                index: b.1,
            })
            .unwrap();
        expected.apply(mv).unwrap();
        table.toggle_autoplay();
        table.selected = Some(Spot::Column(a.0, a.1));
        table.focus = Spot::Column(a.0, a.1);
        assert!(quick_klondike(&mut table, clicked, Appearance::default()));
        assert_eq!(table.game, expected);
        assert_eq!(table.message, "Card moved to foundation.");
        assert_eq!(table.selected, None);
        // Even with the other safe ace available, the right-click frame
        // does not also consume an idle Auto move, or disable its preference.
        let mut due = 0.;
        tick_klondike_automation(&mut table, &mut due, 1., true);
        assert!(table.autoplay_enabled() && table.autoplay);
        assert_eq!(table.game, expected);
        table.undo();
        assert_eq!(table.game, initial);
    }

    #[test]
    fn secondary_click_is_noop_in_overlays_on_stock_and_on_a_covered_card() {
        let (mut table, [a, b]) = two_klondike_aces();
        let clicked = LAYOUT.column(&table.game, b.0)[b.1].center();
        let covered_rect = LAYOUT.column(&table.game, 2)[0];
        let covered = vec2(covered_rect.center().x, covered_rect.y + 2.);
        assert_eq!(hit(&table, covered), Some(Spot::Column(2, 0)));
        table.selected = Some(Spot::Column(a.0, a.1));
        let initial = table.game.clone();
        for (overlay, gesture, dealing) in [
            (true, false, false),
            (false, true, false),
            (false, false, true),
        ] {
            let allowed = right_click_allowed(true, overlay, gesture, dealing);
            assert!(!(allowed && quick_klondike(&mut table, clicked, Appearance::default())));
        }
        let allowed = right_click_allowed(true, false, false, false);
        assert!(!right_click_allowed(false, false, false, false));
        // A stock click, whitespace, and an exposed strip of a covered card
        // must never fall back to the currently selected legal ace.
        for point in [slot(Spot::Stock).center(), vec2(1., 612.), covered] {
            assert!(!(allowed && quick_klondike(&mut table, point, Appearance::default())));
        }
        assert_eq!(table.game, initial);
        assert_eq!(table.selected, Some(Spot::Column(a.0, a.1)));
    }

    #[test]
    fn freecell_right_click_foundation_from_cell_does_not_use_selected_column() {
        let (mut free, a, b) = (0..256)
            .map(FreeTable::new)
            .find_map(|table| {
                let sources: Vec<_> = (0..8)
                    .filter(|&c| table.game.foundation_move(FreePile::Column(c)).is_some())
                    .collect();
                (sources.len() >= 2).then(|| (table, sources[0], sources[1]))
            })
            .unwrap();
        let col_spot =
            |table: &FreeTable, c| FreeSpot(Zone::Column(c), table.game.columns()[c].len() - 1);
        let reserved = FreeSpot(Zone::Cell(0), 0);
        free.transfer(col_spot(&free, b), reserved);
        assert!(free.game.cells()[0].is_some());
        let initial = free.game.clone();
        let mut expected = initial.clone();
        let target = initial.foundation_move(FreePile::Cell(0)).unwrap();
        assert!(matches!(
            target,
            FreeMove {
                from: FreePile::Cell(0),
                count: 1,
                ..
            }
        ));
        expected.apply(target).unwrap();
        free.selected = Some(col_spot(&free, a));
        free.focus = col_spot(&free, a);
        let clicked = free.layout().slot(Zone::Cell(0)).unwrap().center();
        let empty = free.layout().slot(Zone::Cell(1)).unwrap().center();
        assert!(!quick_freecell(
            &mut free,
            clicked,
            Appearance {
                right_foundation: Some(false),
                ..Appearance::default()
            }
        ));
        assert!(!quick_freecell(&mut free, empty, Appearance::default()));
        assert_eq!(free.game, initial);
        assert!(quick_freecell(&mut free, clicked, Appearance::default()));
        assert_eq!(free.game, expected);
        assert_eq!(free.selected, None);
        free.undo();
        assert_eq!(free.game, initial);
    }
}

#[test]
fn question_help_uses_the_layout_character_and_discards_each_frame() {
    use macroquad::miniquad::{EventHandler, KeyMods};
    let mut window = WindowInput {
        focused: true,
        question: false,
    };
    let shift = KeyMods {
        shift: true,
        ..KeyMods::default()
    };
    // These physical key events stand in for different layouts; the text
    // events are the same, just as they are at Miniquad's Unicode boundary.
    for physical in [KeyCode::Slash, KeyCode::Equal] {
        window.key_down_event(physical, shift, false);
        assert!(!window.question, "physical key is not the shortcut");
        window.char_event('?', shift, false);
        assert!(std::mem::take(&mut window.question));
        assert!(!std::mem::take(&mut window.question));
    }
    window.char_event('/', KeyMods::default(), false);
    window.char_event('?', shift, true);
    assert!(!window.question, "slash and autorepeat do not open Help");
    window.char_event('?', shift, false);
    window.window_minimized_event();
    window.char_event('?', shift, false);
    assert!(!window.question, "unfocused text cannot leak on restore");
}

#[test]
fn question_help_opens_shortcuts_without_changing_the_deal_or_f1_escape() {
    use rules_help::Tab;
    let mut table = Table::new(33);
    table.draw();
    let snapshot = table.game.clone();
    let checkpoint = table.save().unwrap();
    let focus = table.focus;

    let (help, requested) = help_panel_route(None, false, false, false, true, true);
    assert!(help == Some(Panel::Help) && requested == Some(Tab::Shortcuts));
    table.set_clock_paused(help_clock_transition(None, help).unwrap());
    assert!(
        help_panel_route(help, false, false, false, true, true) == (help, Some(Tab::Shortcuts))
    );
    assert_eq!(help_clock_transition(help, help), None);
    assert!(help_panel_route(help, false, false, true, true, true) == (None, None));
    table.set_clock_paused(help_clock_transition(help, None).unwrap());

    // A competing F1 or Close (the same flag) keeps its old toggle behavior.
    assert!(help_panel_route(None, true, false, false, true, true) == (Some(Panel::Help), None));
    assert!(help_panel_route(help, true, false, false, true, true) == (None, None));
    assert!(Tab::default() == Tab::Rules);
    let options = Some(Panel::Appearance);
    assert!(help_panel_route(options, false, false, false, true, true) == (options, None));
    // Catalog, text inputs, and other ineligible modal routes retain ownership.
    assert!(help_panel_route(None, false, false, false, false, true) == (None, None));

    assert_eq!(table.focus, focus);
    assert_eq!(table.game, snapshot);
    let after = table.save().unwrap();
    assert_eq!(after.attempt, checkpoint.attempt);
    assert_eq!(after.actions, checkpoint.actions);
}

#[test]
fn help_key_and_menu_share_modal_transition_and_leave_deal_intact() {
    let mut table = Table::new(33);
    table.draw();
    let snapshot = table.game.clone();
    let checkpoint = table.save().unwrap();
    let keyboard = shortcut(true, false, Vec2::ZERO, HELP_RECT);
    let menu = shortcut(false, true, HELP_RECT.center(), HELP_RECT);
    assert!(keyboard && menu);
    for open in [keyboard, menu] {
        let entered = appearance_panel::route(None, open, false, false, true);
        assert!(entered == Some(Panel::Help));
        table.set_clock_paused(help_clock_transition(None, entered).unwrap());
        let mut tab = rules_help::Tab::default();
        assert!(tab == rules_help::Tab::Rules);
        tab.switch(true, None);
        assert!(tab == rules_help::Tab::Shortcuts);
        assert_eq!(help_clock_transition(entered, entered), None);
        let exited = appearance_panel::route(entered, false, false, true, true);
        assert!(exited.is_none());
        table.set_clock_paused(help_clock_transition(entered, exited).unwrap());
    }
    assert_eq!(table.game, snapshot);
    let after = table.save().unwrap();
    assert_eq!(after.attempt, checkpoint.attempt);
    assert_eq!(after.actions, checkpoint.actions);
}

#[test]
fn option_preview_and_default_draw_leave_replay_and_current_deal_intact() {
    let mut look = Appearance::default();
    let mut table = Table::new(17);
    let mut confirm = Some(Action::Restart);
    preview_choice(&mut look, 10, false);
    preview_choice(&mut look, 9, true);
    assert_eq!(look.style, palette::Style::Dark);
    assert_eq!(look.draw, DrawProfile::Three);
    assert_eq!(appearance::default_draw(), DrawProfile::One);
    look.publish();
    assert!(command(&mut table, Action::Restart, &mut confirm));
    assert_eq!(table.game.draw_profile(), DrawProfile::One);
    confirm = Some(Action::New);
    assert!(command(&mut table, Action::New, &mut confirm));
    assert_eq!(table.game.draw_profile(), DrawProfile::Three);
    look.auto_move = true;
    look.drop_hints = true;
    preview_choice(&mut look, 11, false);
    assert_eq!(look, Appearance::default());
    look.publish();
}

#[test]
fn ranked_hints_cycle_without_playing_and_reset_on_changes() {
    use solgame_core::engine::{assist, klondike::KLONDIKE_DRAW1};
    let mut t = GenericTable::new(KLONDIKE_DRAW1, 5).unwrap();
    let before = t.game.clone();
    let mut hints = Hints::default();
    let ranked = assist::hints(&before);
    assert!(ranked.len() > 1);
    for &expected in ranked.iter().chain(ranked.first()) {
        hints.update(true, &t.game);
        assert_eq!(hints.actions[hints.index], expected);
        assert!(!hint_rects(&t.game, Some(LAYOUT), None, expected).is_empty());
    }
    assert_eq!(before, t.game);
    hints.clear();
    assert!(hints.position.is_none());
    hints.update(true, &t.game);
    t.draw();
    hints.update(false, &t.game);
    assert!(hints.position.is_none());
    hints.update(true, &t.game);
    t.undo();
    hints.update(false, &t.game);
    assert!(hints.position.is_none());
}

#[test]
fn terminal_russian_deal_skips_only_the_new_deal_prompt() {
    let mut table = Table::russian(513);
    assert_eq!(table.game.rules().outcome(), GenericOutcome::Stuck);
    let mut confirm = None;
    assert!(!command(&mut table, Action::Restart, &mut confirm));
    assert!(confirm == Some(Action::Restart));
    confirm = None;
    assert!(command(&mut table, Action::New, &mut confirm));
    assert!(confirm.is_none());
    assert_eq!(table.game.seed(), 514);
    assert_eq!(table.game.layout(), KlondikeLayout::Russian);
}

#[test]
fn rejected_move_and_stock_only_escape_preserve_new_deal_confirmation() {
    let mut table = Table::new(1);
    assert_eq!(table.game.rules().legal_actions(), [EngineAction::Draw]);
    assert!(!table.quick_move_at(Spot::Column(0, 0)));
    table.draw();
    table.undo();
    assert!(table.can_redo());
    let before = table.game.clone();
    let mut confirm = None;
    assert!(!command(&mut table, Action::New, &mut confirm));
    assert!(confirm == Some(Action::New));
    table.cancel();
    assert_eq!(before, table.game);
    assert!(table.can_redo());
    table.redo();
    assert_eq!(table.game.move_count(), 1);
    table.undo();
    assert_eq!(table.game.move_count(), 0);
}

#[cfg(test)]
fn forty_thieves() -> solgame_app::spec_game::SpecGame {
    solgame_app::spec_game::SpecGame::from_id("forty-thieves").expect("registered")
}

#[test]
fn status_text_joins_the_outcome_and_focus_unless_the_focus_text_names_the_move() {
    assert_eq!(said("", "Stock, 24 cards".into()), "Stock, 24 cards");
    assert_eq!(
        said("Not a legal move.", "Stock, 24 cards".into()),
        "Not a legal move. Stock, 24 cards"
    );
    assert_eq!(
        said(
            "Stock played.",
            "Drew Six of spades. Stock, 15 cards".into()
        ),
        "Drew Six of spades. Stock, 15 cards"
    );
}

#[cfg(test)]
mod identity_tests {
    use super::*;

    #[test]
    fn the_window_identifies_itself_as_solgame_everywhere_it_can() {
        let conf = settings();
        assert_eq!(conf.window_title, "Solgame");
        assert_eq!(conf.platform.linux_wm_class, "Solgame");
    }
}

#[test]
fn single_click_moves_once_preserves_ambiguity_and_undo() {
    let look = Appearance {
        single: true,
        ..Appearance::default()
    };
    let mut clicks = table_input::Clicks::default();
    let p = Vec2::ZERO;
    let mut t = Table::new(5);
    let original = t.game.rules().clone();
    clicks.update(0., p, true, false);
    klondike_click(&mut t, Spot::Column(2, 2), true, &mut clicks, look);
    assert_eq!(t.game.move_count(), 1);
    clicks.update(0.1, p, true, false);
    assert!(clicks.repeats_move(0.1, p));
    assert!(!clicks.is_click());
    t.undo();
    assert_eq!(t.game.rules().move_count(), 0);
    for i in 0..original.spec().zones.len() {
        let z = ZoneId(i as u16);
        assert_eq!(original.zone(z), t.game.rules().zone(z));
    }
    let mut f = FreeTable::new(5);
    clicks.update(1., p, true, false);
    let spot = FreeSpot(Zone::Column(3), 6);
    free_click(&mut f, spot, true, &mut clicks, look);
    assert_eq!(f.selected, Some(spot));
    assert_eq!(f.game.rules().move_count(), 0);
}

#[test]
fn single_click_shared_uses_only_exact_legal_target() {
    let mut t = GenericTable::new("klondike-draw1", 5).unwrap();
    let zone = t.game.spec().zones_of(ZoneRole::Tableau)[2];
    let point = GenericBoard::new(&t.game, generic_layout(&t))
        .card_rects(&t.game, zone)
        .last()
        .unwrap()
        .center();
    let mut clicks = table_input::Clicks::default();
    clicks.update(0., point, true, false);
    let spot = generic_hit(&t, point).unwrap();
    shared_click(
        &mut t,
        spot,
        point,
        &mut clicks,
        Appearance {
            single: true,
            ..Appearance::default()
        },
    );
    assert_eq!(t.game.move_count(), 1);
    assert!(t.selected.is_none());
}
