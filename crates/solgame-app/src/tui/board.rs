//! Where every card lies in terminal cells, and drawing it there.
//!
//! The piles come from [`GenericBoard`], as in the window, so no game needs
//! anything of its own here. Only the distances are made to fit whole cells.
use crate::rank::rank_label;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};
use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
};
use solgame_core::{
    engine::{Action, RuleGame, ZoneId, ZoneRole},
    Card, Suit,
};

pub const FELT: Color = Color::Indexed(22);
const PAPER: Color = Color::Indexed(255);
/// Not the terminal's own black, which is grey in bold.
pub const BLACK: Color = Color::Indexed(16);
const FOCUS: Color = Color::Indexed(220);
pub(super) const HELD: Color = Color::Indexed(117);
pub(super) const HINT: Color = Color::Indexed(213);
/// A card's width, and the distance to the one beside it.
const WIDTH: i32 = 5;
const PITCH: f32 = 6.;

/// How much room the cards take. The first that fits the terminal is used.
#[derive(Clone, Copy)]
struct Density {
    height: i32,
    /// Keep the window's distances between rows of piles.
    airy: bool,
    /// Show the hidden cards of a column as one, with their number.
    squeezed: bool,
}

const DENSITIES: [Density; 6] = {
    const fn density(height: i32, airy: bool, squeezed: bool) -> Density {
        Density {
            height,
            airy,
            squeezed,
        }
    }
    [
        density(4, true, false),
        density(3, true, false),
        density(3, false, false),
        density(3, false, true),
        density(2, false, true),
        density(1, false, true),
    ]
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Look {
    Empty,
    /// This many hidden cards.
    Back(usize),
    Face(Card),
}

/// A card or an empty pile, at the place of its upper left corner.
#[derive(Clone, Copy, Debug)]
struct Placed {
    spot: Spot,
    /// The lowest card of the pile that this one stands for.
    low: usize,
    x: i32,
    y: i32,
    look: Look,
    /// Another card of the last draw lies on it, so it cannot be picked up.
    beneath: bool,
}

pub struct Board {
    placed: Vec<Placed>,
    size: (i32, i32),
    height: i32,
    width: i32,
    /// Where the table's corner lies on the screen; negative when scrolled.
    origin: (i32, i32),
    area: Rect,
}

/// The actual cell projection of the table (for stale-input rejection).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Projection {
    area: Rect,
    origin: (i32, i32),
    size: (i32, i32),
    width: i32,
    height: i32,
}

/// A presentation-only gesture, never an engine move. Source cards stay in
/// their original piles until the controller accepts the release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct DragPreview {
    pub zone: ZoneId,
    pub first: usize,
    pub last: usize,
    pub origin: (u16, u16),
    pub pointer: (u16, u16),
}

impl DragPreview {
    pub(super) fn carries(self, spot: Spot) -> bool {
        spot.zone == self.zone && (self.first..=self.last).contains(&spot.index)
    }
}

/// What a pile shows, as distances from its slot.
fn cards(game: &RuleGame, board: &GenericBoard, zone: ZoneId, squeezed: bool) -> Vec<Placed> {
    let pile = game.zone(zone);
    let placed = |low, index, y, look| Placed {
        spot: Spot { zone, index },
        low,
        x: 0,
        y,
        look,
        beneath: false,
    };
    let look = |index: usize| match pile[index].face_up {
        true => Look::Face(pile[index].card),
        false => Look::Back(1),
    };
    if pile.is_empty() {
        let shown = board.shows_empty(game, zone);
        return shown
            .then(|| placed(0, 0, 0, Look::Empty))
            .into_iter()
            .collect();
    }
    if !board.fanned(game, zone) {
        let last = pile.len() - 1;
        if game.spec().first_of(ZoneRole::Waste) == Some(zone) {
            let first = pile.len() - game.waste_fan().clamp(1, pile.len());
            return (first..pile.len())
                .map(|i| Placed {
                    beneath: i != last,
                    ..placed(
                        if i == first { 0 } else { i },
                        i,
                        (i - first) as i32,
                        look(i),
                    )
                })
                .collect();
        }
        return vec![match look(last) {
            Look::Back(_) => placed(0, last, 0, Look::Back(pile.len())),
            face => placed(0, last, 0, face),
        }];
    }
    let mut shown: Vec<Placed> = Vec::new();
    for index in 0..pile.len() {
        let y = shown.len() as i32;
        match (shown.last_mut(), look(index)) {
            (
                Some(Placed {
                    look: Look::Back(n),
                    spot,
                    ..
                }),
                Look::Back(_),
            ) if squeezed => {
                *n += 1;
                spot.index = index;
            }
            (_, look) => shown.push(placed(index, index, y, look)),
        }
    }
    shown
}

