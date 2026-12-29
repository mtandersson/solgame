//! Short spoken-style sentences for focus changes and moves (#461, part of #183).
//!
//! The text is plain, renderer-free and read-only: it never touches the rules.
//! It feeds the status bar today and is the one place a screen reader bridge
//! (a live region, or speech) would take its words from later. Concealed cards
//! are never named, so announcing a pile cannot leak a face-down rank.
use solgame_core::engine::{
    Action, CardColour, CardState, Event, Game as _, Layout, RuleGame, Vacancy, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank, Suit};

pub fn rank_name(rank: Rank) -> &'static str {
    match rank {
        Rank::Ace => "Ace",
        Rank::Two => "Two",
        Rank::Three => "Three",
        Rank::Four => "Four",
        Rank::Five => "Five",
        Rank::Six => "Six",
        Rank::Seven => "Seven",
        Rank::Eight => "Eight",
        Rank::Nine => "Nine",
        Rank::Ten => "Ten",
        Rank::Jack => "Jack",
        Rank::Queen => "Queen",
        Rank::King => "King",
        Rank::Joker => "Joker",
    }
}

pub fn suit_name(suit: Suit) -> &'static str {
    match suit {
        Suit::Clubs => "clubs",
        Suit::Diamonds => "diamonds",
        Suit::Hearts => "hearts",
        Suit::Spades => "spades",
    }
}

/// "Seven of hearts".
pub fn card_name(card: Card) -> String {
    if card.is_joker() {
        return if card.suit.is_red() {
            "Red joker"
        } else {
            "Black joker"
        }
        .into();
    }
    format!("{} of {}", rank_name(card.rank), suit_name(card.suit))
}

