//! Draw the Spider board, stock-row and opening deals, and its status.

use crate::{
    appearance::Appearance,
    art::{rgb, words},
    board_render, card_overview, chrome,
    deal_motion::DealMotion,
    drop_targets, held, mode_button_with_persistence, pile_help, pointer, run_clear, said, shell,
    spider_hit,
    spider_table::{self, SpiderTable, Spot as SpiderSpot},
    toolbar,
    variant::Variant as CatalogVariant,
    Action, AutoIndicator,
};
use macroquad::prelude::{get_time, Rect};
use solgame_app::{board::Zone, generic_board::GenericBoard, stock_display::StockAmounts};
use solgame_core::engine::ZoneRole;

pub(crate) fn spider_stock_rect(table: &SpiderTable) -> Rect {
    table.layout().slot(Zone::Stock).expect("Spider stock")
}

pub(crate) fn render_spider(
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
