//! Draw the Klondike table, including the waste fan and victory cascade.

use crate::{
    appearance::Appearance,
    art::{centered, face_themed, pip, rgb, words},
    board_render, card_overview, chrome,
    deal_motion::DealMotion,
    drop_targets, held, hit, mode_button, pile_help, pointer, said, shell, slot, toolbar,
    variant::Variant as CatalogVariant,
    victory::Victory,
    view_options, waste_count, waste_rect, waste_top, Action, AutoIndicator, CH, CW, LAYOUT, TOP,
};
use macroquad::prelude::WHITE;
use solgame_app::{
    board::Zone,
    generic_board::GenericBoard,
    stock_display::StockAmounts,
    table::{Spot, Table},
};
use solgame_core::{
    engine::{ZoneId, ZoneRole},
    DrawProfile, KlondikeLayout, Suit,
};

pub(crate) fn render(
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