fn lay_out(game: &RuleGame, board: &GenericBoard, density: Density) -> (Vec<Placed>, (i32, i32)) {
    struct Pile {
        slot: solgame_app::geometry::Rect,
        x: i32,
        y: i32,
        cards: Vec<Placed>,
    }
    let mut piles: Vec<Pile> = board
        .draw_order(game)
        .into_iter()
        .filter_map(|zone| {
            Some(Pile {
                slot: board.slot(zone)?,
                x: 0,
                y: 0,
                cards: cards(game, board, zone, density.squeezed),
            })
        })
        .collect();
    let slots: Vec<_> = piles.iter().map(|pile| pile.slot).collect();
    // Piles side by side never touch; all other distances follow the closest two.
    let beside = slots.iter().flat_map(|a| {
        slots.iter().filter_map(move |b| {
            let apart = b.x - a.x;
            (apart >= a.w * 0.9 && a.y < b.bottom() && b.y < a.bottom()).then_some(apart)
        })
    });
    let closest = beside.fold(f32::MAX, f32::min);
    let left = slots.iter().map(|slot| slot.x).fold(f32::MAX, f32::min);
    let top = slots.iter().map(|slot| slot.y).fold(f32::MAX, f32::min);
    for pile in &mut piles {
        let unit = if closest == f32::MAX {
            pile.slot.w
        } else {
            closest
        };
        pile.x = ((pile.slot.x - left) / unit * PITCH).round() as i32;
    }
    spread_waste(
        game,
        &mut piles
            .iter_mut()
            .map(|p| (p.x, p.slot, &mut p.cards))
            .collect::<Vec<_>>(),
    );

    // Rows from the top. Each lies below what is above it in the window.
    let mut order: Vec<usize> = (0..piles.len()).collect();
    order.sort_by(|&a, &b| piles[a].slot.y.total_cmp(&piles[b].slot.y));
    let mut done = 0;
    let mut row = 0;
    while done < order.len() {
        let first = piles[order[done]].slot;
        let band = order[done..]
            .iter()
            .take_while(|&&i| piles[i].slot.y - first.y < first.h * 0.08)
            .count();
        if density.airy {
            row = row.max(((first.y - top) / first.h * density.height as f32).round() as i32);
        }
        let (above, rest) = order.split_at(done);
        for &pile in &rest[..band] {
            let pile = &piles[pile];
            for over in above.iter().map(|&i| &piles[i]) {
                if over.cards.is_empty() || (over.x - pile.x).abs() >= WIDTH {
                    continue;
                }
                let covers = over.slot.y + over.slot.h * 0.9 > pile.slot.y;
                let fan = over.cards.iter().map(|card| card.y).max().unwrap_or(0);
                let step = if covers { 1 } else { fan + density.height };
                row = row.max(over.y + step);
            }
        }
        for &pile in &rest[..band] {
            piles[pile].y = row;
        }
        done += band;
    }
    let placed: Vec<Placed> = piles
        .iter()
        .flat_map(|pile| {
            pile.cards.iter().map(|card| Placed {
                x: card.x + pile.x,
                y: card.y + pile.y,
                ..*card
            })
        })
        .collect();
    let far = |at: fn(&Placed) -> i32| placed.iter().map(at).max().unwrap_or(0);
    let size = (far(|p| p.x) + WIDTH, far(|p| p.y) + density.height);
    (placed, size)
}

/// Lay the cards of the last draw side by side where there is room for them.
fn spread_waste(
    game: &RuleGame,
    piles: &mut [(i32, solgame_app::geometry::Rect, &mut Vec<Placed>)],
) {
    /// Shows the corner of a Ten.
    const STEP: i32 = 4;
    let Some(waste) = game.spec().first_of(ZoneRole::Waste) else {
        return;
    };
    let is_waste = |cards: &[Placed]| cards.first().is_some_and(|card| card.spot.zone == waste);
    let Some(at) = piles.iter().position(|(_, _, cards)| is_waste(cards)) else {
        return;
    };
    let (x, slot, _) = piles[at];
    let next = piles
        .iter()
        .filter(|(other, s, _)| *other > x && s.y < slot.bottom() && slot.y < s.bottom())
        .map(|(other, ..)| *other)
        .min();
    let fan = &mut piles[at].2;
    // Three cards always get the same places, however many are left.
    let covered = i32::from(game.cards_per_draw().max(1) - 1).max(fan.len() as i32 - 1);
    if next.is_none_or(|next| x + STEP * covered + WIDTH < next) {
        for (i, card) in fan.iter_mut().enumerate() {
            (card.x, card.y) = (i as i32 * STEP, 0);
        }
    }
}

