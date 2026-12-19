mod appearance;
mod art;
mod catalog;
mod freecell_table;
mod spider_table;
mod table;
mod table_theme;
mod victory;

use appearance::Appearance;
use art::{
    card_back_themed, centered, face_band, face_themed, frame, pip, plate, rgb, words, BackTheme,
    FaceTheme,
};
use catalog::{Catalog, CatalogAction, Variant as CatalogVariant};
use freecell_table::{FreeTable, Spot as FreeSpot};
use macroquad::prelude::*;
use solgame_app::history::{History, Variant, Win};
use solgame_app::resume::Store;
use solgame_core::{Card, DrawProfile, Game, Suit};
use spider_table::{SpiderTable, Spot as SpiderSpot};
use table::{Spot, Table};
use victory::Victory;

const W: f32 = 1000.;
const H: f32 = 685.;
const CW: f32 = 117.;
const CH: f32 = 145.;
const TOP: f32 = 108.;

const LAYOUT: solgame_app::board::BoardLayout = solgame_app::board::BoardLayout::KLONDIKE;
use solgame_app::board::Zone;

fn card_rect(col: usize, y: f32) -> Rect {
    LAYOUT.card_rect(col, y)
}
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
    game.waste().len().min(match game.draw_profile() {
        DrawProfile::One => 1,
        DrawProfile::Three => 3,
    })
}

fn waste_top(game: &Game) -> Rect {
    if game.waste().is_empty() {
        slot(Spot::Waste)
    } else {
        waste_rect(game, waste_count(game) - 1)
    }
}

