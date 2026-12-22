//! Draw the FreeCell table, opening deal, supermoves, and victory cascade.

use crate::{
    appearance::Appearance,
    art::{face_themed, pip, rgb, words},
    board_render, card_overview, chrome,
    deal_motion::DealMotion,
    drop_targets, free_hit, held, mode_button, pile_help, pointer, said, shell, toolbar,
    variant::Variant as CatalogVariant,
    victory::{self, Victory},
    view_options, viewport, Action, AutoIndicator, CH, CW, TOP,
};
use macroquad::prelude::{Rect, WHITE};
use solgame_app::{
    board::Zone,
    freecell_table::{FreeTable, Spot as FreeSpot},
    generic_board::GenericBoard,
    stock_display::StockAmounts,
};
use solgame_core::{
    engine::{ZoneId, ZoneRole},
    Suit,
};

pub(crate) fn freecell_cell_rank(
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

pub(crate) fn free_victory_rect(
    layout: solgame_app::board::BoardLayout,
    card: &victory::FlyingCard,
) -> Rect {
    let mut origin = layout
        .slot(Zone::Foundation(Suit::ALL[card.foundation]))
        .expect("FreeCell foundation");
    origin.x += card.dx * origin.w;
    origin.y += card.dy * origin.h;
    origin
}

pub(crate) fn render_free(
    table: &FreeTable,
    keys: bool,
    confirm: Option<Action>,
    switching: bool,
    look: Appearance,
    motion: DealMotion,
    victory: &Victory,
) {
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

pub(crate) fn free_supermove_rect(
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