/// The cards that a hint moves, and the piles they go to.
fn hinted(game: &RuleGame, hint: Option<Action>) -> Vec<Spot> {
    let from = |zone: ZoneId, count: usize| {
        let len = game.zone(zone).len();
        (len.saturating_sub(count.max(1))..len.max(1)).map(move |index| Spot { zone, index })
    };
    match hint {
        None => Vec::new(),
        Some(Action::Move {
            from: a, count, to, ..
        })
        | Some(Action::CompoundMove { from: a, count, to }) => {
            from(a, count.into()).chain(from(to, 1)).collect()
        }
        Some(Action::ExtractBuried { from: a, index, to }) => {
            let buried = Spot {
                zone: a,
                index: index.into(),
            };
            let target = (a != to).then(|| from(to, 1)).into_iter().flatten();
            target.chain([buried]).collect()
        }
        Some(Action::Pair(a, b)) => from(a, 1).chain(from(b, 1)).collect(),
        Some(Action::RemoveGroup(slots)) => {
            slots.as_slice().iter().flat_map(|&z| from(z, 1)).collect()
        }
        Some(Action::Remove(zone) | Action::TurnLastReserve(zone) | Action::TurnUp(zone)) => {
            from(zone, 1).collect()
        }
        Some(Action::Draw | Action::DealRow | Action::Fill | Action::Redeal) => {
            let stock = game.spec().first_of(ZoneRole::Stock);
            stock.into_iter().flat_map(|zone| from(zone, 1)).collect()
        }
    }
}

impl Board {
    /// The table as large as `area` allows, scrolled to the focus if it must be.
    pub fn new(table: &GenericTable, area: Rect) -> Self {
        Self::scaled(table, area, 1)
    }

    /// The shared layout chooses the largest complete board when possible.
    /// Unlike text, pixels must keep a recognisable face even when scrolling.
    #[cfg(feature = "tui-graphics")]
    pub(super) fn graphical(table: &GenericTable, area: Rect) -> Self {
        let game = &table.game;
        let geometry = GenericBoard::for_game(game);
        let room = (i32::from(area.width), i32::from(area.height));
        let mut best = None;
        for &density in DENSITIES.iter().filter(|d| d.height >= 3) {
            let (placed, size) = lay_out(game, &geometry, density);
            if let Some(scale) = (1..=4)
                .rev()
                .find(|&scale| size.0 * scale <= room.0 && size.1 * scale <= room.1)
            {
                if best
                    .as_ref()
                    .is_none_or(|(old_scale, _, _, _)| scale > *old_scale)
                {
                    best = Some((scale, density.height, placed, size));
                }
                if scale == 4 {
                    break;
                }
            }
        }
        let (scale, height, placed, size) = best.unwrap_or_else(|| {
            // Never squash a graphical card into an unreadable strip just to fit.
            // Scroll to the focused pile, exactly as the text board already does.
            let density = DENSITIES[3];
            let (placed, size) = lay_out(game, &geometry, density);
            (1, density.height, placed, size)
        });
        Self::placed(table, area, scale, height, placed, size)
    }

    fn scaled(table: &GenericTable, area: Rect, scale: i32) -> Self {
        let game = &table.game;
        let geometry = GenericBoard::for_game(game);
        let mut layouts = DENSITIES
            .iter()
            .map(|&density| (density.height, lay_out(game, &geometry, density)));
        let fitting = layouts.find(|(_, (_, size))| size.1 * scale <= i32::from(area.height));
        let (height, (placed, size)) = fitting.unwrap_or_else(|| {
            let last = DENSITIES[DENSITIES.len() - 1];
            (last.height, lay_out(game, &geometry, last))
        });
        Self::placed(table, area, scale, height, placed, size)
    }

