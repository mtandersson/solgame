//! Many of the older games, a few lines each. The rules are written out here as a
//! player would tell them, and every move the board could offer is compared with
//! them during play.
mod shared;

use shared::{first_win, start};
use solgame_core::engine::{
    save::SaveGame, Action, CardState, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};
use std::{cell::Cell as Count, sync::Mutex};
use ZoneRole::{Cell, Discard, Foundation, Reserve, Stock, Tableau, Waste};

/// Whether the first card may lie on the second.
type Fit = fn(Card, Card) -> bool;

fn down(card: Card, on: Card) -> bool {
    card.rank.value() + 1 == on.rank.value()
}
/// Down, and a King lies on an Ace.
fn down_round(card: Card, on: Card) -> bool {
    card.rank.value() % 13 + 1 == on.rank.value()
}
fn next_to(card: Card, on: Card) -> bool {
    down(card, on) || down(on, card)
}
fn colours_differ(a: Card, b: Card) -> bool {
    a.suit.is_red() != b.suit.is_red()
}

const NEVER: Fit = |_, _| false;
const ANY_SUIT: Fit = down;
const ALTERNATING: Fit = |a, b| down(a, b) && colours_differ(a, b);
const IN_SUIT: Fit = |a, b| down(a, b) && a.suit == b.suit;
const OTHER_SUIT: Fit = |a, b| down(a, b) && a.suit != b.suit;

/// Which cards of a column move together.
#[derive(Clone, Copy)]
enum Carry {
    One,
    /// A run built like this.
    Run(Fit),
    /// Any open card with everything on it.
    Tail,
    /// A run as long as the empty cells, and columns that take any card, allow.
    ByCells,
}

/// What an empty column takes.
#[derive(Clone, Copy, PartialEq)]
enum Gap {
    Nothing,
    Kings,
    Any,
    /// Any card, but only from the waste.
    Waste,
    /// Any card, but only in this many columns at the end.
    Last(usize),
}

/// What a pile beside the columns takes, one card at a time.
#[derive(Clone, Copy)]
enum Takes {
    /// Any card while it is empty.
    One,
    /// Any card, up to this many.
    UpTo(usize),
    /// Kings, up to three.
    Kings,
    /// Any run that moves together, while it is empty.
    Run,
    /// The card of its own suit, in the order of the suits.
    OwnSuit,
}

#[derive(Clone, Copy, PartialEq)]
enum Supply {
    None,
    /// So many cards at a time to a waste, which is turned over so often.
    Waste(usize, Option<u8>),
    /// One card to each pile of this kind.
    Rows(ZoneRole),
    /// One card to each column, once none is empty.
    FullRows,
    /// One card to each column that has any.
    OccupiedRows,
}

/// How the cards of the fans are dealt again, whenever the player likes.
#[derive(Clone, Copy, PartialEq)]
enum Again {
    Never,
    /// Without a shuffle, in fans of four.
    InOrder,
    /// Shuffled, twice, in fans of three.
    Shuffled,
}