fn hit(table: &Table, p: Vec2) -> Option<Spot> {
    for s in [Spot::Stock, Spot::Waste]
        .into_iter()
        .chain(Suit::ALL.into_iter().map(Spot::Base))
    {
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
fn outline(table: &Table, s: Spot, r: Rect, keys: bool) {
    if table.selected == Some(s) {
        frame(r, rgb(0xffc967));
    } else if keys && s == table.focus {
        frame(r, rgb(0xa6e7dc));
    }
}
fn empty(r: Rect, caption: Option<&str>) {
    plate(r, 5., rgb(0x35685c));
    plate(
        Rect::new(r.x + 1.5, r.y + 1.5, r.w - 3., r.h - 3.),
        4.,
        rgb(0x214c41),
    );
    if let Some(t) = caption {
        centered(t, r.x + r.w / 2., r.y + r.h / 2. + 5., 17., rgb(0xa5bcaa));
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Auto,
    Finish,
    Undo,
    Restart,
    New,
    Rules,
}
const BTNS: [(Action, &str, f32, f32); 5] = [
    (Action::Finish, "Finish (F8)", 324., 129.),
    (Action::Auto, "Auto: off (F7)", 463., 152.),
    (Action::Undo, "Undo (U)", 625., 103.),
    (Action::Restart, "Replay (R)", 737., 105.),
    (Action::New, "New (N)", 851., 118.),
];
const RULES_BUTTON: (Action, &str, f32, f32) = (Action::Rules, "", 192., 127.);
fn button_rect(x: f32, w: f32) -> Rect {
    Rect::new(x, 28., w, 37.)
}
fn appearance_rect(index: usize) -> Rect {
    let r = card_rect(2, TOP);
    Rect::new(r.x, r.y + 15. + index as f32 * 40., r.w, 30.)
}
fn cycle_appearance(look: &mut Appearance, index: usize) {
    match index {
        0 => look.table = look.table.next(),
        1 => look.face = look.face.next(),
        _ => look.back = look.back.next(),
    }
    if let Err(error) = look.save() {
        eprintln!("Could not save appearance: {error}");
    }
}
fn tableau_card(
    card: solgame_core::Card,
    face_up: bool,
    rect: Rect,
    next: Option<&Rect>,
    look: Appearance,
) {
    if !face_up {
        card_back_themed(rect, look.back);
    } else if let Some(next) = next {
        face_band(
            Rect::new(rect.x, rect.y, rect.w, next.y - rect.y),
            card,
            look.face,
        );
    } else {
        face_themed(rect, card, look.face);
    }
}

const FREE_LAYOUT: solgame_app::board::BoardLayout = solgame_app::board::BoardLayout::FREECELL;
const MODE_RECT: Rect = Rect::new(30., 5., 147., 19.);
fn mode_button() {
    centered(
        "Change game (F9)",
        MODE_RECT.x + MODE_RECT.w / 2.,
        19.,
        16.,
        rgb(0xf0cd91),
    );
    let r = catalog::BUTTON;
    plate(r, 3., rgb(0x224b3f));
    centered("Games (F10)", r.x + r.w / 2., 19., 16., rgb(0xf0cd91));
}
fn free_hit(table: &FreeTable, point: Vec2) -> Option<FreeSpot> {
    FREE_LAYOUT
        .top_zones()
        .iter()
        .find(|&&zone| FREE_LAYOUT.slot(zone).is_some_and(|r| r.contains(point)))
        .map(|&zone| FreeSpot(zone, 0))
        .or_else(|| {
            FREE_LAYOUT
                .hit_tableau(&table.game, point)
                .map(|(col, idx)| FreeSpot(Zone::Column(col), idx))
        })
}
fn free_outline(table: &FreeTable, spot: FreeSpot, rect: Rect, keys: bool) {
    if table.selected == Some(spot) {
        frame(rect, rgb(0xffc967));
    } else if keys && table.focus == spot {
        frame(rect, rgb(0xa6e7dc));
    }
}
fn render_free(
    table: &FreeTable,
    keys: bool,
    confirm: Option<Action>,
    switching: bool,
    look: Appearance,
) {
    shell(look, "FreeCell");
    mode_button();
    words(
        &format!("Deal {}", table.game.seed()),
        220.,
        81.,
        16.,
        rgb(0xbed0ba),
    );
    for (a, label, x, w) in BTNS {
        if matches!(a, Action::Auto | Action::Finish) {
            continue;
        }
        let r = button_rect(x, w);
        plate(
            r,
            6.,
            rgb(if confirm == Some(a) {
                0x876634
            } else {
                0x2b5246
            }),
        );
        centered(
            if confirm == Some(a) {
                "Confirm?"
            } else {
                label
            },
            r.x + r.w / 2.,
            r.y + 24.,
            21.,
            rgb(0xfbf5e4),
        );
    }
    for &zone in FREE_LAYOUT.top_zones() {
        let r = FREE_LAYOUT.slot(zone).expect("FreeCell zone");
        let value = match zone {
            Zone::Cell(i) => table.game.cells()[i],
            Zone::Foundation(suit) => table.game.foundation(suit).last().copied(),
            _ => None,
        };
        if let Some(card) = value {
            face_themed(r, card, look.face);
        } else {
            empty(r, None);
            if let Zone::Foundation(suit) = zone {
                pip(suit, r.x + r.w / 2., r.y + r.h / 2., 15., rgb(0x6a9080));
            }
        }
        free_outline(table, FreeSpot(zone, 0), r, keys);
    }
    words("FREE CELLS", 30., 263., 17., rgb(0xc3d4c2));
    words("FOUNDATIONS", 506., 263., 17., rgb(0xc3d4c2));
    for (col, cards) in table.game.columns().iter().enumerate() {
        let zone = Zone::Column(col);
        let rects = FREE_LAYOUT.column(&table.game, col);
        if cards.is_empty() {
            let rect = FREE_LAYOUT.slot(zone).expect("FreeCell column");
            empty(rect, None);
            free_outline(table, FreeSpot(zone, 0), rect, keys);
        }
        for (i, (&card, &rect)) in cards.iter().zip(&rects).enumerate() {
            tableau_card(card, true, rect, rects.get(i + 1), look);
            free_outline(table, FreeSpot(zone, i), rect, keys);
        }
    }
    draw_rectangle(0., 626., W, H - 626., rgb(0x15382f));
    words(
        if switching {
            "Start a new Spider deal? Press F9 again or Esc to cancel."
        } else if confirm.is_some() {
            "Repeat the command to confirm or Esc to cancel."
        } else if table.game.is_won() {
            "You won! Start a new deal, replay, or undo."
        } else {
            table.message
        },
        30.,
        651.,
        21.,
        rgb(0xf0cd91),
    );
    words("Tab/arrows: navigate    Enter: move    U: undo    R: replay    N: new    F2/F3/F4: appearance    F9: change game",30.,674.,17.,rgb(0xc3d4c2));
}
fn free_command(table: &mut FreeTable, action: Action, confirm: &mut Option<Action>) {
    if action == Action::Undo {
        *confirm = None;
        table.undo();
    } else if matches!(action, Action::New | Action::Restart) {
        if *confirm == Some(action) {
            let seed = if action == Action::Restart {
                table.game.seed()
            } else {
                table.game.seed().wrapping_add(1)
            };
            *table = FreeTable::new(seed);
            *confirm = None;
        } else {
            *confirm = Some(action);
        }
    }
}

const SPIDER_LAYOUT: solgame_app::board::BoardLayout = solgame_app::board::BoardLayout::SPIDER;
fn spider_hit(table: &SpiderTable, point: Vec2) -> Option<SpiderSpot> {
    SPIDER_LAYOUT
        .top_zones()
        .iter()
        .find(|&&zone| SPIDER_LAYOUT.slot(zone).is_some_and(|r| r.contains(point)))
        .map(|&zone| SpiderSpot(zone, 0))
        .or_else(|| {
            SPIDER_LAYOUT
                .hit_tableau(&table.game, point)
                .map(|(col, idx)| SpiderSpot(Zone::Column(col), idx))
        })
}
fn spider_outline(table: &SpiderTable, spot: SpiderSpot, rect: Rect, keys: bool) {
    if table.selected == Some(spot) {
        frame(rect, rgb(0xffc967));
    } else if keys && table.focus == spot {
        frame(rect, rgb(0xa6e7dc));
    }
}
fn render_spider(
    table: &SpiderTable,
    keys: bool,
    confirm: Option<Action>,
    switching: bool,
    look: Appearance,
) {
    shell(look, "Spider");
    mode_button();
    words(
        &format!("Deal {}", table.game.seed()),
        220.,
        81.,
        16.,
        rgb(0xbed0ba),
    );
    for (a, label, x, w) in BTNS {
        if matches!(a, Action::Auto | Action::Finish) {
            continue;
        }
        let r = button_rect(x, w);
        plate(
            r,
            6.,
            rgb(if confirm == Some(a) {
                0x876634
            } else {
                0x2b5246
            }),
        );
        centered(
            if confirm == Some(a) {
                "Confirm?"
            } else {
                label
            },
            r.x + r.w / 2.,
            r.y + 24.,
            21.,
            rgb(0xfbf5e4),
        );
    }
    for &zone in SPIDER_LAYOUT.top_zones() {
        let r = SPIDER_LAYOUT.slot(zone).expect("Spider zone");
        if table.game.stock_len() == 0 {
            empty(r, Some("Empty"));
        } else {
            card_back_themed(r, look.back);
        }
        spider_outline(table, SpiderSpot(zone, 0), r, keys);
    }
    words(
        &format!("STOCK: {} rows left", table.game.stock_len() / 10),
        30.,
        236.,
        17.,
        rgb(0xc3d4c2),
    );
    words(
        &format!("COMPLETED RUNS: {} / 8", table.game.completed_runs()),
        215.,
        170.,
        24.,
        rgb(0xc3d4c2),
    );
    for (col, cards) in table.game.columns().iter().enumerate() {
        let zone = Zone::Column(col);
        let rects = SPIDER_LAYOUT.column(&table.game, col);
        if cards.is_empty() {
            let rect = SPIDER_LAYOUT.slot(zone).expect("Spider column");
            empty(rect, None);
            spider_outline(table, SpiderSpot(zone, 0), rect, keys);
        }
        for (i, (&card, &rect)) in cards.iter().zip(&rects).enumerate() {
            tableau_card(
                Card {
                    suit: Suit::Spades,
                    rank: card.rank,
                },
                card.face_up,
                rect,
                rects.get(i + 1),
                look,
            );
            spider_outline(table, SpiderSpot(zone, i), rect, keys);
        }
    }
    draw_rectangle(0., 626., W, H - 626., rgb(0x15382f));
    words(
        if switching {
            "Start a new Klondike deal? Press F9 again or Esc to cancel."
        } else if confirm.is_some() {
            "Repeat the command to confirm or Esc to cancel."
        } else if table.game.is_won() {
            "You won! Start a new deal, replay, or undo."
        } else {
            table.message
        },
        30.,
        651.,
        21.,
        rgb(0xf0cd91),
    );
    words("Tab/arrows: navigate    Enter: move    U: undo    R: replay    N: new    F2/F3/F4: appearance    F9: change game",30.,674.,17.,rgb(0xc3d4c2));
}
fn spider_command(table: &mut SpiderTable, action: Action, confirm: &mut Option<Action>) {
    if action == Action::Undo {
        *confirm = None;
        table.undo();
    } else if matches!(action, Action::New | Action::Restart) {
        if *confirm == Some(action) {
            let seed = if action == Action::Restart {
                table.game.seed()
            } else {
                table.game.seed().wrapping_add(1)
            };
            *table = SpiderTable::new(seed);
            *confirm = None;
        } else {
            *confirm = Some(action);
        }
    }
}

fn shell(look: Appearance, title: &str) {
    clear_background(look.table.margin());
    look.table.draw(Rect::new(0., 0., W, H));
    draw_rectangle(0., 0., W, 87., rgb(0x15382f));
    words("S O L G A M E", 30., 35., 21., rgb(0xf0cd91));
    words(title, 29., 71., 40., rgb(0xfff9e9));
}
fn render(
    table: &Table,
    keys: bool,
    confirm: Option<Action>,
    mouse: Vec2,
    look: Appearance,
    victory: &Victory,
) {
    shell(look, "Klondike");
    mode_button();
    words(
        &format!("Deal {}", table.game.seed()),
        220.,
        81.,
        16.,
        rgb(0xbed0ba),
    );
    for (a, label, x, w) in BTNS.into_iter().chain([RULES_BUTTON]) {
        let r = button_rect(x, w);
        plate(
            r,
            6.,
            if confirm == Some(a) {
                rgb(0x876634)
            } else if r.contains(mouse) {
                rgb(0x426c5c)
            } else {
                rgb(0x2b5246)
            },
        );
        centered(
            if confirm == Some(a) {
                if a == Action::Rules {
                    "New deal?"
                } else {
                    "Confirm?"
                }
            } else if a == Action::Rules {
                match table.game.draw_profile() {
                    DrawProfile::One => "Draw 1 (F6)",
                    DrawProfile::Three => "Draw 3 (F6)",
                }
            } else if a == Action::Auto && table.autoplay {
                "Auto: on (F7)"
            } else if a == Action::Finish && table.is_finishing() {
                "Stop (F8)"
            } else {
                label
            },
            r.x + r.w / 2.,
            r.y + 24.,
            21.,
            rgb(0xfbf5e4),
        );
    }
    for s in [Spot::Stock, Spot::Waste]
        .into_iter()
        .chain(Suit::ALL.into_iter().map(Spot::Base))
    {
        let r = if s == Spot::Waste {
            waste_top(&table.game)
        } else {
            slot(s)
        };
        match s {
            Spot::Stock => {
                if table.game.stock_len() > 0 {
                    card_back_themed(r, look.back);
                } else if table.game.waste().is_empty() {
                    empty(r, Some("Empty"));
                } else {
                    empty(r, Some("Recycle"));
                }
                centered(
                    &format!("STOCK  {}", table.game.stock_len()),
                    r.x + CW / 2.,
                    r.y + CH + 21.,
                    17.,
                    rgb(0xc3d4c2),
                );
            }
            Spot::Waste => {
                let count = waste_count(&table.game);
                if count == 0 {
                    empty(r, None);
                }
                let cards = table.game.waste();
                for (i, &card) in cards[cards.len() - count..].iter().enumerate() {
                    face_themed(waste_rect(&table.game, i), card, look.face);
                }
                centered(
                    "WASTE",
                    r.x + CW / 2.,
                    (r.y + CH + 21.).min(294.),
                    15.,
                    rgb(0xc3d4c2),
                );
            }
            Spot::Base(suit) => {
                let cards = table.game.foundation(suit);
                let index = Suit::ALL.iter().position(|v| *v == suit).unwrap();
                if let Some(&c) = cards.iter().rev().nth(victory.departed(index)) {
                    face_themed(r, c, look.face);
                } else {
                    empty(r, None);
                    pip(suit, r.x + CW / 2., r.y + CH / 2., 15., rgb(0x6a9080));
                }
            }
            _ => unreachable!(),
        }
        outline(table, s, r, keys);
    }
    words(
        "FOUNDATIONS",
        slot(Spot::Base(Suit::ALL[0])).x,
        TOP + CH + 21.,
        17.,
        rgb(0xc3d4c2),
    );
    for c in 0..7 {
        let cards = table.game.column(c);
        if cards.is_empty() {
            let s = Spot::Column(c, 0);
            let r = slot(s);
            empty(r, Some("K"));
            outline(table, s, r, keys);
        } else {
            let rects = column_layout(&table.game, c);
            for (i, (&v, &r)) in cards.iter().zip(&rects).enumerate() {
                tableau_card(v.card, v.face_up, r, rects.get(i + 1), look);
                outline(table, Spot::Column(c, i), r, keys);
            }
        }
    }
    for (index, label) in [
        format!("{} · F2", look.table.label()).as_str(),
        match look.face {
            FaceTheme::Classic => "Classic face · F3",
            FaceTheme::LargeIndex => "Large index · F3",
        },
        match look.back {
            BackTheme::Lattice => "Lattice back · F4",
            BackTheme::Beacon => "Beacon back · F4",
        },
    ]
    .into_iter()
    .enumerate()
    {
        let r = appearance_rect(index);
        plate(
            r,
            5.,
            rgb(if r.contains(mouse) {
                0x426c5c
            } else {
                0x15382f
            }),
        );
        centered(label, r.x + r.w / 2., r.y + 21., 17., rgb(0xfff9e9));
    }
    for card in victory.cards() {
        let suit = Suit::ALL[card.foundation];
        let mut r = slot(Spot::Base(suit));
        r.x += card.dx * CW;
        r.y += card.dy * CH;
        if let Some(&c) = table.game.foundation(suit).get(usize::from(card.rank - 1)) {
            face_themed(r, c, look.face);
        }
    }
    draw_rectangle(0., 626., W, H - 626., rgb(0x15382f));
    let progress;
    let msg = if confirm == Some(Action::Rules) {
        match table.game.draw_profile() {
            DrawProfile::One => "Start a new Draw 3 deal? Press F6 again or Esc to cancel.",
            DrawProfile::Three => "Start a new Draw 1 deal? Press F6 again or Esc to cancel.",
        }
    } else if confirm.is_some() {
        "Press the same command again to replace this deal, or Esc to keep playing."
    } else if victory.active() {
        "You won! Press Esc to skip the celebration."
    } else if table.game.is_won() {
        "You won! Start a new deal, replay this one, or undo."
    } else if table.is_finishing() {
        progress = format!(
            "Finishing: {} left. Esc or click to stop.",
            table.finish_remaining()
        );
        &progress
    } else {
        table.message
    };
    words(msg, 30., 651., 21., rgb(0xf0cd91));
    words("Tab/arrows: navigate    Enter: move    D: draw    Q: foundation    F5: history    F6: rules    F7: auto    F8: finish    U: undo    Esc: stop",30.,674.,17.,rgb(0xc3d4c2));
}
fn render_history(recent: &Result<Vec<Win>, String>) {
    draw_rectangle(0., 0., W, H, Color::new(0.03, 0.06, 0.04, 0.83));
    plate(Rect::new(152., 94., 696., 492.), 12., rgb(0x15382f));
    words("Recent wins", 183., 148., 36., rgb(0xf0cd91));
    words("Local history only", 184., 178., 18., rgb(0xc3d4c2));
    match recent {
        Ok(wins) if wins.is_empty() => {
            words(
                "No finished wins recorded yet.",
                184.,
                240.,
                24.,
                rgb(0xfbf5e4),
            );
        }
        Ok(wins) => {
            words("Game", 184., 220., 20., rgb(0xf0cd91));
            words("Deal", 370., 220., 20., rgb(0xf0cd91));
            words("Time", 663., 220., 20., rgb(0xf0cd91));
            words("Moves", 748., 220., 20., rgb(0xf0cd91));
            for (index, win) in wins.iter().enumerate() {
                let y = 257. + index as f32 * 33.;
                let name = match win.deal.variant {
                    Variant::KlondikeDrawOne => "Klondike · Draw one",
                    Variant::KlondikeDrawThree => "Klondike · Draw three",
                };
                let seconds = win.elapsed_ms / 1000;
                words(name, 184., y, 18., rgb(0xfbf5e4));
                words(&win.deal.seed.to_string(), 370., y, 18., rgb(0xfbf5e4));
                words(
                    &format!("{}:{:02}", seconds / 60, seconds % 60),
                    663.,
                    y,
                    18.,
                    rgb(0xfbf5e4),
                );
                words(&win.moves.to_string(), 748., y, 18., rgb(0xfbf5e4));
            }
        }
        Err(_) => {
            words(
                "Could not read local history. Your deal is unchanged.",
                184.,
                240.,
                21.,
                rgb(0xfbf5e4),
            );
            words(
                "Check accessibility of the Solgame data directory.",
                184.,
                270.,
                18.,
                rgb(0xc3d4c2),
            );
        }
    }
    words(
        "F5 or Esc: return to the deal",
        184.,
        552.,
        20.,
        rgb(0xc3d4c2),
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CheckpointCommand {
    Save,
    Resume,
}

impl CheckpointCommand {
    fn prompt(self) -> &'static str {
        match self {
            Self::Save => "Save here and replace any prior save? F11 confirms; Esc cancels.",
            Self::Resume => "Replace this deal with the saved one? F12 confirms; Esc cancels.",
        }
    }
}

fn checkpoint_message(message: &str) {
    draw_rectangle(0., 626., W, 39., rgb(0x15382f));
    words(message, 30., 651., 21., rgb(0xf0cd91));
}

fn command(table: &mut Table, action: Action, confirm: &mut Option<Action>) {
    if action == Action::Finish {
        *confirm = None;
        table.toggle_finish();
        return;
    }
    table.stop_finish();
    if action == Action::Auto {
        *confirm = None;
        table.toggle_autoplay();
        return;
    }
    if action == Action::Undo {
        *confirm = None;
        table.undo();
        return;
    }
    if *confirm != Some(action) {
        *confirm = Some(action);
        return;
    }
    let seed = table.game.seed();
    let mut profile = table.game.draw_profile();
    if action == Action::Rules {
        profile = match profile {
            DrawProfile::One => DrawProfile::Three,
            DrawProfile::Three => DrawProfile::One,
        };
    }
    *table = Table::with_draw_profile(
        if action == Action::Restart {
            seed
        } else {
            seed.wrapping_add(1)
        },
        profile,
    );
    *confirm = None;
}
/// At most one game action per keyboard frame, including simultaneous presses.
fn play_keys(table: &mut Table, pressed: impl Fn(KeyCode) -> bool, shift: bool) -> bool {
    use KeyCode::*;
    if pressed(F8) {
        table.toggle_finish();
    } else if pressed(F7) {
        table.toggle_autoplay();
    } else if pressed(Q) {
        table.quick_move();
    } else if pressed(Enter) || pressed(Space) {
        table.activate(table.focus);
    } else if pressed(D) {
        table.draw();
    } else if pressed(Tab) || pressed(Left) || pressed(Right) {
        table.change_pile(if pressed(Left) || (pressed(Tab) && shift) {
            -1
        } else {
            1
        });
    } else if pressed(Up) || pressed(Down) {
        table.change_depth(if pressed(Up) { -1 } else { 1 });
    } else {
        return false;
    }
    true
}

#[cfg(test)]
mod input_tests {
    use super::*;
    #[test]
    fn concurrent_play_keys_cannot_draw_a_second_card() {
        let mut table = Table::new(5);
        let stock = table.game.stock_len();
        table.focus = Spot::Column(2, 2);
        play_keys(&mut table, |k| matches!(k, KeyCode::Q | KeyCode::D), false);
        assert_eq!(table.game.move_count(), 1);
        assert_eq!(table.game.stock_len(), stock);
        table.focus = Spot::Stock;
        play_keys(
            &mut table,
            |k| matches!(k, KeyCode::Enter | KeyCode::D),
            false,
        );
        assert_eq!(table.game.move_count(), 2);
        assert_eq!(table.game.stock_len(), stock - 1);
    }
}
fn board_enabled(confirm: Option<Action>, celebration_active: bool) -> bool {
    confirm.is_none() && !celebration_active
}

fn settings() -> Conf {
    Conf {
        window_title: "Solgame".to_owned(),
        window_width: 1000,
        window_height: 685,
        window_resizable: true,
        high_dpi: true,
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
fn replace_catalog_deal(
    table: &mut Table,
    free: &mut Option<FreeTable>,
    spider: &mut Option<SpiderTable>,
    variant: CatalogVariant,
) {
    let seed = spider
        .as_ref()
        .map(|active| active.game.seed())
        .or_else(|| free.as_ref().map(|active| active.game.seed()))
        .unwrap_or_else(|| table.game.seed())
        .wrapping_add(1);
    *free = None;
    *spider = None;
    match variant {
        CatalogVariant::FreeCell => *free = Some(FreeTable::new(seed)),
        CatalogVariant::SpiderOneSuit => *spider = Some(SpiderTable::new(seed)),
        CatalogVariant::DrawOne => *table = Table::with_draw_profile(seed, DrawProfile::One),
        CatalogVariant::DrawThree => *table = Table::with_draw_profile(seed, DrawProfile::Three),
    }
}

#[cfg(test)]
#[test]
fn catalog_seed_follows_current_attempt_and_selects_exact_variant() {
    let mut table = Table::with_draw_profile(u64::MAX, DrawProfile::Three);
    table.draw();
    let original = table.checkpoint().unwrap();
    let mut free = None;
    let mut spider = None;
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        CatalogVariant::SpiderOneSuit,
    );
    assert_eq!(spider.as_ref().map(|active| active.game.seed()), Some(0));
    assert!(free.is_none());
    replace_catalog_deal(&mut table, &mut free, &mut spider, CatalogVariant::FreeCell);
    assert_eq!(free.as_ref().map(|active| active.game.seed()), Some(1));
    assert!(spider.is_none());
    replace_catalog_deal(&mut table, &mut free, &mut spider, CatalogVariant::DrawOne);
    assert_eq!(table.game.seed(), 2);
    assert_eq!(table.game.draw_profile(), DrawProfile::One);
    assert!(free.is_none() && spider.is_none());
    replace_catalog_deal(
        &mut table,
        &mut free,
        &mut spider,
        CatalogVariant::DrawThree,
    );
    assert_eq!(table.game.seed(), 3);
    assert_eq!(table.game.draw_profile(), DrawProfile::Three);
    let new_attempt = table.checkpoint().unwrap();
    assert_ne!(original.attempt, new_attempt.attempt);
    assert_eq!(original.actions.len(), 1);
    assert!(new_attempt.actions.is_empty());
}

#[macroquad::main(settings)]
async fn main() {
    let mut table = Table::new(start_seed());
    let mut free = None::<FreeTable>;
    let mut spider = None::<SpiderTable>;
    let mut spider_down = None::<(SpiderSpot, Vec2)>;
    let mut switching = false;
    let mut catalog = None::<Catalog>;
    let mut free_down = None::<(FreeSpot, Vec2)>;
    let reduced_motion = std::env::args().any(|arg| arg == "--reduced-motion");
    let mut victory = Victory::default();
    let mut keys = false;
    let history = History::for_user();
    let checkpoint_store = Store::for_user();
    let mut pending_checkpoint = None;
    let mut checkpoint_status = None;
    let mut unrecorded_win = false;
    let mut recent = None;
    let mut history_save_failed = false;
    let mut look = Appearance::load();
    let mut confirm = None;
    let mut next_auto = 0.;
    let mut down: Option<(Spot, Vec2)> = None;
    loop {
        let scale = (screen_width() / W).min(screen_height() / H).max(0.01);
        let full = vec2(screen_width() / scale, screen_height() / scale);
        let off = (full - vec2(W, H)) / 2.;
        set_camera(&Camera2D::from_display_rect(Rect::new(
            -off.x, -off.y, full.x, full.y,
        )));
        let (mx, my) = mouse_position();
        let mouse = vec2(mx, my) / scale - off;
        let checkpoint_key = if is_key_pressed(KeyCode::F11) {
            Some(CheckpointCommand::Save)
        } else if is_key_pressed(KeyCode::F12) {
            Some(CheckpointCommand::Resume)
        } else {
            None
        };
        if catalog.is_none()
            && free.is_none()
            && spider.is_none()
            && !switching
            && recent.is_none()
            && (pending_checkpoint.is_some()
                || (checkpoint_key.is_some() && confirm.is_none() && !victory.active()))
        {
            down = None;
            if is_key_pressed(KeyCode::Escape) {
                pending_checkpoint = None;
                checkpoint_status = None;
            } else if let Some(request) = checkpoint_key {
                if pending_checkpoint != Some(request) {
                    pending_checkpoint = Some(request);
                    checkpoint_status = None;
                } else {
                    pending_checkpoint = None;
                    let result: Result<(), String> = (|| {
                        let store = checkpoint_store.as_ref().map_err(ToString::to_string)?;
                        match request {
                            CheckpointCommand::Save => {
                                let checkpoint = table.checkpoint().map_err(|e| e.to_string())?;
                                store.save(&checkpoint).map_err(|e| e.to_string())?;
                            }
                            CheckpointCommand::Resume => {
                                if unrecorded_win {
                                    return Err(
                                        "A win could not be recorded in this session".into()
                                    );
                                }
                                let history = history.as_ref().map_err(ToString::to_string)?;
                                let restored =
                                    Table::resume(store, history).map_err(|e| e.to_string())?;
                                table = restored;
                                victory = Victory::default();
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
                                CheckpointCommand::Save => "Could not confirm the save. This deal is unchanged.",
                                CheckpointCommand::Resume => "Could not resume a saved unfinished deal. This deal is unchanged.",
                            }
                        }
                    });
                }
            }
            render(&table, keys, confirm, mouse, look, &victory);
            if let Some(request) = pending_checkpoint {
                checkpoint_message(request.prompt());
            } else if let Some(status) = checkpoint_status {
                checkpoint_message(status);
            }
            next_auto = get_time() + 0.22;
            next_frame().await;
            continue;
        }
        if get_last_key_pressed().is_some() || is_mouse_button_pressed(MouseButton::Left) {
            checkpoint_status = None;
        }
        let catalog_key = is_key_pressed(KeyCode::F10)
            || (is_mouse_button_pressed(MouseButton::Left) && catalog::BUTTON.contains(mouse));
        if let Some(picker) = &mut catalog {
            match picker.input(mouse) {
                CatalogAction::Close => {
                    catalog = None;
                    next_auto = get_time() + 0.22;
                }
                CatalogAction::KeepOpen => {}
                CatalogAction::Replace(variant) => {
                    replace_catalog_deal(&mut table, &mut free, &mut spider, variant);
                    confirm = None;
                    victory = Victory::default();
                    history_save_failed = false;
                    next_auto = get_time() + 0.22;
                    catalog = None;
                }
            }
            if let Some(spider) = &spider {
                render_spider(spider, keys, confirm, false, look);
            } else if let Some(free) = &free {
                render_free(free, keys, confirm, false, look);
            } else {
                render(&table, keys, confirm, mouse, look, &victory);
            }
            if let Some(picker) = &catalog {
                picker.draw();
            }
            next_frame().await;
            continue;
        }
        if catalog_key
            && recent.is_none()
            && pending_checkpoint.is_none()
            && confirm.is_none()
            && !switching
            && !is_key_pressed(KeyCode::Escape)
        {
            let mode = if spider.is_some() {
                CatalogVariant::SpiderOneSuit
            } else if free.is_some() {
                CatalogVariant::FreeCell
            } else if table.game.draw_profile() == DrawProfile::One {
                CatalogVariant::DrawOne
            } else {
                CatalogVariant::DrawThree
            };
            down = None;
            free_down = None;
            spider_down = None;
            if let Some(spider) = &spider {
                render_spider(spider, keys, confirm, false, look);
            } else if let Some(free) = &free {
                render_free(free, keys, confirm, false, look);
            } else {
                render(&table, keys, confirm, mouse, look, &victory);
            }
            while get_char_pressed().is_some() {}
            let picker = Catalog::new(mode);
            picker.draw();
            catalog = Some(picker);
            next_frame().await;
            continue;
        }
        let mode_key = is_key_pressed(KeyCode::F9)
            || (is_mouse_button_pressed(MouseButton::Left) && MODE_RECT.contains(mouse));
        if recent.is_none() && !is_key_pressed(KeyCode::Escape) && mode_key {
            confirm = None;
            down = None;
            free_down = None;
            spider_down = None;
            if switching {
                if let Some(previous) = spider.take() {
                    table = Table::with_draw_profile(
                        previous.game.seed().wrapping_add(1),
                        table.game.draw_profile(),
                    );
                } else if let Some(previous) = free.take() {
                    spider = Some(SpiderTable::new(previous.game.seed().wrapping_add(1)));
                } else {
                    free = Some(FreeTable::new(table.game.seed().wrapping_add(1)));
                }
                victory = Victory::default();
                history_save_failed = false;
                switching = false;
                next_frame().await;
                continue;
            }
            switching = true;
        }
        if switching {
            if is_key_pressed(KeyCode::Escape) {
                switching = false;
            }
            if let Some(spider) = &spider {
                render_spider(spider, keys, confirm, switching, look);
            } else if let Some(free) = &free {
                render_free(free, keys, confirm, switching, look);
            } else {
                render(&table, keys, confirm, mouse, look, &victory);
                if switching {
                    draw_rectangle(0., 626., W, 39., rgb(0x15382f));
                    words(
                        "Start a new FreeCell deal? Press F9 again or Esc to cancel.",
                        30.,
                        651.,
                        21.,
                        rgb(0xf0cd91),
                    );
                }
            }
            next_frame().await;
            continue;
        }
        if let Some(free) = &mut free {
            use KeyCode::*;
            for (index, key) in [F2, F3, F4].into_iter().enumerate() {
                if is_key_pressed(key) {
                    cycle_appearance(&mut look, index);
                }
            }
            let pressed = is_key_pressed;
            let undo = pressed(U)
                || ((is_key_down(LeftControl) || is_key_down(RightControl)) && pressed(Z));
            let action = if undo {
                Some(Action::Undo)
            } else if pressed(R) {
                Some(Action::Restart)
            } else if pressed(N) {
                Some(Action::New)
            } else {
                None
            };
            if pressed(Escape) {
                confirm = None;
                free.cancel();
                free_down = None;
            } else if let Some(action) = action {
                free_command(free, action, &mut confirm);
                free_down = None;
            } else if is_mouse_button_pressed(MouseButton::Left) {
                keys = false;
                if let Some((action, _, _, _)) = BTNS.iter().find(|(a, _, x, w)| {
                    !matches!(a, Action::Auto | Action::Finish)
                        && button_rect(*x, *w).contains(mouse)
                }) {
                    free_command(free, *action, &mut confirm);
                } else if confirm.is_none() {
                    free_down = free_hit(free, mouse).map(|spot| (spot, mouse));
                }
            } else if confirm.is_none() {
                if pressed(Tab) || pressed(Left) || pressed(Right) {
                    keys = true;
                    free_down = None;
                    let shift = is_key_down(LeftShift) || is_key_down(RightShift);
                    free.step(if pressed(Left) || (pressed(Tab) && shift) {
                        -1
                    } else {
                        1
                    });
                } else if pressed(Up) || pressed(Down) {
                    keys = true;
                    free_down = None;
                    free.depth(if pressed(Up) { -1 } else { 1 });
                } else if pressed(Enter) || pressed(Space) {
                    keys = true;
                    free_down = None;
                    free.activate(free.focus);
                } else if is_mouse_button_released(MouseButton::Left) {
                    if let Some((source, origin)) = free_down.take() {
                        if let Some(target) = free_hit(free, mouse) {
                            if source.0 != target.0 && origin.distance(mouse) > 7. {
                                free.transfer(source, target);
                            } else if source.0 == target.0 {
                                free.activate(source);
                            }
                        }
                    }
                }
            }
            render_free(free, keys, confirm, false, look);
            next_frame().await;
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
                || ((is_key_down(LeftControl) || is_key_down(RightControl)) && pressed(Z));
            let action = if undo {
                Some(Action::Undo)
            } else if pressed(R) {
                Some(Action::Restart)
            } else if pressed(N) {
                Some(Action::New)
            } else {
                None
            };
            if pressed(Escape) {
                confirm = None;
                spider.cancel();
                spider_down = None;
            } else if let Some(action) = action {
                spider_command(spider, action, &mut confirm);
                spider_down = None;
            } else if is_mouse_button_pressed(MouseButton::Left) {
                keys = false;
                if let Some((action, _, _, _)) = BTNS.iter().find(|(a, _, x, w)| {
                    !matches!(a, Action::Auto | Action::Finish)
                        && button_rect(*x, *w).contains(mouse)
                }) {
                    spider_command(spider, *action, &mut confirm);
                } else if confirm.is_none() {
                    spider_down = spider_hit(spider, mouse).map(|spot| (spot, mouse));
                }
            } else if confirm.is_none() {
                if pressed(Tab) || pressed(Left) || pressed(Right) {
                    keys = true;
                    spider_down = None;
                    let shift = is_key_down(LeftShift) || is_key_down(RightShift);
                    spider.step(if pressed(Left) || (pressed(Tab) && shift) {
                        -1
                    } else {
                        1
                    });
                } else if pressed(Up) || pressed(Down) {
                    keys = true;
                    spider_down = None;
                    spider.depth(if pressed(Up) { -1 } else { 1 });
                } else if pressed(Enter) || pressed(Space) {
                    keys = true;
                    spider_down = None;
                    spider.activate(spider.focus);
                } else if is_mouse_button_released(MouseButton::Left) {
                    if let Some((source, origin)) = spider_down.take() {
                        if let Some(target) = spider_hit(spider, mouse) {
                            if source.0 != target.0 && origin.distance(mouse) > 7. {
                                spider.transfer(source, target);
                            } else if source.0 == target.0 {
                                spider.activate(source);
                            }
                        }
                    }
                }
            }
            render_spider(spider, keys, confirm, false, look);
            next_frame().await;
            continue;
        }
        let history_key = is_key_pressed(KeyCode::F5);
        if recent.is_some() {
            if history_key || is_key_pressed(KeyCode::Escape) {
                recent = None;
                next_auto = get_time() + 0.22;
            } else {
                victory.update(table.game.is_won(), reduced_motion, false, get_frame_time());
                render(&table, keys, confirm, mouse, look, &victory);
                if let Some(recent) = &recent {
                    render_history(recent);
                }
            }
            next_frame().await;
            continue;
        }
        if history_key && !is_key_pressed(KeyCode::Escape) {
            down = None;
            let loaded = history
                .as_ref()
                .map_err(ToString::to_string)
                .and_then(|store| store.recent().map_err(|error| error.to_string()));
            if let Err(error) = &loaded {
                eprintln!("Could not read local game history: {error}");
            }
            render(&table, keys, confirm, mouse, look, &victory);
            render_history(&loaded);
            recent = Some(loaded);
            next_frame().await;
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
        let skip = is_key_pressed(KeyCode::Escape);
        let celebration_active = victory.active();
        if celebration_active {
            down = None;
        }
        let mut keyboard_handled = false;
        if skip {
            table.autoplay = false;
            table.cancel();
            confirm = None;
            down = None;
            keyboard_handled = true;
        } else if is_key_pressed(KeyCode::U)
            || ((is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
                && is_key_pressed(KeyCode::Z))
        {
            command(&mut table, Action::Undo, &mut confirm);
            keyboard_handled = true;
        } else if is_key_pressed(KeyCode::R)
            || is_key_pressed(KeyCode::N)
            || is_key_pressed(KeyCode::F6)
        {
            command(
                &mut table,
                if is_key_pressed(KeyCode::R) {
                    Action::Restart
                } else if is_key_pressed(KeyCode::F6) {
                    Action::Rules
                } else {
                    Action::New
                },
                &mut confirm,
            );
            keyboard_handled = true;
        } else if board_enabled(confirm, celebration_active)
            && play_keys(
                &mut table,
                is_key_pressed,
                is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
            )
        {
            keyboard_handled = true;
        }
        if keyboard_handled {
            down = None;
            keys = true;
        }
        if !keyboard_handled && is_mouse_button_pressed(MouseButton::Left) {
            keys = false;
            if let Some(index) = (0..3).find(|&index| appearance_rect(index).contains(mouse)) {
                cycle_appearance(&mut look, index);
                down = None;
            } else if let Some((a, _, _, _)) = BTNS
                .iter()
                .chain(std::iter::once(&RULES_BUTTON))
                .find(|(_, _, x, w)| button_rect(*x, *w).contains(mouse))
            {
                if board_enabled(confirm, celebration_active)
                    || !matches!(a, Action::Auto | Action::Finish)
                {
                    command(&mut table, *a, &mut confirm);
                }
                down = None;
            } else if board_enabled(confirm, celebration_active) {
                table.stop_finish();
                down = hit(&table, mouse).map(|s| (s, mouse));
            }
        }
        if !keyboard_handled
            && board_enabled(confirm, celebration_active)
            && is_mouse_button_released(MouseButton::Left)
        {
            if let Some((s, origin)) = down.take() {
                if let Some(end) = hit(&table, mouse) {
                    if origin.distance(mouse) > 7. && !s.same_pile(end) {
                        // Drags transfer an actual face-up source only; never accidentally deal stock.
                        if !matches!(s, Spot::Stock) && !matches!(end, Spot::Stock) {
                            table.selected = None;
                            table.activate(s);
                            if table.selected == Some(s) {
                                table.activate(end);
                            }
                        }
                    } else if s.same_pile(end) {
                        table.activate(s);
                    }
                }
            }
        }
        let now = get_time();
        if keyboard_handled
            || get_last_key_pressed().is_some()
            || is_mouse_button_down(MouseButton::Left)
            || is_mouse_button_released(MouseButton::Left)
            || !board_enabled(confirm, celebration_active)
        {
            next_auto = now + 0.22;
        } else if now >= next_auto && (table.is_finishing() || table.autoplay) {
            if table.is_finishing() {
                table.tick_finish();
            } else {
                table.tick_autoplay();
            }
            next_auto = now + 0.22;
        }
        if let Some(win) = table.observe_win() {
            let saved = history
                .as_ref()
                .map_err(ToString::to_string)
                .and_then(|store| store.record(win).map_err(|error| error.to_string()));
            history_save_failed = saved.is_err();
            unrecorded_win |= history_save_failed;
            if let Err(error) = saved {
                eprintln!("Could not save local game history: {error}");
            }
        }
        victory.update(table.game.is_won(), reduced_motion, skip, get_frame_time());
        render(&table, keys, confirm, mouse, look, &victory);
        if let Some(status) = checkpoint_status {
            checkpoint_message(status);
        }
        if history_save_failed && table.game.is_won() && confirm.is_none() && !victory.active() {
            draw_rectangle(0., 626., W, 39., rgb(0x15382f));
            words(
                "You won! Could not save local history. Your deal is unchanged.",
                30.,
                651.,
                21.,
                rgb(0xf0cd91),
            );
        }
        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_require_confirmation_and_replay_keeps_profile() {
        let mut table = Table::new(42);
        let mut confirm = None;
        table.activate(Spot::Stock);
        let original = table.game.clone();
        command(&mut table, Action::Rules, &mut confirm);
        assert!(confirm == Some(Action::Rules));
        assert_eq!(table.g…1669 tokens truncated…   ));
        }
        let mut table = Self::with_draw_profile(game.seed(), game.draw_profile());
        table.attempt = Attempt::resume_unwon(
            checkpoint.attempt,
            table.attempt.deal(),
            checkpoint.elapsed_ms,
        );
        table.game = game;
        table.timeline = checkpoint.actions;
        table.message = "Saved deal resumed.";
        Ok(table)
    }

    #[cfg(test)]
    pub(crate) fn history_deal(&self) -> Deal {
        self.attempt.deal()
    }

    /// Poll after applying frame input and automatic moves. Undo resets only
    /// the transition detector, not the identity or original statistics.
    pub fn observe_win(&mut self) -> Option<Win> {
        let won = self.game.is_won();
        let was_won = std::mem::replace(&mut self.observed_win, won);
        (won && !was_won).then(|| self.attempt.won(self.game.move_count() as u64))
    }

    pub fn is_finishing(&self) -> bool {
        self.finish_remaining() != 0
    }

    pub fn finish_remaining(&self) -> usize {
        self.finish.len()
    }

    pub fn stop_finish(&mut self) {
        if self.is_finishing() {
            self.finish.clear();
            self.message = "Finish stopped.";
        }
    }

    pub fn toggle_finish(&mut self) {
        if self.is_finishing() {
            self.stop_finish();
        } else if let Some(plan) = self.game.finish_plan() {
            self.finish = plan.into();
            self.autoplay = false;
            self.selected = None;
            self.message = "Finishing. Press Esc or click to stop.";
        } else {
            self.message = "No complete finish available.";
        }
    }

    pub fn tick_finish(&mut self) {
        if let Some(mv) = self.finish.pop_front() {
            if self.apply(mv) {
                self.focus = Spot::numbered(self.focus.ordinal(), &self.game);
            } else {
                self.finish.clear();
                self.message = "Finish stopped: the board has changed.";
            }
        }
    }

    pub fn change_pile(&mut self, step: i32) {
        let n = (self.focus.ordinal() as i32 + step).rem_euclid(13) as usize;
        self.focus = Spot::numbered(n, &self.game);
    }

    pub fn change_depth(&mut self, step: i32) {
        if let Spot::Column(c, i) = self.focus {
            let cards = self.game.column(c);
            if let Some(first) = cards.iter().position(|t| t.face_up) {
                let last = cards.len() - 1;
                self.focus = Spot::Column(
                    c,
                    (i as i32 + step).clamp(first as i32, last as i32) as usize,
                );
            }
        }
    }

    pub fn toggle_autoplay(&mut self) {
        self.stop_finish();
        self.autoplay = !self.autoplay;
        self.selected = None;
        self.message = if self.autoplay {
            "Safe autoplay on."
        } else {
            "Safe autoplay off."
        };
    }

    pub fn tick_autoplay(&mut self) {
        if self.is_finishing() || !self.autoplay || self.selected.is_some() {
            return;
        }
        if let Some(mv) = self.game.safe_foundation_move() {
            if self.apply(mv) {
                self.focus = Spot::numbered(self.focus.ordinal(), &self.game);
                self.message = "Safe card moved to foundation.";
            }
        }
    }

    pub fn quick_move(&mut self) {
        self.stop_finish();
        let spot = self.selected.unwrap_or(self.focus);
        if let Some(mv) = spot
            .source(&self.game)
            .and_then(|src| self.game.foundation_move(src))
        {
            if self.apply(mv) {
                self.selected = None;
                self.focus = Spot::numbered(self.focus.ordinal(), &self.game);
                self.message = "Card moved to foundation.";
            }
        }
    }

    pub fn cancel(&mut self) {
        self.stop_finish();
        self.selected = None;
        self.message = "Selection cleared.";
    }

    pub fn draw(&mut self) {
        self.stop_finish();
        self.selected = None;
        self.message = if self.apply(Move::Draw) {
            "Stock played."
        } else {
            "No cards to draw."
        };
    }

    pub fn undo(&mut self) {
        self.stop_finish();
        self.autoplay = false;
        self.selected = None;
        self.message = if self.game.undo() {
            self.timeline.truncate(self.game.move_count());
            "Move undone."
        } else {
            "Nothing to undo."
        };
        self.focus = Spot::numbered(self.focus.ordinal(), &self.game);
    }

    pub fn activate(&mut self, spot: Spot) {
        self.stop_finish();
        self.focus = spot;
        if spot == Spot::Stock {
            self.draw();
            return;
        }
        let Some(picked) = self.selected else {
            if spot.source(&self.game).is_some() {
                self.selected = Some(spot);
                self.message = "Choose a destination.";
            } else {
                self.message = "No face-up card here.";
            }
            return;
        };
        if picked.same_pile(spot) {
            self.cancel();
            return;
        }
        if let (Some(from), Some(to)) = (picked.source(&self.game), spot.destination()) {
            if self.apply(Move::Transfer { from, to }) {
                self.selected = None;
                self.focus = Spot::numbered(spot.ordinal(), &self.game);
                self.message = "Card moved.";
                return;
            }
        }
        self.message = "Not a legal move. Choose another pile or press Esc.";
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opt_in_undo_and_quick_move() {
        let mut t = Table::new(5);
        t.tick_autoplay();
        t.quick_move(); // Stock focus is never a foundation transfer.
        assert_eq!(t.game.move_count(), 0);
        t.toggle_autoplay();
        t.tick_autoplay();
        assert_eq!(t.game.move_count(), 1);
        t.undo();
        t.tick_autoplay();
        assert_eq!(t.game.move_count(), 0);
        t.activate(Spot::Column(2, 2)); // seed 5: exposed heart ace
        t.change_pile(1);
        t.quick_move();
        assert_eq!(t.game.foundation(Suit::Hearts).len(), 1);
        assert!(t.selected.is_none());
    }
    #[test]
    fn traverses_all_piles_both_ways() {
        let mut t = Table::new(10);
        let mut seen = [false; 13];
        for _ in 0..13 {
            seen[t.focus.ordinal()] = true;
            t.change_pile(1);
        }
        assert!(seen.into_iter().all(|v| v));
        assert_eq!(t.focus, Spot::Stock);
        t.change_pile(-1);
        assert!(matches!(t.focus, Spot::Column(6, _)));
    }
    #[test]
    fn keyboard_stock_undo_and_cancel() {
        let mut t = Table::new(10);
        t.activate(t.focus);
        assert_eq!(t.game.waste().len(), 1);
        t.change_pile(1);
        t.activate(t.focus);
        assert_eq!(t.selected, Some(Spot::Waste));
        t.undo();
        assert_eq!(t.selected, None);
        assert!(t.game.waste().is_empty());
    }
    #[test]
    fn transfer_uses_engine_then_undo_restores_board() {
        for seed in 0..100 {
            let mut t = Table::new(seed);
            for src in 0..7 {
                let i = t.game.column(src).len() - 1;
                for dst in 0..7 {
                    if !t.game.can_apply(Move::Transfer {
                        from: Source::Tableau {
                            column: src,
                            index: i,
                        },
                        to: Destination::Tableau(dst),
                    }) {
                        continue;
                    }
                    let card = t.game.column(src)[i].card;
                    t.activate(Spot::Column(src, i));
                    t.activate(Spot::Column(dst, 0));
                    assert_eq!(t.selected, None);
                    assert_eq!(t.game.column(dst).last().unwrap().card, card);
                    t.undo();
                    assert_eq!(t.game.column(src)[i].card, card);
                    return;
                }
            }
        }
        panic!("no move on any test deal");
    }

    fn replay_known_deal(stop_when_finishable: bool) -> Table {
        let mut table = Table::new(5);
        // Replay the shared winning deal using only actions exposed in the keyboard UI.
        for token in
            include_str!("../../solgame-core/tests/fixtures/seed-5.replay").split_whitespace()
        {
            if stop_when_finishable && table.game.finish_plan().is_some_and(|p| p.len() >= 2) {
                return table;
            }
            if token == "D" {
                table.draw();
                continue;
            }
            let (src, dst) = token.split_once('>').unwrap();
            let position = |name: &str| -> usize {
                match name {
                    "W" => 1,
                    "C" => 2,
                    "D" => 3,
                    "H" => 4,
                    "S" => 5,
                    column => 5 + column.parse::<usize>().unwrap(),
                }
            };
            let (pile, index) = src.split_once('.').map_or((src, None), |(p, i)| {
                (p, Some(i.parse::<usize>().unwrap() - 1))
            });
            while table.focus.ordinal() != position(pile) {
                table.change_pile(1);
            }
            if let Spot::Column(c, _) = table.focus {
                let top = table.game.column(c).len() - 1;
                // Down and up on an active column are the only way to choose the substack.
                for _ in 0..top {
                    table.change_depth(1);
                }
                for _ in index.unwrap_or(top)..top {
                    table.change_depth(-1);
                }
            }
            table.activate(table.focus);
            assert!(table.selected.is_some(), "unselectable source at {token}");
            while table.focus.ordinal() != position(dst) {
                table.change_pile(1);
            }
            table.activate(table.focus);
            assert_eq!(table.selected, None, "transfer rejected at {token}");
        }
        assert!(!stop_when_finishable, "no finishable position found");
        table
    }

    #[test]
    fn draw_three_save_resume_keeps_board_undo_time_and_attempt_id() -> io::Result<()> {
        let mut table = Table::with_draw_profile(42, DrawProfile::Three);
        table.draw();
        table.draw();
        table.undo();
        let checkpoint = table.checkpoint()?;
        assert_eq!(checkpoint.actions, vec![SavedAction::Klondike(Move::Draw)]);
        let dir = std::env::temp_dir().join(format!(
            "solgame-checkpoint-table-{}-{:?}",
            std::process::id(),
            checkpoint.attempt
        ));
        let path = dir.join("checkpoint");
        let store = Store::new(path.clone());
        let history = History::new(dir.join("history"));
        store.save(&checkpoint)?;
        let mut resumed = Table::resume(&store, &history)?;
        assert_eq!(resumed.game, table.game);
        assert_eq!(resumed.checkpoint()?.attempt, checkpoint.attempt);
        assert!(resumed.checkpoint()?.elapsed_ms >= checkpoint.elapsed_ms);
        resumed.undo();
        assert_eq!(
            resumed.game,
            Game::with_draw_profile(42, DrawProfile::Three)
        );
        assert!(resumed.checkpoint()?.actions.is_empty());
        assert_ne!(
            Table::with_draw_profile(42, DrawProfile::Three)
                .checkpoint()?
                .attempt,
            checkpoint.attempt
        );
        std::fs::remove_file(path)?;
        std::fs::remove_dir(dir)
    }

    #[test]
    fn complete_known_deal_via_keyboard_controls() {
        let mut table = replay_known_deal(false);
        assert!(table.game.is_won());
        let win = table.observe_win().unwrap();
        assert_eq!(win.deal.seed, 5);
        assert_eq!(win.deal.variant, Variant::KlondikeDrawOne);
        assert_eq!(win.moves, table.game.move_count() as u64);
        assert_eq!(table.observe_win(), None);
        assert!(table.checkpoint().is_err());
        table.undo();
        assert!(table.checkpoint().is_err());
        assert_eq!(table.observe_win(), None);
        table.toggle_finish();
        table.tick_finish();
        assert_eq!(table.observe_win(), Some(win));
        let mut replay = replay_known_deal(false);
        assert_ne!(replay.observe_win().unwrap().attempt, win.attempt);
    }

    #[test]
    fn finish_is_explicit_steps_once_and_stays_stopped_after_manual_input() {
        let mut table = replay_known_deal(true);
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
}