    fn placed(
        table: &GenericTable,
        area: Rect,
        scale: i32,
        height: i32,
        mut placed: Vec<Placed>,
        size: (i32, i32),
    ) -> Self {
        let room = (i32::from(area.width), i32::from(area.height));
        let size = (size.0 * scale, size.1 * scale);
        for card in &mut placed {
            card.x *= scale;
            card.y *= scale;
        }
        let focus = placed.iter().rev().find(|card| card.covers(table.focus));
        let focus = focus.map_or((0, 0), |card| (card.x, card.y));
        let scroll = |room: i32, size: i32, at: i32| {
            if size <= room {
                (room - size) / 2
            } else {
                (room / 2 - at).clamp(room - size, 0)
            }
        };
        let down = scroll(room.1, size.1, focus.1);
        Self {
            origin: (
                i32::from(area.x) + scroll(room.0, size.0, focus.0),
                // A table that fits stays at the top, so that it does not jump
                // up and down as its columns grow.
                i32::from(area.y) + down.min(0),
            ),
            placed,
            size,
            height: height * scale,
            width: WIDTH * scale,
            area,
        }
    }

    pub(super) fn projection(&self) -> Projection {
        Projection {
            area: self.area,
            origin: self.origin,
            size: self.size,
            width: self.width,
            height: self.height,
        }
    }

    /// Whether some of the table is out of sight.
    pub fn is_cut(&self) -> bool {
        self.size.0 > self.area.width.into() || self.size.1 > self.area.height.into()
    }

    /// The card or empty pile at a place on the screen.
    pub fn hit(&self, column: u16, row: u16) -> Option<Spot> {
        if !self.area.contains((column, row).into()) {
            return None;
        }
        let (x, y) = (
            i32::from(column) - self.origin.0,
            i32::from(row) - self.origin.1,
        );
        let mut cards = self.placed.iter().rev();
        cards
            .find(|card| {
                (card.x..card.x + self.width).contains(&x)
                    && (card.y..card.y + self.height).contains(&y)
            })
            .filter(|card| !card.beneath)
            .map(|card| card.spot)
    }

    pub fn draw(
        &self,
        table: &GenericTable,
        hint: Option<Action>,
        drag: Option<DragPreview>,
        buffer: &mut Buffer,
    ) {
        buffer.set_style(self.area, Style::new().bg(FELT));
        for (card, mark) in self.marked(table, hint, drag) {
            self.draw_card(table, card, mark, buffer);
        }
    }