struct Rules {
    id: &'static str,
    decks: usize,
    /// Cards in each column, and after a slash how many are open.
    columns: &'static str,
    /// Kings are dealt under the other cards of their column.
    kings_low: bool,
    fit: Fit,
    carry: Carry,
    gap: Gap,
    /// The most cards in a column.
    most: usize,
    /// Cards that start on the homes.
    dealt_home: usize,
    /// Whether this card from this pile may go to the home with this number.
    home: fn(&RuleGame, ZoneId, Card, usize) -> bool,
    /// Other piles that start with cards.
    beside: Vec<(ZoneRole, &'static str)>,
    /// More ways for single cards.
    ways: Vec<(ZoneRole, ZoneRole, Takes)>,
    /// Where the top card of a home may go back to.
    back: &'static [ZoneRole],
    supply: Supply,
    /// A pile of this kind that empties takes the next card from the first of
    /// these that has one.
    refill: Option<(ZoneRole, &'static [ZoneRole])>,
    /// The waste holds only one card, so it must go before the next is turned.
    one_in_hand: bool,
    /// Thirteen cards built like this at the end of a column go home at once.
    sweeps: Option<Fit>,
    again: Again,
    /// One covered card in the game may be played from under the others.
    pull_out: bool,
    /// A deal that the player below wins. Some games are too hard for it.
    wins: Option<u64>,
}

impl Rules {
    fn kings_low(self) -> Self {
        Self {
            kings_low: true,
            ..self
        }
    }
    fn homes(self, dealt_home: usize, home: fn(&RuleGame, ZoneId, Card, usize) -> bool) -> Self {
        Self {
            dealt_home,
            home,
            ..self
        }
    }
    fn beside(mut self, role: ZoneRole, piles: &'static str) -> Self {
        self.beside.push((role, piles));
        self
    }
    fn way(mut self, from: ZoneRole, to: ZoneRole, takes: Takes) -> Self {
        self.ways.push((from, to, takes));
        self
    }
    /// Empty cells for single cards, which may also change cells.
    fn cells(self, piles: &'static str) -> Self {
        self.beside(Cell, piles)
            .way(Tableau, Cell, Takes::One)
            .way(Cell, Cell, Takes::One)
    }
    fn back(self, back: &'static [ZoneRole]) -> Self {
        Self { back, ..self }
    }
    fn waste(self, draw: usize, redeals: u8) -> Self {
        Self {
            supply: Supply::Waste(draw, Some(redeals)),
            ..self
        }
    }
    fn sweeps(self, fit: Fit) -> Self {
        let sweeps = Some(fit);
        self.homes(0, |_, _, _, _| false)
            .with(|rules| rules.sweeps = sweeps)
    }
    fn again(self, again: Again) -> Self {
        self.with(|rules| rules.again = again)
    }
    fn with(mut self, change: impl FnOnce(&mut Self)) -> Self {
        change(&mut self);
        self
    }
    fn rows(self) -> Self {
        Self {
            supply: Supply::Rows(Tableau),
            ..self
        }
    }
    fn refill(self, role: ZoneRole, from: &'static [ZoneRole]) -> Self {
        Self {
            refill: Some((role, from)),
            ..self
        }
    }
    fn wins(self, seed: u64) -> Self {
        Self {
            wins: Some(seed),
            ..self
        }
    }
}

fn game(
    id: &'static str,
    decks: usize,
    columns: &'static str,
    fit: Fit,
    carry: Carry,
    gap: Gap,
) -> Rules {
    Rules {
        id,
        decks,
        columns,
        kings_low: false,
        fit,
        carry,
        gap,
        most: usize::MAX,
        dealt_home: 0,
        home: up_in_suit,
        beside: Vec::new(),
        ways: Vec::new(),
        back: &[],
        supply: Supply::None,
        refill: None,
        one_in_hand: false,
        sweeps: None,
        again: Again::Never,
        pull_out: false,
        wins: None,
    }
}

fn last(game: &RuleGame, zone: ZoneId) -> Option<Card> {
    game.zone(zone).last().map(|state| state.card)
}

/// The home with this number, and its top card.
fn home_top(game: &RuleGame, home: usize) -> Option<Card> {
    last(game, game.spec().zones_of(Foundation)[home])
}

/// A home that belongs to one suit takes no other.
fn suit_allowed(game: &RuleGame, card: Card, home: usize) -> bool {
    let zone = game.spec().zones_of(Foundation)[home];
    let suit = game.spec().zones[zone.index()].fixed_suit;
    suit.is_none_or(|suit| suit == card.suit)
}

/// From Ace to King in suit.
fn up_in_suit(game: &RuleGame, _: ZoneId, card: Card, home: usize) -> bool {
    match home_top(game, home) {
        None => card.rank == Rank::Ace && suit_allowed(game, card, home),
        Some(top) => IN_SUIT(top, card),
    }
}

/// From Ace to King, whatever the suits.
fn up_any(game: &RuleGame, _: ZoneId, card: Card, home: usize) -> bool {
    home_top(game, home).map_or(card.rank == Rank::Ace, |top| down(top, card))
}

/// From Ace to King in alternating colours.
fn up_alternating(game: &RuleGame, _: ZoneId, card: Card, home: usize) -> bool {
    home_top(game, home).map_or(card.rank == Rank::Ace, |top| ALTERNATING(top, card))
}

/// Alternating colours from a dealt Ace, round to a second King.
fn twice_alternating(game: &RuleGame, _: ZoneId, card: Card, home: usize) -> bool {
    let zone = game.spec().zones_of(Foundation)[home];
    let top = last(game, zone).unwrap();
    game.zone(zone).len() < 26 && down_round(top, card) && colours_differ(top, card)
}

/// Thirteen cards in suit from the rank of the card that was dealt to a home.
fn round_in_suit(game: &RuleGame, _: ZoneId, card: Card, home: usize) -> bool {
    let homes = game.spec().zones_of(Foundation);
    let dealt = |game: &RuleGame| cards(game, Foundation).first().copied();
    match home_top(game, home) {
        None => {
            // The dealt card may have gone back to a column.
            let id = game.deal_id();
            let base = dealt(game).or_else(|| dealt(&start(id.game.as_str(), id.seed)));
            base.unwrap().rank == card.rank && suit_allowed(game, card, home)
        }
        Some(top) => {
            game.zone(homes[home]).len() < 13 && down_round(top, card) && top.suit == card.suit
        }
    }
}

/// Twelve cards from the columns, from the rank after the card over the home, and
/// then that card.
fn under_its_indicator(game: &RuleGame, from: ZoneId, card: Card, home: usize) -> bool {
    let indicator = game.spec().zones_of(Reserve)[home];
    let pile = game.zone(game.spec().zones_of(Foundation)[home]);
    let below = pile.last().or(game.zone(indicator).first());
    let next = below.is_some_and(|below| down_round(below.card, card));
    let from_column = game.spec().zones_of(Tableau).contains(&from);
    next && if pile.len() < 12 {
        from_column
    } else {
        from == indicator
    }
}

/// Every second rank in suit: four homes from the Ace and four from the Two.
fn by_twos(game: &RuleGame, _: ZoneId, card: Card, home: usize) -> bool {
    let first = if home < 4 { 1 } else { 2 };
    let pile = game.zone(game.spec().zones_of(Foundation)[home]);
    let next = pile
        .last()
        .map_or(first, |top| (top.card.rank.value() + 1) % 13 + 1);
    pile.len() < 13 && card.rank.value() == next && suit_allowed(game, card, home)
}

/// By ones, twos, threes and fours, on homes that start with those ranks.
fn by_its_number(game: &RuleGame, card: Card, home: usize, most: usize) -> bool {
    let top = home_top(game, home).unwrap();
    let pile = game.zone(game.spec().zones_of(Foundation)[home]);
    pile.len() < most && (top.rank.value() as usize + home) % 13 + 1 == card.rank.value().into()
}

/// The first four homes go up from the Ace and the others down from the King.
fn up_and_down(game: &RuleGame, _: ZoneId, card: Card, home: usize) -> bool {
    match (home_top(game, home), home < 4) {
        (None, true) => card.rank == Rank::Ace,
        (None, false) => card.rank == Rank::King,
        (Some(top), true) => down(top, card),
        (Some(top), false) => down(card, top),
    }
}

fn up_and_down_in_suit(game: &RuleGame, from: ZoneId, card: Card, home: usize) -> bool {
    suit_allowed(game, card, home) && up_and_down(game, from, card, home)
}

#[rustfmt::skip] // One line for each part of a game reads best.
fn games() -> Vec<Rules> {
    use Carry::{ByCells, One, Run, Tail};
    use Gap::{Any, Kings, Nothing};
    const BACK: &[ZoneRole] = &[Tableau];
    let run = Run(ALTERNATING);
    let suited = Run(IN_SUIT);
    let round = Run(|a, b| down_round(a, b) && a.suit == b.suit);
    let round_next_in_suit = |a: Card, b: Card| (down_round(a, b) || down_round(b, a)) && a.suit == b.suit;
    vec![
        // Fans.
        game("fan", 1, "3*17 1", IN_SUIT, One, Kings).wins(26),
        Rules { most: 3, ..game("shamrocks", 1, "3*17 1", next_to, One, Nothing).wins(4).kings_low() },
        game("scotch-patience", 1, "3*17 1", ANY_SUIT, One, Nothing).wins(7).homes(0, up_alternating),
        game("ceiling-fan", 1, "3*17 1", ALTERNATING, One, Kings).wins(20).back(BACK),
        game("box-fan", 1, "3*16", ALTERNATING, One, Kings).wins(2).homes(4, up_in_suit).back(BACK),
        game("free-fan", 1, "3*17 1", IN_SUIT, ByCells, Kings).wins(0).cells("0*2").back(&[Tableau, Cell]),
        game("trefoil", 1, "3*16", IN_SUIT, One, Nothing).wins(7).homes(4, up_in_suit).again(Again::Shuffled),
        game("la-belle-lucie", 1, "3*17 1", IN_SUIT, One, Nothing).wins(3).again(Again::Shuffled),
        game("super-flower-garden", 1, "3*17 1", ANY_SUIT, One, Nothing).wins(3).again(Again::Shuffled),
        game("three-shuffles-and-a-draw", 1, "3*17 1", IN_SUIT, One, Nothing).wins(2)
            .again(Again::Shuffled).with(|rules| rules.pull_out = true),
        game("cruel", 1, "4*12", IN_SUIT, One, Nothing).wins(0).homes(4, up_in_suit).again(Again::InOrder),
        Rules { most: 3, ..game("bear-river", 1, "3*15 2*3", round_next_in_suit, One, Gap::Last(3)).wins(0) }
            .homes(1, round_in_suit),
        // Open columns.
        game("flower-garden", 1, "6*6", ANY_SUIT, One, Any).wins(30).beside(Reserve, "1*16"),
        game("fortress", 1, "6*2 5*8", |a, b| next_to(a, b) && a.suit == b.suit, One, Any),
        game("streets-and-alleys", 1, "7*4 6*4", ANY_SUIT, One, Any),
        game("realm", 1, "7*4 6*4", |a, b| next_to(a, b) && colours_differ(a, b), One, Nothing).wins(25)
            .homes(0, up_and_down_in_suit),
        game("bakers-dozen", 1, "4*13", ANY_SUIT, One, Nothing).wins(25).kings_low(),
        game("portuguese-solitaire", 1, "4*13", ANY_SUIT, One, Kings).wins(29).back(BACK),
        game("wildflower", 1, "6*6", ANY_SUIT, suited, Any).wins(4).beside(Reserve, "1*16"),
        game("board-patience", 1, "6 5*9",
            |a, b| (down_round(a, b) || down_round(b, a)) && colours_differ(a, b), One, Any).wins(5)
            .homes(1, round_in_suit).back(BACK),
        game("castle-of-indolence", 2, "7*4 6*4", ANY_SUIT, One, Any).wins(2).homes(0, up_any)
            .beside(Reserve, "13*4"),
        // King Albert and its like.
        game("king-albert", 1, "1 2 3 4 5 6 7 8 9", ALTERNATING, One, Any).back(BACK)
            .beside(Reserve, "1*7"),
        game("raglan", 1, "1 2 3 4 5 6 7*3", ALTERNATING, One, Any).wins(15).homes(4, up_in_suit).back(BACK)
            .beside(Reserve, "1*6"),
        game("brigade", 1, "5*7", ANY_SUIT, One, Any).wins(5).homes(4, up_in_suit).back(BACK)
            .beside(Reserve, "1*13"),
        game("stonewall", 1, "6/3*6", ALTERNATING, run, Any).wins(2).back(BACK).beside(Reserve, "1*16"),
        game("pitchfork", 1, "8*2 4 2 0 2 4 8*2", ALTERNATING, One, Any).wins(3).back(BACK)
            .beside(Reserve, "8"),
        game("haystack", 1, "8*2 4 2 0 2 4 8*2", ALTERNATING, One, Any).wins(15).back(&[Tableau, Reserve])
            .beside(Reserve, "8").way(Tableau, Reserve, Takes::UpTo(8)),
        game("needle", 1, "8*2 4 2 0 2 4 8*2", ALTERNATING, One, Any).wins(2).back(&[Tableau, Reserve])
            .beside(Reserve, "8").way(Tableau, Reserve, Takes::UpTo(18)),
        // Cells.
        game("forecell", 1, "6*8", ALTERNATING, ByCells, Kings).wins(11).cells("1*4"),
        game("king-only-bakers-game", 1, "7*4 6*4", IN_SUIT, ByCells, Kings).wins(29).cells("0*4"),
        game("king-cell", 1, "7*4 6*4", ANY_SUIT, ByCells, Kings).wins(0).cells("0*4").back(&[Tableau, Cell]),
        game("four-colours", 1, "13*4 0*3", ALTERNATING, run, Any).wins(3).beside(Cell, "0*4")
            .way(Tableau, Cell, Takes::OwnSuit),
        game("headquarters", 2, "13*8", ALTERNATING, run, Nothing).beside(Cell, "0*6")
            .way(Tableau, Cell, Takes::Run).way(Cell, Cell, Takes::Run),
        game("seven-by-four", 1, "8*3 7*4", ALTERNATING, ByCells, Any).wins(2)
            .beside(Cell, "0*4").way(Tableau, Cell, Takes::One),
        game("seven-by-five", 1, "8*3 7*4", ALTERNATING, ByCells, Any).wins(1)
            .beside(Cell, "0*5").way(Tableau, Cell, Takes::One),
        game("double-freecell-traditional", 2, "11*4 10*6", ALTERNATING, ByCells, Any).wins(1).cells("0*8"),
        game("clink", 1, "6*8", ALTERNATING, run, Any).wins(1).homes(2, twice_alternating).cells("1*2"),
        game("bucket", 1, "7*4 6*4", ALTERNATING, One, Any).wins(27889),
        // Yukon and its like.
        game("alaska", 1, "1 6/5 7/5 8/5 9/5 10/5 11/5",
            |a, b| next_to(a, b) && a.suit == b.suit, Tail, Kings).wins(0),
        game("yukon", 1, "1 6/5 7/5 8/5 9/5 10/5 11/5", ALTERNATING, Tail, Kings).wins(0).back(BACK),
        game("moosehide", 1, "1 6/5 7/5 8/5 9/5 10/5 11/5", OTHER_SUIT, Tail, Kings).wins(1),
        game("yukon-cells", 1, "1 6/5 7/5 8/5 9/5 10/5 11/5", ALTERNATING, Tail, Kings).wins(0).cells("0*2"),
        game("brisbane", 1, "5 6/5 7/5 7/4 8/4 9/4 10/4", ANY_SUIT, Tail, Kings).wins(0),
        game("odessa", 1, "6/3 8/5*5 6/3", IN_SUIT, Tail, Kings).wins(10),
        game("queenie", 1, "1 2 3 4 5 6 7", ALTERNATING, Tail, Kings).wins(0).rows(),
        game("russian-point", 1, "1 3/1 5/1 7/1 5/1 3/1 1", IN_SUIT, Tail, Kings).wins(1).rows(),
        game("griffon", 2, "1 2 3 4 5 6 7", ALTERNATING, Tail, Any).wins(1).rows(),
        game("brunswick", 2, "1 2 3 4 5 6 7 8", ALTERNATING, Tail, Any).wins(0).rows(),
        game("mississippi", 2, "1 2/1 3/1 4/1 5/1 6/1 7/1", ALTERNATING, Tail, Any).wins(0).rows(),
        game("hawaiian", 2, "5*10", ALTERNATING, Tail, Any).beside(Reserve, "54"),
        game("australian-patience", 1, "4*7", IN_SUIT, Tail, Kings).wins(10).waste(1, 0),
        game("double-yukon", 2, "6 7/6 8/6 9/6 10/6 11/6 12/6 13/6 14/6*2", ALTERNATING, Tail, Kings).wins(0),
        // Whole suits go home.
        game("scorpion", 1, "7/4*4 7*3", IN_SUIT, Tail, Kings).wins(19).sweeps(IN_SUIT).rows(),
        Rules { supply: Supply::FullRows, ..game("will-o-the-wisp", 1, "3/1*7", ANY_SUIT, suited, Any) }
            .sweeps(IN_SUIT),
        game("simple-simon", 1, "8*3 7 6 5 4 3 2 1", ANY_SUIT, suited, Any).sweeps(IN_SUIT),
        game("simple-simon-ii", 1, "8*3 7 6 5 4 3 2 1", down_round, round, Any)
            .sweeps(|a, b| down_round(a, b) && a.suit == b.suit),
        game("open-spider", 2, "6*4 5*6", ANY_SUIT, suited, Any).rows().sweeps(IN_SUIT),
        game("astrocyte", 2, "8/1*8", ANY_SUIT, suited, Any).rows().sweeps(IN_SUIT)
            .beside(Cell, "0*4").way(Tableau, Cell, Takes::One),
        game("relaxed-spider", 2, "6/1*4 5/1*6", ANY_SUIT, suited, Any).rows().sweeps(IN_SUIT),
        Rules { supply: Supply::OccupiedRows, ..game("grounds-for-a-divorce", 2, "5*10", down_round, round, Any) }
            .sweeps(|a, b| down_round(a, b) && a.suit == b.suit),
        // Rows from the stock.
        game("yeast-dough", 2, "3*8", ALTERNATING, run, Any).wins(4).back(&[Tableau, Foundation]).rows(),
        game("gypsy", 2, "3/1*8", ALTERNATING, run, Any).wins(6).back(&[Tableau, Foundation]).rows(),
        game("nomad", 2, "4*8", ALTERNATING, run, Any).wins(4).back(&[Tableau, Foundation, Cell]).rows()
            .beside(Cell, "0").way(Tableau, Cell, Takes::One),
        game("auld-lang-syne", 1, "1*4", NEVER, One, Nothing).homes(4, up_any).rows(),
        Rules { supply: Supply::Rows(Waste), ..game("bristol", 1, "3*8", ANY_SUIT, One, Nothing).wins(0) }
            .homes(0, up_any).kings_low().beside(Waste, "0*3"),
        game("interregnum", 2, "1*8", NEVER, One, Nothing).wins(2).homes(0, under_its_indicator)
            .beside(Reserve, "1*8").rows(),
        game("block", 2, "2*12", IN_SUIT, One, Any).wins(21).rows().refill(Tableau, &[Stock]),
        game("castile", 1, "3*8", ANY_SUIT, One, Kings).wins(29).beside(Reserve, "7*4"),
        // A stock and a waste.
        game("batsford", 2, "1 2/1 3/1 4/1 5/1 6/1 7/1 8/1 9/1 10/1", ALTERNATING, run, Kings)
            .back(BACK).waste(1, 0).beside(Reserve, "0")
            .way(Tableau, Reserve, Takes::Kings).way(Waste, Reserve, Takes::Kings),
        game("westcliff", 1, "3/1*10", ALTERNATING, run, Any).wins(0).waste(1, 0),
        game("steps", 2, "1 2/1 3/1 4/1 5/1 6/1 7/1", ALTERNATING, run, Any).wins(1).back(BACK).waste(1, 1),
        game("rank-and-file", 2, "4/1*10", ALTERNATING, run, Any).wins(0).waste(1, 0),
        game("indian", 2, "3/2*10", OTHER_SUIT, One, Any).wins(0).back(&[Tableau, Foundation]).waste(1, 0)
            .beside(Waste, "1"),
        game("lucas", 2, "3*13", IN_SUIT, suited, Any).wins(0).homes(8, up_in_suit).waste(1, 1),
        game("napoleons-shoulder", 2, "4*12", ANY_SUIT, One, Gap::Waste).wins(13).waste(1, 0),
        game("corner-suite", 1, "0*9", ANY_SUIT, One, Gap::Waste).wins(0).waste(1, 0),
        game("single-rail", 1, "1*4", ANY_SUIT, Run(ANY_SUIT), Any).wins(37).back(BACK).waste(1, 0)
            .beside(Waste, "1"),
        game("interchange", 2, "7/4*7", IN_SUIT, suited, Kings).waste(1, 0),
        game("alternations", 2, "7/4*7", ALTERNATING, run, Any).wins(16).waste(1, 0),
        game("breakwater", 2, "7/4*7", ANY_SUIT, Run(ANY_SUIT), Any).wins(0).waste(1, 0),
        Rules { supply: Supply::Waste(1, None), ..game("eight-x-eight", 2, "8*8", ALTERNATING, run, Any).wins(1) },
        game("four-seasons", 1, "1*5", down_round, One, Any).wins(4).homes(1, round_in_suit)
            .beside(Waste, "1").waste(1, 0),
        game("florentine-patience", 1, "1*5", down_round, One, Any).wins(4).homes(1, round_in_suit)
            .beside(Waste, "1").waste(1, 1),
        game("royal-east", 1, "1*5", down_round, One, Any).wins(4).homes(1, round_in_suit)
            .beside(Waste, "1").waste(1, 0),
        game("double-klondike", 2, "1 2/1 3/1 4/1 5/1 6/1 7/1 8/1 9/1", ALTERNATING, run, Kings).wins(10)
            .back(BACK).waste(1, 1),
        game("deuces", 2, "1*10", IN_SUIT, One, Any).homes(8, round_in_suit).waste(1, 0),
        game("diplomat", 2, "4*8", ANY_SUIT, One, Any).wins(5).waste(1, 0),
        game("emperor", 2, "4/1*10", ALTERNATING, One, Any).wins(16).waste(1, 0),
        game("forty-and-eight", 2, "5*8", IN_SUIT, One, Any).wins(5).waste(1, 1),
        game("limited", 2, "3*12", IN_SUIT, One, Any).wins(20).waste(1, 0),
        game("maria", 2, "4*9", ALTERNATING, One, Any).waste(1, 0),
        // The stock goes past a few homes.
        game("betsy-ross", 1, "", NEVER, One, Nothing).wins(9).waste(1, 2).beside(Waste, "1")
            .beside(Discard, "1*4").homes(4, |game, _, card, home| by_its_number(game, card, home, 12)),
        game("robert", 1, "", NEVER, One, Nothing).waste(1, 2)
            .homes(1, |game, _, card, home| {
                let top = home_top(game, home).unwrap();
                down_round(card, top) || down_round(top, card)
            }),
        game("calculation", 1, "0*4", NEVER, One, Nothing).wins(2).waste(1, 0).beside(Waste, "1")
            .way(Waste, Tableau, Takes::UpTo(52)).with(|rules| rules.one_in_hand = true)
            .homes(4, |game, _, card, home| by_its_number(game, card, home, 13)),
        game("aces-and-kings", 2, "1*4", NEVER, One, Any).wins(22).homes(0, up_and_down)
            .back(&[Tableau, Foundation]).waste(1, 0).beside(Waste, "1").beside(Reserve, "13*2")
            .refill(Tableau, &[Stock]),
        // Piles that fill themselves.
        game("acme", 1, "1*4", IN_SUIT, One, Any).wins(12).homes(4, up_in_suit).waste(1, 1)
            .beside(Reserve, "13/1").refill(Tableau, &[Reserve]),
        game("chameleon", 1, "1*3", down_round, Run(down_round), Any).wins(111).homes(1, round_in_suit)
            .waste(1, 0).beside(Reserve, "12/1").refill(Tableau, &[Reserve]),
        Rules { most: 3, ..game("eagle-wing", 1, "1*8", |a, b| down_round(a, b) && a.suit == b.suit, One, Any).wins(0) }
            .homes(1, round_in_suit).waste(1, 2).beside(Waste, "1").beside(Reserve, "13/0")
            .refill(Tableau, &[Reserve]),
        game("congress", 2, "1*8", ANY_SUIT, One, Nothing).wins(4).waste(1, 0).beside(Waste, "1")
            .refill(Tableau, &[Waste, Stock]),
        game("trusty-twelve", 1, "1*12", ANY_SUIT, One, Nothing).wins(42).refill(Tableau, &[Stock]),
        game("sir-tommy", 1, "0*4", NEVER, One, Nothing).wins(96).homes(0, up_any).beside(Reserve, "1")
            .way(Reserve, Tableau, Takes::UpTo(52)).refill(Reserve, &[Stock]),
        game("carpet", 1, "", NEVER, One, Nothing).wins(0).homes(4, up_in_suit).waste(1, 0)
            .beside(Waste, "1").beside(Reserve, "1*20").way(Waste, Reserve, Takes::One),
        game("odd-and-even", 2, "", NEVER, One, Nothing).wins(1).homes(0, by_twos).waste(1, 1)
            .beside(Reserve, "1*9").way(Waste, Reserve, Takes::One)
            .refill(Reserve, &[Waste, Stock]),
    ]
}

/// "3/1*2 4" is two piles of three with the last card open, and four open cards.
fn piles(text: &str) -> Vec<(usize, usize)> {
    let mut piles = Vec::new();
    for part in text.split_whitespace() {
        let (pile, times) = part.split_once('*').unwrap_or((part, "1"));
        let (cards, open) = pile.split_once('/').unwrap_or((pile, pile));
        let pile = (cards.parse().unwrap(), open.parse().unwrap());
        piles.extend(vec![pile; times.parse().unwrap()]);
    }
    piles
}

fn dealt(game: &RuleGame, role: ZoneRole) -> Vec<(usize, usize)> {
    let zones = game.spec().zones_of(role).into_iter();
    let open = |zone| game.zone(zone).iter().filter(|card| card.face_up).count();
    zones
        .map(|zone| (game.zone(zone).len(), open(zone)))
        .collect()
}

fn cards(game: &RuleGame, role: ZoneRole) -> Vec<Card> {
    let zones = game.spec().zones_of(role).into_iter();
    zones
        .flat_map(|zone| game.zone(zone))
        .map(|state| state.card)
        .collect()
}

/// The card that the next draw or refill from this kind of pile brings.
fn next(game: &RuleGame, role: ZoneRole) -> Option<Card> {
    cards(game, role).last().copied()
}

fn fans(game: &RuleGame) -> Vec<Vec<Card>> {
    let columns = game.spec().zones_of(Tableau).into_iter();
    columns
        .map(|zone| game.zone(zone).iter().map(|state| state.card).collect())
        .collect()
}

/// The fans are picked up from the left, each from its top card, and laid out in fours.
fn in_order_again(game: &RuleGame) -> Vec<Vec<Card>> {
    let fans = fans(game);
    let picked: Vec<_> = fans
        .iter()
        .flat_map(|fan| fan.iter().rev().copied())
        .collect();
    let mut again: Vec<Vec<_>> = picked
        .chunks(4)
        .map(|four| four.iter().rev().copied().collect())
        .collect();
    again.resize(fans.len(), Vec::new());
    again
}

impl Rules {
    fn check_deal(&self, game: &RuleGame) {
        let id = self.id;
        assert_eq!(dealt(game, Tableau), piles(self.columns), "{id}");
        for role in [Waste, Reserve, Cell, Discard] {
            let written = self.beside.iter().find(|(beside, _)| *beside == role);
            let empty_waste = role == Waste && matches!(self.supply, Supply::Waste(..));
            let written = written.map_or(if empty_waste { "0" } else { "" }, |(_, text)| text);
            assert_eq!(dealt(game, role), piles(written), "{id}: {role:?}");
        }
        assert_eq!(cards(game, Foundation).len(), self.dealt_home, "{id}");
        assert!(dealt(game, Stock).iter().all(|&(_, open)| open == 0));
        let all = game
            .view()
            .zones
            .iter()
            .map(|zone| zone.cards.len())
            .sum::<usize>();
        assert_eq!(all, 52 * self.decks, "{id}");
        if self.kings_low {
            for column in game.spec().zones_of(Tableau) {
                let king = |state: &CardState| state.card.rank == Rank::King;
                assert!(game
                    .zone(column)
                    .windows(2)
                    .all(|two| king(&two[0]) || !king(&two[1])));
            }
        }
    }

    fn won(&self, game: &RuleGame) -> bool {
        if game.spec().zones_of(Foundation).is_empty() {
            cards(game, Stock).is_empty()
        } else {
            cards(game, Foundation).len() + cards(game, Discard).len() == 52 * self.decks
        }
    }

    fn moves_together(&self, game: &RuleGame, run: &[CardState], to: ZoneId) -> bool {
        let built = |fit: Fit| run.windows(2).all(|two| fit(two[1].card, two[0].card));
        let vacant = |role| {
            let zones = game.spec().zones_of(role).into_iter();
            zones
                .filter(|&zone| zone != to && game.zone(zone).is_empty())
                .count()
        };
        run.len() == 1
            || match self.carry {
                Carry::One => false,
                Carry::Run(fit) => built(fit),
                Carry::Tail => true,
                Carry::ByCells => {
                    let columns = if self.gap == Gap::Any {
                        vacant(Tableau)
                    } else {
                        0
                    };
                    built(self.fit) && run.len() <= (vacant(Cell) + 1) << columns
                }
            }
    }

    fn allows(&self, game: &RuleGame, from: ZoneId, count: usize, to: ZoneId) -> bool {
        let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
        let source = game.zone(from);
        let run = &source[source.len() - count..];
        if from == to
            || matches!(role(from), Stock | Discard)
            || run.iter().any(|card| !card.face_up)
        {
            return false;
        }
        let (lead, target) = (run[0].card, game.zone(to));
        let way = |&(source, target_role, takes): &(ZoneRole, ZoneRole, Takes)| {
            (source, target_role) == (role(from), role(to))
                && match takes {
                    Takes::One => target.is_empty(),
                    Takes::UpTo(most) => target.len() < most,
                    Takes::OwnSuit => {
                        let cells = game.spec().zones_of(role(to));
                        let place = cells.iter().position(|&cell| cell == to);
                        target.is_empty() && place == Some(lead.suit as usize)
                    }
                    Takes::Run => target.is_empty() && self.moves_together(game, run, to),
                    Takes::Kings => lead.rank == Rank::King && target.len() < 3,
                }
        };
        if self
            .ways
            .iter()
            .any(|w| (count == 1 || matches!(w.2, Takes::Run)) && way(w))
        {
            return true;
        }
        if role(from) == Foundation && !self.back.contains(&role(to)) {
            return false;
        }
        match role(to) {
            Tableau => {
                let lands = match target.last() {
                    Some(top) => (self.fit)(lead, top.card) && target.len() + count <= self.most,
                    None => match self.gap {
                        Gap::Nothing => false,
                        Gap::Kings => lead.rank == Rank::King,
                        Gap::Any => true,
                        Gap::Waste => role(from) == Waste,
                        Gap::Last(count) => {
                            let columns = game.spec().zones_of(Tableau);
                            columns[columns.len() - count..].contains(&to)
                        }
                    },
                };
                let together =
                    matches!(role(from), Tableau | Cell) && self.moves_together(game, run, to);
                lands && (count == 1 || together)
            }
            Foundation => {
                let homes = game.spec().zones_of(Foundation);
                let home = homes.iter().position(|&home| home == to).unwrap();
                count == 1 && (self.home)(game, from, lead, home)
            }
            // Only a card from a home comes this far; the other ways are above.
            Cell => role(from) == Foundation && count == 1 && target.is_empty(),
            Reserve => {
                let from_columns = |way: &&(ZoneRole, ZoneRole, Takes)| way.0 == Tableau;
                role(from) == Foundation
                    && count == 1
                    && matches!(self.ways.iter().find(from_columns), Some((.., Takes::UpTo(most))) if target.len() < *most)
            }
            _ => false,
        }
    }

    fn check_moves(&self, game: &RuleGame) {
        let zones = (0..game.spec().zones.len() as u16).map(ZoneId);
        for from in zones.clone() {
            for to in zones.clone() {
                for count in 1..=game.zone(from).len() {
                    let action = Action::Move {
                        from,
                        to,
                        count: count as u8,
                    };
                    let written = self.allows(game, from, count, to);
                    assert_eq!(game.can_apply(action), written, "{}: {action:?}", self.id);
                }
            }
        }
        self.check_stock(game);
        self.check_covered_cards(game);
    }

    /// Whether the stock turns, and whether the fans are dealt again.
    fn check_stock(&self, game: &RuleGame) {
        let columns = || game.spec().zones_of(Tableau).into_iter();
        let stock = !cards(game, Stock).is_empty();
        let (draw, row) = match self.supply {
            Supply::None => (false, false),
            Supply::Rows(_) => (false, stock),
            Supply::FullRows => {
                let full = columns().all(|zone| !game.zone(zone).is_empty());
                (false, stock && full)
            }
            Supply::OccupiedRows => {
                let any = columns().any(|zone| !game.zone(zone).is_empty());
                (false, stock && any)
            }
            Supply::Waste(_, redeals) => {
                let again = redeals.is_none_or(|limit| game.redeals_used() < limit);
                let waste = !cards(game, Waste).is_empty();
                (
                    if stock {
                        !(self.one_in_hand && waste)
                    } else {
                        again && waste
                    },
                    false,
                )
            }
        };
        assert_eq!(game.can_apply(Action::Draw), draw, "{}", self.id);
        assert_eq!(game.can_apply(Action::DealRow), row, "{}", self.id);
        let again = match self.again {
            Again::Never => false,
            Again::InOrder => in_order_again(game) != fans(game),
            Again::Shuffled => game.redeals_used() < 2 && !cards(game, Tableau).is_empty(),
        };
        assert_eq!(game.can_apply(Action::Redeal), again, "{}", self.id);
    }

    fn check_covered_cards(&self, game: &RuleGame) {
        let columns = game.spec().zones_of(Tableau);
        let homes = game.spec().zones_of(Foundation);
        for &from in &columns {
            for index in 0..game.zone(from).len() {
                let card = game.zone(from)[index].card;
                for &to in columns.iter().chain(&homes) {
                    let lands = match homes.iter().position(|&home| home == to) {
                        Some(home) => (self.home)(game, from, card, home),
                        None => last(game, to).is_some_and(|top| (self.fit)(card, top)),
                    };
                    let covered = index + 1 < game.zone(from).len();
                    let written = self.pull_out
                        && game.remaining_buried_draw()
                        && covered
                        && from != to
                        && lands;
                    let index = index as u16;
                    let action = Action::ExtractBuried { from, index, to };
                    assert_eq!(game.can_apply(action), written, "{}: {action:?}", self.id);
                }
            }
        }
    }

    /// What the stock and the piles that fill themselves did.
    fn check_supply(&self, before: &RuleGame, action: Action, after: &RuleGame) {
        let id = self.id;
        let mut coming = cards(before, Stock);
        coming.reverse();
        match (action, self.supply) {
            (Action::Draw, Supply::Waste(draw, _)) if !coming.is_empty() => {
                let drawn = &coming[..draw.min(coming.len())];
                let waste = [cards(before, Waste), drawn.to_vec()].concat();
                assert_eq!(cards(after, Waste), waste, "{id}");
            }
            (Action::Draw, _) => {
                let mut turned = cards(after, Stock);
                turned.reverse();
                assert_eq!(turned, cards(before, Waste), "{id}");
            }
            (Action::DealRow, supply) => {
                let role = if let Supply::Rows(role) = supply {
                    role
                } else {
                    Tableau
                };
                let skips = |zone: &ZoneId| {
                    supply != Supply::OccupiedRows || !before.zone(*zone).is_empty()
                };
                let targets = before.spec().zones_of(role).into_iter().filter(skips);
                for (i, zone) in targets.enumerate() {
                    let mut pile: Vec<_> = before.zone(zone).iter().map(|c| c.card).collect();
                    pile.extend(coming.get(i));
                    self.sweep(&mut pile);
                    let now: Vec<_> = after.zone(zone).iter().map(|c| c.card).collect();
                    assert_eq!(now, pile, "{id}");
                }
            }
            (Action::Move { from, count, .. }, _) => {
                let emptied = before.zone(from).len() == usize::from(count);
                let role = before.spec().zones[from.index()].role;
                let new = match self.refill {
                    Some((filled, sources)) if emptied && filled == role => {
                        sources.iter().find_map(|&source| next(before, source))
                    }
                    _ => None,
                };
                if emptied {
                    assert_eq!(last(after, from), new, "{id}: {action:?}");
                }
            }
            (Action::Redeal, _) => {
                assert_eq!(cards(before, Foundation), cards(after, Foundation), "{id}");
                if self.again == Again::InOrder {
                    assert_eq!(fans(after), in_order_again(before), "{id}");
                } else {
                    let sorted = |game: &RuleGame| {
                        let mut left = cards(game, Tableau);
                        left.sort_unstable_by_key(|card| (card.rank.value(), card.suit as u8));
                        left
                    };
                    assert_eq!(sorted(before), sorted(after), "{id}");
                    let left = sorted(before).len();
                    let sizes = fans(after).iter().map(Vec::len).collect::<Vec<_>>();
                    let threes = (0..sizes.len()).map(|i| left.saturating_sub(3 * i).min(3));
                    assert_eq!(sizes, threes.collect::<Vec<_>>(), "{id}");
                    assert!(left < 12 || fans(before) != fans(after), "{id}");
                }
            }
            (Action::ExtractBuried { from, index, to }, _) => {
                let mut covers = before.zone(from).to_vec();
                let card = covers.remove(index.into());
                assert_eq!(after.zone(from), covers, "{id}");
                assert_eq!(after.zone(to).last(), Some(&card), "{id}");
                assert!(!after.remaining_buried_draw(), "{id}");
            }
            _ => {}
        }
        if let Some(fit) = self.sweeps {
            for home in after.spec().zones_of(Foundation) {
                let home: Vec<_> = after.zone(home).iter().map(|state| state.card).collect();
                let built = home.windows(2).all(|two| fit(two[1], two[0]));
                assert!(home.is_empty() || home.len() == 13 && built, "{id}");
            }
            for column in after.spec().zones_of(Tableau) {
                let mut open = after.zone(column).to_vec();
                open.retain(|card| card.face_up);
                let mut open: Vec<_> = open.iter().map(|state| state.card).collect();
                assert!(!self.sweep(&mut open), "{id}: a whole suit stays");
            }
        }
        for (pile, _) in self.beside.iter().filter(|(_, piles)| piles.contains("/1")) {
            for zone in after.spec().zones_of(*pile) {
                assert!(
                    after.zone(zone).last().is_none_or(|card| card.face_up),
                    "{id}"
                );
            }
        }
        for column in after.spec().zones_of(Tableau) {
            assert!(
                after.zone(column).last().is_none_or(|card| card.face_up),
                "{id}"
            );
        }
        assert_eq!(after.is_won(), self.won(after), "{id}");
    }

    /// Takes thirteen cards that go home off the end of this column.
    fn sweep(&self, column: &mut Vec<Card>) -> bool {
        let (Some(fit), Some(rest)) = (self.sweeps, column.len().checked_sub(13)) else {
            return false;
        };
        let suit = &column[rest..];
        let whole = suit.windows(2).all(|two| fit(two[1], two[0]));
        if whole {
            column.truncate(rest);
        }
        whole
    }

    /// Turn the stock to its very end.
    fn turn_stock(&self, game: &mut RuleGame) {
        for _ in 0..400 {
            self.check_stock(game);
            let turn = [Action::Draw, Action::DealRow];
            let Some(action) = turn.into_iter().find(|&action| game.can_apply(action)) else {
                break;
            };
            let before = game.clone();
            game.apply(action).unwrap();
            self.check_supply(&before, action, game);
        }
    }

    /// Play at random, a little cleverly, so that all kinds of moves turn up.
    fn play(&self, seed: u64) {
        let mut game = start(self.id, seed);
        self.check_deal(&game);
        let opening = game.clone();
        let mut save = SaveGame::new(game.deal_id());
        let homes = game.spec().zones_of(Foundation);
        let columns = game.spec().zones_of(Tableau);
        let mut pick = seed + 1;
        for _ in 0..150 {
            self.check_moves(&game);
            let legal = game.legal_actions();
            let playing = game.outcome() == Outcome::Playing;
            if legal.is_empty() || !playing {
                break;
            }
            pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let home = |action: &&Action| match action {
                Action::Move { from, to, .. } => homes.contains(to) && !homes.contains(from),
                _ => false,
            };
            let mut choice: Vec<_> = legal.iter().filter(home).collect();
            if choice.is_empty() || pick >> 61 == 0 {
                choice = legal.iter().collect();
                // Every other time the shortest column is emptied first.
                let height = |action: &&Action| match action {
                    Action::Move { from, to, .. } if columns.contains(from) => {
                        let gap = columns.contains(to) && game.zone(*to).is_empty();
                        game.zone(*from).len() + if gap { 100 } else { 0 }
                    }
                    _ => 100,
                };
                if seed % 2 == 1 && pick >> 62 != 0 {
                    let least = choice.iter().map(height).min().unwrap();
                    choice.retain(|action| height(action) == least);
                }
            }
            let action = *choice[(pick >> 33) as usize % choice.len()];
            let before = game.clone();
            game.apply(action).unwrap();
            save.actions.push(action);
            self.check_supply(&before, action, &game);
        }
        if !game.is_won() {
            let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(saved.replay().unwrap(), game, "{}", self.id);
        }
        while game.undo() {}
        assert_eq!(game.view(), opening.view(), "{}", self.id);
        self.turn_stock(&mut game);
    }

    /// Look for boards with an empty column, which random play seldom reaches.
    fn check_gaps(&self) {
        for seed in 0..4 {
            let left = Count::new(10);
            first_win(start(self.id, seed), 60, 10, |game| {
                let columns = game.spec().zones_of(Tableau).into_iter();
                let least = columns.map(|zone| game.zone(zone).len()).min();
                if least == Some(0) && left.get() > 0 {
                    left.set(left.get() - 1);
                    self.check_moves(game);
                }
                self.worth(game) - 20 * least.unwrap_or(0) as i64
            });
        }
    }

    /// What a position is worth to the player who looks for a win.
    fn worth(&self, game: &RuleGame) -> i64 {
        let columns = game.spec().zones_of(Tableau).into_iter();
        let order = columns
            .flat_map(|zone| game.zone(zone).windows(2))
            .map(|two| {
                if !two[0].face_up {
                    -6
                } else if (self.fit)(two[1].card, two[0].card) {
                    3
                } else if two[1].card.rank > two[0].card.rank {
                    -3
                } else {
                    -1
                }
            });
        let count = |role| cards(game, role).len() as i64;
        20 * count(Foundation) + order.sum::<i64>() - 2 * count(Cell) - count(Stock)
    }
}

/// Several games at a time, because there are so many.
fn for_each_game(check: impl Fn(&Rules) + Sync) {
    let next = Mutex::new(games().into_iter());
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, usize::from) {
            scope.spawn(|| loop {
                let rules = next.lock().unwrap().next();
                let Some(rules) = rules else { break };
                check(&rules);
            });
        }
    });
}

#[test]
fn deals_moves_and_stocks_follow_the_written_rules() {
    for_each_game(|rules| (0..8).for_each(|seed| rules.play(seed)));
}

#[test]
fn games_can_be_won() {
    for_each_game(|rules| {
        let Some(seed) = rules.wins else {
            return rules.check_gaps();
        };
        let win = |width| first_win(start(rules.id, seed), 500, width, |game| rules.worth(game));
        let won = win(6).or_else(|| win(20));
        let mut game = won.unwrap_or_else(|| panic!("{} #{seed}", rules.id));
        // The way to the win passes boards that random play does not reach.
        while game.undo() {
            rules.check_moves(&game);
        }
    });
}