/// Where a zone is, in words: "column 3", "hearts foundation", "free cell 2".
pub fn zone_phrase(game: &RuleGame, zone: ZoneId) -> String {
    let spec = game.spec();
    let Some(z) = spec.zones.get(zone.index()) else {
        return "unknown pile".into();
    };
    let ordinal = spec
        .zones_of(z.role)
        .iter()
        .position(|&id| id == zone)
        .map_or(1, |i| i + 1);
    let many = spec.zones_of(z.role).len() > 1;
    let numbered = |word: &str| {
        if many {
            format!("{word} {ordinal}")
        } else {
            word.to_owned()
        }
    };
    match z.role {
        // In a grid of cards the place has to be easy to find again.
        ZoneRole::Tableau
            if spec.is_memory()
                || spec.compaction.is_some()
                || spec.hands.is_some_and(|h| h.rounds.is_none()) =>
        {
            format!("row {}, card {}", z.grid.1 + 1, z.grid.0 + 1)
        }
        ZoneRole::Tableau if spec.hands.is_some() => format!("hand card {ordinal}"),
        ZoneRole::Cell if spec.hands.is_some() => format!("crib card {ordinal}"),
        ZoneRole::Tableau => format!("column {ordinal}"),
        ZoneRole::Foundation => z.fixed_suit.map_or_else(
            || numbered("foundation"),
            |s| {
                // Two decks give each suit two homes; number those.
                let twins: Vec<_> = spec
                    .zones_of(z.role)
                    .into_iter()
                    .filter(|id| spec.zones[id.index()].fixed_suit == Some(s))
                    .collect();
                let name = format!("{} foundation", suit_name(s));
                match twins.iter().position(|&id| id == zone) {
                    Some(at) if twins.len() > 1 => format!("{name} {}", at + 1),
                    _ => name,
                }
            },
        ),
        ZoneRole::Waste => numbered("waste"),
        ZoneRole::Stock => numbered("stock"),
        ZoneRole::Cell if z.opens_after.is_some() => "pocket".to_owned(),
        ZoneRole::Cell => numbered("free cell"),
        ZoneRole::Reserve => numbered("reserve"),
        ZoneRole::Discard if spec.jokers > 0 => "joker pile".to_owned(),
        ZoneRole::Discard => numbered("discard pile"),
        ZoneRole::Pyramid => format!("pyramid card {ordinal}"),
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// What an empty pile takes, in words: "the ace of spades", "any king". `None`
/// when it takes any card, which needs no saying.
fn vacancy_phrase(vacancy: Vacancy) -> Option<String> {
    let rank = |rank| rank_name(rank).to_lowercase();
    match (vacancy.rank, vacancy.suit) {
        (Some(r), Some(suit)) => Some(format!("the {} of {}", rank(r), suit_name(suit))),
        (Some(r), None) if vacancy.or.is_some() => {
            let other = vacancy.or.map(rank)?;
            Some(format!("any {} or {other}", rank(r)))
        }
        (Some(r), None) => Some(match vacancy.colour {
            Some(CardColour::Red) => format!("any red {}", rank(r)),
            Some(CardColour::Black) => format!("any black {}", rank(r)),
            None => format!("any {}", rank(r)),
        }),
        (None, Some(suit)) => Some(format!("any of the {}", suit_name(suit))),
        (None, None) => None,
    }
}

/// A pile as a whole, for looking around the table: its place and its cards.
/// The cards that are turned down are only counted.
pub fn pile_phrase(game: &RuleGame, zone: ZoneId) -> String {
    let cards = game.zone(zone);
    let stock = game.spec().zones[zone.index()].role == ZoneRole::Stock;
    let text = focus_phrase(game, zone, cards.len(), false);
    if cards.is_empty() || stock {
        return text;
    }
    let place = text.trim_end_matches(", empty");
    let count = plural(cards.len(), "card", "cards");
    match cards.iter().filter(|card| !card.face_up).count() {
        0 => format!("{place}, {count}"),
        down => format!("{place}, {count}, {down} face down"),
    }
}

/// Every hint in turn, best first.
pub fn all_hints_phrase(game: &RuleGame, hints: &[Action]) -> String {
    let moves: Vec<_> = hints
        .iter()
        .map(|&hint| hint_words(game, hint).unwrap_or_else(|| action_words(game, hint)))
        .collect();
    let count = plural(moves.len(), "hint", "hints");
    format!("{count}: {}.", moves.join("; "))
}

/// A hint that [`hint_words`] has no words for: it is about hidden cards, about the
/// stock, or about more than the last cards of its piles.
fn action_words(game: &RuleGame, hint: Action) -> String {
    let open = |zone: ZoneId, index: usize| {
        let card = game.zone(zone).get(index).filter(|card| card.face_up);
        let name = card.map_or_else(|| "a face-down card".into(), |card| card_name(card.card));
        format!("{name} from {}", zone_phrase(game, zone))
    };
    let last = |zone: ZoneId| open(zone, game.zone(zone).len().saturating_sub(1));
    match hint {
        Action::Draw | Action::DealRow => "use the stock".into(),
        Action::Fill => "fill the grid".into(),
        Action::Redeal => "redeal".into(),
        Action::RemoveGroup(group) => {
            let cards: Vec<_> = group.as_slice().iter().map(|&zone| last(zone)).collect();
            cards.join(" and ")
        }
        Action::ExtractBuried { from, index, to } => {
            let card = open(from, index.into());
            format!("{card} to {}", zone_phrase(game, to))
        }
        Action::TurnLastReserve(zone) | Action::TurnUp(zone) => {
            format!("turn up a card, {}", zone_phrase(game, zone))
        }
        Action::Move { from, to, count } | Action::CompoundMove { from, to, count } => {
            let first = game.zone(from).len().saturating_sub(count.into());
            format!("{} to {}", open(from, first), zone_phrase(game, to))
        }
        Action::Pair(a, b) => format!("{} and {}", last(a), last(b)),
        Action::Remove(zone) => last(zone),
    }
}

/// Which cards a hint points at. The arrow on the screen shows the same, and
/// neither tells what lies face down.
pub fn hint_phrase(game: &RuleGame, hint: Action) -> Option<String> {
    hint_words(game, hint).map(|what| format!("Hint: {what}."))
}

fn hint_words(game: &RuleGame, hint: Action) -> Option<String> {
    let card = |zone: ZoneId, count: u8| {
        let cards = game.zone(zone);
        let at = cards.len().checked_sub(count.into())?;
        let card = cards.get(at).filter(|card| card.face_up)?;
        let place = zone_phrase(game, zone);
        Some(format!("{} from {place}", card_name(card.card)))
    };
    Some(match hint {
        Action::Move { from, count, to } | Action::CompoundMove { from, count, to } => {
            format!("{} to {}", card(from, count)?, zone_phrase(game, to))
        }
        Action::Pair(a, b) => format!("{} and {}", card(a, 1)?, card(b, 1)?),
        Action::Remove(zone) => card(zone, 1)?,
        _ => return None,
    })
}

/// What a player hears on landing at `index` (bottom is 0) of `zone`.
/// A face-down card is described by place only.
pub fn focus_phrase(game: &RuleGame, zone: ZoneId, index: usize, selected: bool) -> String {
    let place = zone_phrase(game, zone);
    let cards = game.zone(zone);
    let spec = game.spec().zones.get(zone.index());
    let role = spec.map(|z| z.role);
    // Only the top card of a stacked foundation can be seen. In a fanned one the
    // focus moves from card to card.
    let stacked = spec.is_some_and(|z| {
        z.role == ZoneRole::Foundation && !matches!(z.layout, Layout::FanDown | Layout::FanRight)
    });
    let index = if stacked && index < cards.len() {
        cards.len() - 1
    } else {
        index
    };
    let mut text = match (role, cards.get(index)) {
        (Some(ZoneRole::Stock), _) => {
            if cards.is_empty() {
                format!("{place}, empty")
            } else {
                format!("{place}, {}", plural(cards.len(), "card", "cards"))
            }
        }
        (_, None) => match game.awaited(zone).and_then(vacancy_phrase) {
            Some(takes) if cards.is_empty() => format!("{place}, empty, takes {takes}"),
            _ => format!("{place}, empty"),
        },
        (_, Some(c)) if !c.face_up => format!("Face-down card, {place}"),
        (_, Some(c)) => {
            let below = cards.len() - index - 1;
            // A card on top of its pile needs no depth; one inside a run says how many follow.
            let run = if below > 0 && role == Some(ZoneRole::Tableau) {
                format!(", run of {}", below + 1)
            } else {
                String::new()
            };
            format!("{}, {place}, face up{run}", card_name(c.card))
        }
    };
    if selected {
        text.push_str(", selected");
    }
    // Zone words are lowercase; a sentence starts with a capital.
    let mut chars = text.chars();
    chars
        .next()
        .map_or(text.clone(), |c| c.to_uppercase().chain(chars).collect())
}

/// The card that was `depth` cards from the top of `pile` before these events. A later
/// move of the same action can cover it (the other half of a pair) or take it on (a
/// finished run, or an empty column that the next one fills).
fn follow(
    game: &RuleGame,
    events: &[Event],
    mut pile: ZoneId,
    mut depth: usize,
) -> Option<CardState> {
    for event in events {
        let Event::CardsMoved { from, to, count } = *event else {
            continue;
        };
        let count = usize::from(count);
        if from == pile && count >= depth {
            pile = to;
        } else if from == pile {
            depth -= count;
        } else if to == pile {
            depth += count;
        }
    }
    let cards = game.zone(pile);
    let card = cards.len().checked_sub(depth).and_then(|i| cards.get(i))?;
    card.face_up.then_some(*card)
}

/// A sentence for what a move just did, from the engine's events.
pub fn move_phrase(game: &RuleGame, events: &[Event]) -> Option<String> {
    let role = |z: ZoneId| game.spec().zones.get(z.index()).map(|z| z.role);
    // A deal puts one card on each of several piles: say it once.
    let dealt: usize = events
        .iter()
        .filter_map(|e| match *e {
            Event::CardsMoved { from, to, count }
                if role(from) == Some(ZoneRole::Stock) && role(to) != Some(ZoneRole::Waste) =>
            {
                Some(usize::from(count))
            }
            _ => None,
        })
        .sum();
    let mut parts = Vec::new();
    if game.spec().is_memory() {
        return Some(turn_phrase(game, events));
    }
    if dealt > 1 {
        parts.push(format!("Dealt {}", plural(dealt, "card", "cards")));
    }
    for (nth, event) in events.iter().enumerate() {
        match *event {
            Event::CardsMoved { from, to, count } => {
                if role(from) == Some(ZoneRole::Stock)
                    && role(to) != Some(ZoneRole::Waste)
                    && dealt > 1
                {
                    continue;
                }
                let later: usize = events[nth + 1..]
                    .iter()
                    .filter_map(|e| match *e {
                        Event::CardsMoved {
                            to: other, count, ..
                        } if other == to => Some(usize::from(count)),
                        _ => None,
                    })
                    .sum();
                let drawn =
                    role(from) == Some(ZoneRole::Stock) && role(to) == Some(ZoneRole::Waste);
                if drawn && later > 0 {
                    continue; // Only the card that ends on top is worth a word.
                }
                let cards = game.zone(to);
                let moved = follow(game, &events[nth + 1..], to, count.into());
                let text = if drawn {
                    match cards.last().filter(|c| c.face_up) {
                        Some(c) => format!("Drew {}", card_name(c.card)),
                        None => "Drew a card".into(),
                    }
                } else if count == 1 {
                    match moved {
                        Some(c) => {
                            format!("Moved {} to {}", card_name(c.card), zone_phrase(game, to))
                        }
                        None => format!("Moved a card to {}", zone_phrase(game, to)),
                    }
                } else {
                    format!(
                        "Moved {} to {}",
                        plural(usize::from(count), "card", "cards"),
                        zone_phrase(game, to)
                    )
                };
                parts.push(text);
            }
            Event::CardFlipped {
                zone,
                index,
                face_up: true,
            } => {
                if let Some(c) = game.zone(zone).get(usize::from(index)) {
                    parts.push(format!("Turned up {}", card_name(c.card)));
                }
            }
            Event::StockRecycled if game.spec().rotations.is_some() => {
                parts.push(
                    if game.spec().turns_down() {
                        "Turned the fans, top cards to the bottom"
                    } else {
                        "Turned the fans, bottom cards on top"
                    }
                    .into(),
                );
            }
            Event::StockRecycled => parts.push("Stock recycled".into()),
            Event::RunCompleted { to, .. } => {
                parts.push(format!("Run completed, moved to {}", zone_phrase(game, to)));
            }
            Event::Won => parts.push("You won".into()),
            Event::CardFlipped { .. } => {}
        }
    }
    (!parts.is_empty()).then(|| parts.join(". "))
}

/// What turning a card up in a memory game showed.
fn turn_phrase(game: &RuleGame, events: &[Event]) -> String {
    if events.contains(&Event::Won) {
        return "A pair, the last one. You won".into();
    }
    let removed = events.iter().find_map(|event| match *event {
        Event::CardsMoved { to, .. } => game.zone(to).last_chunk::<2>(),
        _ => None,
    });
    if let Some([a, b]) = removed {
        return format!("A pair: {} and {}", card_name(a.card), card_name(b.card));
    }
    match game.turned_up()[..] {
        [(_, a), (_, b)] => format!("Not a pair: {} and {}", card_name(a), card_name(b)),
        [(_, card), ..] => format!("Turned up {}", card_name(card)),
        [] => String::new(),
    }
}

/// Whether `text` opens with a sentence about a move (see `move_phrase`), which
/// already says what a table's own "Stock played." or "Moved." message would.
pub fn tells_of_a_move(text: &str) -> bool {
    [
        "Drew ",
        "Dealt ",
        "Moved ",
        "Turned up ",
        "Not a pair",
        "A pair",
        "Stock recycled",
        "Turned the fans",
        "Run completed",
        "You won",
    ]
    .iter()
    .any(|prefix| text.starts_with(prefix))
}

/// Where focus is, in words, with a held card named when it came from elsewhere.
/// Shared by the shared board and by every native table.
pub fn here_phrase(
    game: &RuleGame,
    focus: (ZoneId, usize),
    held: Option<(ZoneId, usize)>,
) -> String {
    match held {
        // Holding a card: say where focus is, and what is being carried.
        Some((zone, index)) if zone != focus.0 => {
            let card = game
                .zone(zone)
                .get(index)
                .map_or(String::new(), |c| card_name(c.card));
            let there = focus_phrase(game, focus.0, focus.1, false);
            format!("{there}, holding {card}")
        }
        Some((zone, index)) => focus_phrase(game, zone, index, true),
        None => focus_phrase(game, focus.0, focus.1, false),
    }
}

/// The engine zone behind a legacy board position, for the native tables.
pub fn zone_id(game: &RuleGame, zone: crate::board::Zone) -> Option<ZoneId> {
    use crate::board::Zone as B;
    let spec = game.spec();
    let nth = |role: ZoneRole, n: usize| spec.zones_of(role).get(n).copied();
    match zone {
        B::Stock => nth(ZoneRole::Stock, 0),
        B::Waste => nth(ZoneRole::Waste, 0),
        B::WastePile(n) => nth(ZoneRole::Waste, n),
        B::Discard => nth(ZoneRole::Discard, 0),
        B::Reserve => nth(ZoneRole::Reserve, 0),
        B::Cell(n) => nth(ZoneRole::Cell, n),
        B::Foundation(suit) => spec
            .zones_of(ZoneRole::Foundation)
            .into_iter()
            .find(|z| spec.zones[z.index()].fixed_suit == Some(suit))
            .or_else(|| nth(ZoneRole::Foundation, suit as usize)),
        B::FoundationPile(n) => nth(ZoneRole::Foundation, n),
        B::Column(n) => nth(ZoneRole::Tableau, n),
    }
}

/// A native table's focus as an engine position. `index` is the card in the
/// pile (bottom is 0); `None` means the top card, which is what a stock,
/// waste, cell or foundation focus stands for.
pub fn at(
    game: &RuleGame,
    zone: crate::board::Zone,
    index: Option<usize>,
) -> Option<(ZoneId, usize)> {
    let id = zone_id(game, zone)?;
    Some((
        id,
        index.unwrap_or_else(|| game.zone(id).len().saturating_sub(1)),
    ))
}

/// How many recent move sentences are kept. Hint probes and replays also run
/// through the adapters; a short list keeps the real move findable.
const RECENT: usize = 4;

struct Recent {
    deal: solgame_core::engine::DealId,
    moves: usize,
    text: String,
    /// Order of arrival: a table only speaks of sentences newer than the ones it has heard.
    seq: u64,
}

thread_local! {
    static MOVED: std::cell::RefCell<Vec<Recent>> = const { std::cell::RefCell::new(Vec::new()) };
    static SEQ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Called with every applied action's events (see `feedback::applied`).
pub(crate) fn note_applied(game: &RuleGame, events: &[Event]) {
    let Some(text) = move_phrase(game, events) else {
        return;
    };
    let seq = SEQ.get() + 1;
    SEQ.set(seq);
    MOVED.with(|moved| {
        let mut moved = moved.borrow_mut();
        moved.push(Recent {
            deal: game.deal_id(),
            moves: game.move_count(),
            text,
            seq,
        });
        if moved.len() > RECENT {
            moved.remove(0);
        }
    });
}

/// Forget remembered sentences: a resumed or replayed deal must not announce
/// the last move it replayed as if the player had just made it.
pub fn forget_moves() {
    MOVED.with(|moved| moved.borrow_mut().clear());
}

/// The newest sentence for the board as it is now, if it arrived after `heard`.
fn moved_now(game: &RuleGame, heard: u64) -> Option<(u64, String)> {
    let deal = game.deal_id();
    MOVED.with(|moved| {
        moved
            .borrow()
            .iter()
            .rev()
            .find(|m| m.moves == game.move_count() && m.deal == deal && m.seq > heard)
            .map(|m| (m.seq, m.text.clone()))
    })
}

/// What a native table says: the move just made while focus is where it was
/// when the move finished, then where focus is now. Holds only the pin.
#[derive(Debug)]
pub struct Voice {
    pin: std::cell::Cell<Option<(usize, (ZoneId, usize))>>,
    /// Sentences up to this sequence number are stale: undoing a move leaves
    /// the earlier move's sentence behind, and it must not be announced as new.
    heard: std::cell::Cell<u64>,
    last_moves: std::cell::Cell<usize>,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            pin: Default::default(),
            // A new table starts after every sentence already on record.
            heard: std::cell::Cell::new(SEQ.get()),
            last_moves: Default::default(),
        }
    }
}

impl Voice {
    pub fn say(
        &self,
        game: &RuleGame,
        focus: Option<(ZoneId, usize)>,
        held: Option<(ZoneId, usize)>,
    ) -> String {
        let Some(focus) = focus else {
            return String::new();
        };
        let here = here_phrase(game, focus, held);
        let moves = game.move_count();
        if moves < self.last_moves.replace(moves) {
            // An undo: whatever is on record describes a move that is gone.
            self.heard.set(SEQ.get());
        }
        let fresh = moved_now(game, self.heard.get());
        let moved = fresh.and_then(|(_, text)| {
            let (at, pinned) = match self.pin.get() {
                Some((at, pinned)) if at == moves => (at, pinned),
                _ => (moves, focus),
            };
            self.pin.set(Some((at, pinned)));
            (pinned == focus).then_some(text)
        });
        match moved {
            Some(text) => format!("{text}. {here}"),
            None => here,
        }
    }
}

/// Remembers the last sentence so a redraw, camera scroll or animation frame
/// never repeats an announcement: the text is rebuilt only when its key changes.
#[derive(Debug, Default, Clone)]
pub struct Announcer {
    key: Option<u64>,
    text: String,
}

impl Announcer {
    /// The sentence for `key`, building it with `make` only when `key` changed.
    pub fn text(&mut self, key: u64, make: impl FnOnce() -> String) -> &str {
        if self.key != Some(key) {
            self.text = make();
            self.key = Some(key);
        }
        &self.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::klondike::KLONDIKE_DRAW1;
    use solgame_core::engine::{registry, Action};

    fn game() -> RuleGame {
        registry::lookup_str(KLONDIKE_DRAW1)
            .unwrap()
            .start(5)
            .unwrap()
    }

    #[test]
    fn card_and_zone_words() {
        let g = game();
        assert_eq!(
            card_name(Card {
                suit: Suit::Hearts,
                rank: Rank::Seven
            }),
            "Seven of hearts"
        );
        let tableau = g.spec().zones_of(ZoneRole::Tableau);
        assert_eq!(zone_phrase(&g, tableau[2]), "column 3");
        let foundations = g.spec().zones_of(ZoneRole::Foundation);
        assert_eq!(zone_phrase(&g, foundations[2]), "hearts foundation");
        assert_eq!(
            zone_phrase(&g, g.spec().first_of(ZoneRole::Waste).unwrap()),
            "waste"
        );
    }

    #[test]
    fn focus_names_face_up_cards_and_never_hidden_ones() {
        let g = game();
        let column = g.spec().zones_of(ZoneRole::Tableau)[2];
        // Seed 5: column 3 is two hidden cards under the ace of hearts.
        assert_eq!(
            focus_phrase(&g, column, 2, false),
            "Ace of hearts, column 3, face up"
        );
        assert_eq!(
            focus_phrase(&g, column, 0, false),
            "Face-down card, column 3"
        );
        assert_eq!(
            focus_phrase(&g, column, 2, true),
            "Ace of hearts, column 3, face up, selected"
        );
        let stock = g.spec().first_of(ZoneRole::Stock).unwrap();
        assert_eq!(focus_phrase(&g, stock, 0, false), "Stock, 24 cards");
        let waste = g.spec().first_of(ZoneRole::Waste).unwrap();
        assert_eq!(focus_phrase(&g, waste, 0, false), "Waste, empty");
        for z in (0..g.spec().zones.len()).filter(|&z| ZoneId(z as u16) != stock) {
            for (i, c) in g.zone(ZoneId(z as u16)).iter().enumerate() {
                if !c.face_up {
                    let said = focus_phrase(&g, ZoneId(z as u16), i, false);
                    assert!(
                        !said.contains(rank_name(c.card.rank)) || said.starts_with("Face-down")
                    );
                    assert!(said.starts_with("Face-down card"), "{said}");
                    assert!(!said.contains(suit_name(c.card.suit)), "{said}");
                }
            }
        }
    }

    #[test]
    fn piles_and_hints_tell_of_open_cards_only() {
        let mut g = game();
        let zone = |role, n: usize| g.spec().zones_of(role)[n];
        let [first, third, fourth] = [0, 2, 3].map(|n| zone(ZoneRole::Tableau, n));
        let hearts = zone_id(&g, crate::board::Zone::Foundation(Suit::Hearts)).unwrap();
        assert_eq!(pile_phrase(&g, first), "Column 1, 1 card");
        assert_eq!(pile_phrase(&g, third), "Column 3, 3 cards, 2 face down");
        assert!(pile_phrase(&g, hearts).starts_with("Hearts foundation, empty"));
        let home = |from| Action::Move {
            from,
            count: 1,
            to: hearts,
        };
        assert_eq!(
            hint_phrase(&g, home(third)).as_deref(),
            Some("Hint: Ace of hearts from column 3 to hearts foundation.")
        );
        // The second card of column 3 lies face down.
        let hidden = Action::Move {
            from: third,
            count: 2,
            to: first,
        };
        assert_eq!(hint_phrase(&g, hidden), None);
        assert_eq!(hint_phrase(&g, Action::Draw), None);
        assert_eq!(
            all_hints_phrase(&g, &[home(third), hidden, Action::Draw]),
            "3 hints: Ace of hearts from column 3 to hearts foundation; \
             a face-down card from column 3 to column 1; use the stock."
        );
        g.apply(home(third)).unwrap();
        g.apply(home(fourth)).unwrap();
        // The focus stood on the ace.
        let here = focus_phrase(&g, hearts, 0, false);
        assert_eq!(here, "Two of hearts, hearts foundation, face up");
    }

    #[test]
    fn a_deal_to_two_wastes_names_the_card_on_top_of_each() {
        use solgame_core::engine::registry;
        let mut game = registry::lookup_str("the-spark").unwrap().start(1).unwrap();
        let events = game.apply(Action::DealRow).unwrap();
        let wastes = game.spec().zones_of(ZoneRole::Waste);
        let tops = [0, 1].map(|i| card_name(game.zone(wastes[i]).last().unwrap().card));
        assert_eq!(
            move_phrase(&game, &events).unwrap(),
            format!("Drew {}. Drew {}", tops[0], tops[1])
        );
    }

    #[test]
    fn empty_piles_say_what_they_take() {
        let said = |id: &str, home: usize| {
            let g = registry::lookup_str(id).unwrap().start(7).unwrap();
            let zone = g.spec().zones_of(ZoneRole::Foundation)[home];
            focus_phrase(&g, zone, 0, false)
        };
        for (id, home, text) in [
            (
                "double-yukon",
                3,
                "Spades foundation 1, empty, takes the ace of spades",
            ),
            (
                "double-yukon",
                7,
                "Spades foundation 2, empty, takes the ace of spades",
            ),
            ("forty-thieves", 2, "Foundation 3, empty, takes any ace"),
            (
                "rouge-et-noir",
                2,
                "Foundation 3, empty, takes any black ace",
            ),
            (
                "chessboard",
                0,
                "Clubs foundation, empty, takes any of the clubs",
            ),
            ("scorpion", 0, "Foundation 1, empty"),
        ] {
            assert_eq!(said(id, home), text);
        }
    }

    #[test]
    fn a_card_is_named_even_if_its_column_moves_on() {
        let mut named = 0;
        for seed in 1..=40 {
            let entry = solgame_core::engine::registry::lookup_str("moving-left").unwrap();
            let mut game = entry.start(seed).unwrap();
            for step in 0..60 {
                let actions = game.legal_actions();
                let Some(&action) = actions.get(step * 7 % actions.len().max(1)) else {
                    break;
                };
                let before = game.clone();
                let events = game.apply(action).unwrap();
                let Action::Move { from, count: 1, to } = action else {
                    continue;
                };
                let card = card_name(before.zone(from).last().unwrap().card);
                let said = move_phrase(&game, &events).unwrap();
                let place = zone_phrase(&game, to);
                assert!(
                    said.starts_with(&format!("Moved {card} to {place}")),
                    "{said}"
                );
                let leaves =
                    |event: &Event| matches!(event, Event::CardsMoved { from, .. } if *from == to);
                named += usize::from(events.iter().any(leaves));
            }
        }
        assert!(named > 3, "{named}");
    }

    #[test]
    fn moves_are_described_from_events() {
        let mut g = game();
        let events = g.apply(Action::Draw).unwrap();
        assert_eq!(
            move_phrase(&g, &events).as_deref(),
            Some("Drew Eight of clubs")
        );
        let tableau = g.spec().zones_of(ZoneRole::Tableau);
        let foundations = g.spec().zones_of(ZoneRole::Foundation);
        let events = g
            .apply(Action::Move {
                from: tableau[2],
                count: 1,
                to: foundations[2],
            })
            .unwrap();
        let said = move_phrase(&g, &events).unwrap();
        assert!(
            said.starts_with("Moved Ace of hearts to hearts foundation"),
            "{said}"
        );
        assert!(said.contains("Turned up"), "{said}");
    }

    #[test]
    fn a_stock_deal_is_one_sentence() {
        let mut g = registry::lookup_str("spider-1suit")
            .unwrap()
            .start(5)
            .unwrap();
        // Deal a row from the stock: ten cards, one sentence.
        let events = g.apply(Action::DealRow).unwrap();
        assert_eq!(move_phrase(&g, &events).as_deref(), Some("Dealt 10 cards"));
    }

    #[test]
    fn announcer_builds_text_once_per_key() {
        let mut a = Announcer::default();
        let mut built = 0;
        for _ in 0..3 {
            a.text(7, || {
                built += 1;
                "x".into()
            });
        }
        assert_eq!(built, 1);
        assert_eq!(a.text(8, || "y".into()), "y");
    }

    #[test]
    fn move_sentences_replace_a_tables_own_outcome_message() {
        for text in [
            "Drew Eight of clubs. Stock, 23 cards",
            "Moved Ace of hearts to hearts foundation. Column 3, empty",
            "Dealt 10 cards. Stock, 40 cards",
            "Turned the fans, bottom cards on top. Column 3, empty",
        ] {
            assert!(tells_of_a_move(text), "{text}");
        }
        for text in ["Stock, 24 cards", "Face-down card, column 2", "Moves left"] {
            assert!(!tells_of_a_move(text), "{text}");
        }
    }
}