    fn marked<'a>(
        &'a self,
        table: &'a GenericTable,
        hint: Option<Action>,
        drag: Option<DragPreview>,
    ) -> impl Iterator<Item = (&'a Placed, Option<Color>)> + 'a {
        let hinted = hinted(&table.game, hint);
        let target = drag.and_then(|drag| {
            self.hit(drag.pointer.0, drag.pointer.1)
                .filter(|to| to.zone != drag.zone)
        });
        self.placed.iter().map(move |card| {
            let zone = card.spot.zone;
            let held = table
                .selected
                .is_some_and(|held| held.zone == zone && card.spot.index >= held.index)
                || table.group_selection().contains(&zone)
                || drag.is_some_and(|d| d.carries(card.spot));
            let mark = if held {
                Some(HELD)
            } else if target.is_some_and(|spot| card.covers(spot)) {
                Some(HINT)
            } else if card.covers(table.focus) {
                Some(FOCUS)
            } else {
                hinted.iter().any(|&spot| card.covers(spot)).then_some(HINT)
            };
            (card, mark)
        })
    }

    /// A snapshot of exactly what the terminal may show, in draw order.
    /// Hidden cards never include the concealed rank or suit.
    #[cfg(feature = "tui-graphics")]
    pub(super) fn picture(
        &self,
        table: &GenericTable,
        hint: Option<Action>,
        drag: Option<DragPreview>,
    ) -> Picture {
        let mut picture = Picture {
            area: self.area,
            width: self.width,
            height: self.height,
            cards: self
                .marked(table, hint, drag)
                .map(|(card, mark)| Visual {
                    spot: card.spot,
                    x: self.origin.0 + card.x - i32::from(self.area.x),
                    y: self.origin.1 + card.y - i32::from(self.area.y),
                    look: card.look,
                    empty_card: if card.look == Look::Empty {
                        table.game.awaited(card.spot.zone).and_then(|vacancy| {
                            Some(Card {
                                suit: vacancy.suit?,
                                rank: vacancy.rank?,
                            })
                        })
                    } else {
                        None
                    },
                    label: match card.look {
                        Look::Back(count) if count > 1 => count.to_string(),
                        Look::Empty => empty_label(&table.game, card.spot.zone),
                        _ => String::new(),
                    },
                    mark,
                })
                .collect(),
        };
        if let Some(drag) = drag {
            let dx = i32::from(drag.pointer.0) - i32::from(drag.origin.0);
            let dy = i32::from(drag.pointer.1) - i32::from(drag.origin.1);
            // The moving picture is not a target. Hit testing deliberately
            // uses the unchanged board beneath it. Never synthesize faces.
            let mut lifted: Vec<_> = picture
                .cards
                .iter()
                .filter(|card| drag.carries(card.spot))
                .cloned()
                .collect();
            for card in &mut lifted {
                card.x += dx;
                card.y += dy;
                card.mark = Some(HELD);
            }
            picture.cards.extend(lifted);
        }
        picture
    }

    fn draw_card(
        &self,
        table: &GenericTable,
        card: &Placed,
        mark: Option<Color>,
        buffer: &mut Buffer,
    ) {
        let (label, body, mut style) = match card.look {
            Look::Empty => (
                empty_label(&table.game, card.spot.zone),
                ' ',
                Style::new().bg(FELT).fg(Color::Indexed(108)),
            ),
            Look::Back(count) => (
                if count > 1 {
                    count.to_string()
                } else {
                    String::new()
                },
                '░',
                Style::new().bg(Color::Indexed(25)).fg(Color::Indexed(153)),
            ),
            Look::Face(face) => (
                card_label(face),
                ' ',
                Style::new().bg(PAPER).fg(Color::Indexed(244)),
            ),
        };
        if let Some(color) = mark {
            style = style.bg(color).fg(BLACK);
        }
        let mut ink = style.add_modifier(Modifier::BOLD);
        if let Look::Face(face) = card.look {
            let red = face.suit.is_red();
            ink = ink.fg(if red { Color::Indexed(160) } else { BLACK });
        }
        let mut put = |x: i32, y: i32, symbol: char, style: Style| {
            let (x, y) = (self.origin.0 + card.x + x, self.origin.1 + card.y + y);
            let inside = |at: i32| u16::try_from(at).ok();
            if let (Some(x), Some(y)) = (inside(x), inside(y)) {
                if self.area.contains((x, y).into()) {
                    buffer[(x, y)].set_char(symbol).set_style(style);
                }
            }
        };
        for y in 0..self.height {
            let last = y > 0 && y + 1 == self.height;
            let (left, middle, right) = match (y, last) {
                (0, _) => ('╭', '─', '╮'),
                (_, true) => ('╰', '─', '╯'),
                _ => ('│', body, '│'),
            };
            put(0, y, left, style);
            for x in 1..self.width - 1 {
                put(x, y, middle, style);
            }
            put(self.width - 1, y, right, style);
        }
        for (x, symbol) in label.chars().take(self.width as usize - 2).enumerate() {
            put(x as i32 + 1, 0, symbol, ink);
        }
        if let (Look::Face(face), true) = (card.look, self.height > 2) {
            if !face.is_joker() {
                put(self.width / 2, 1, suit_symbol(face.suit), ink);
            }
        }
    }
}

impl Placed {
    /// Whether this shows the card at `spot`.
    fn covers(&self, spot: Spot) -> bool {
        self.spot.zone == spot.zone && (self.low..=self.spot.index).contains(&spot.index)
    }
}

fn suit_symbol(suit: Suit) -> char {
    match suit {
        Suit::Clubs => '♣',
        Suit::Diamonds => '♦',
        Suit::Hearts => '♥',
        Suit::Spades => '♠',
    }
}

pub(super) fn card_label(card: Card) -> String {
    if card.is_joker() {
        return "Jok".into();
    }
    format!(
        "{}{}",
        rank_label(card.rank.value()),
        suit_symbol(card.suit)
    )
}

/// The card that an empty pile waits for.
fn empty_label(game: &RuleGame, zone: ZoneId) -> String {
    let Some(vacancy) = game.awaited(zone) else {
        return String::new();
    };
    let rank = vacancy.rank.map_or("", |rank| rank_label(rank.value()));
    let suit = vacancy.suit.map(suit_symbol);
    format!("{rank}{}", suit.map(String::from).unwrap_or_default())
}

#[cfg(feature = "tui-graphics")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Visual {
    pub spot: Spot,
    pub x: i32,
    pub y: i32,
    pub look: Look,
    pub empty_card: Option<Card>,
    pub label: String,
    pub mark: Option<Color>,
}

#[cfg(feature = "tui-graphics")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Picture {
    pub area: Rect,
    pub width: i32,
    pub height: i32,
    pub cards: Vec<Visual>,
}
