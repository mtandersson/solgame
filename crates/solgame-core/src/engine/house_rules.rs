//! A player's own rules: a few typed settings changed on a built-in game.
//!
//! The changed settings are spelled out in the game ID, for example
//! `klondike-draw1--d2-r1-ea` for Klondike with two cards drawn at a time, one
//! redeal and any card in an empty column. The ID alone rebuilds the rules, so a
//! save, a history record or a favourite never depends on a list of variants
//! that the player may since have edited or deleted. The rule revision is the
//! built-in game's, so changing that game also retires saves of its variants.
//!
//! These encodings are stored in players' files. Never change what a released
//! part means; add a new letter instead.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use super::registry::{self, BoardProfile, Entry, Grid, RuleText, Strip};
use super::rule_text;
use super::{
    ColourRule, EmptyAccepts, GameId, GameSpec, Link, MaxRun, MoveRule, RankStep, Redeals,
    SuitRule, ZoneRole,
};
use crate::{Card, Rank, Suit};

mod size;
use size::Size;
pub use size::{COLUMNS, MAX_CELLS, MAX_DECKS};

/// Separates the built-in ID from the changes. No built-in ID contains it.
const SEPARATOR: &str = "--";
pub const MAX_DRAW: u8 = 5;
pub const MAX_REDEALS: u8 = 9;

/// Which cards may start an empty column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyColumns {
    Any,
    Kings,
    Nothing,
}

impl EmptyColumns {
    const fn accepts(self) -> EmptyAccepts {
        match self {
            Self::Any => EmptyAccepts::Any,
            Self::Kings => EmptyAccepts::Rank(Rank::King),
            Self::Nothing => EmptyAccepts::None,
        }
    }

    fn from_accepts(rule: EmptyAccepts) -> Option<Self> {
        [Self::Any, Self::Kings, Self::Nothing]
            .into_iter()
            .find(|choice| choice.accepts() == rule)
    }
}

/// Which suits may lie on each other in a column. The ranks stay the game's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Build {
    SameSuit,
    Alternating,
    SameColour,
    OtherSuit,
    AnySuit,
}

impl Build {
    pub const ALL: [Self; 5] = [
        Self::SameSuit,
        Self::Alternating,
        Self::SameColour,
        Self::OtherSuit,
        Self::AnySuit,
    ];

    const fn link(self, rank: RankStep) -> Link {
        let (colour, suit) = match self {
            Self::SameSuit => (ColourRule::Any, SuitRule::Same),
            Self::Alternating => (ColourRule::Alternating, SuitRule::Any),
            Self::SameColour => (ColourRule::Same, SuitRule::Any),
            Self::OtherSuit => (ColourRule::Any, SuitRule::Different),
            Self::AnySuit => (ColourRule::Any, SuitRule::Any),
        };
        Link { rank, colour, suit }
    }

    fn from_link(link: Link) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|build| build.link(link.rank) == link)
    }

    const fn letter(self) -> char {
        match self {
            Self::SameSuit => 's',
            Self::Alternating => 'a',
            Self::SameColour => 'c',
            Self::OtherSuit => 'o',
            Self::AnySuit => 'n',
        }
    }
}

/// How many cards may move from column to column in one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Together {
    One,
    /// As many as could be moved one by one over the free cells and empty columns.
    Spaces,
    Runs,
}

impl Together {
    pub const ALL: [Self; 3] = [Self::One, Self::Spaces, Self::Runs];

    const fn of(rule: MaxRun) -> Option<Self> {
        match rule {
            MaxRun::One => Some(Self::One),
            MaxRun::OneWithEmptyBuffers | MaxRun::FreeCells | MaxRun::FreeCellsOnly => {
                Some(Self::Spaces)
            }
            MaxRun::Unlimited | MaxRun::UnlimitedWithEmptyBuffers => Some(Self::Runs),
            MaxRun::OneWithZoneBuffers
            | MaxRun::OneToEmpty
            | MaxRun::WholePile
            | MaxRun::WholeRun
            | MaxRun::OneOrWholeRun
            | MaxRun::WholeRunOfSeveral => None,
        }
    }

    const fn letter(self) -> char {
        match self {
            Self::One => '1',
            Self::Spaces => 's',
            Self::Runs => 'r',
        }
    }
}

/// Settings of a game. In a set of changes `None` keeps the built-in rule; in
/// [`HouseRules::of`] it means that the game does not have the setting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HouseRules {
    /// Cards turned from the stock at a time.
    pub draw: Option<u8>,
    pub redeals: Option<Redeals>,
    pub empty: Option<EmptyColumns>,
    pub build: Option<Build>,
    pub together: Option<Together>,
    pub columns: Option<u8>,
    pub cells: Option<u8>,
    pub decks: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HouseRuleError {
    /// Every setting equals the built-in rule.
    Unchanged,
    /// The game has no such setting, or the value does not work in it.
    Draw,
    Redeals,
    Empty,
    Build,
    Together,
    /// The game keeps its own number of columns, cells or decks.
    Size,
    /// The cards do not make a table with this many piles.
    Cards,
    UnknownGame,
}

impl std::fmt::Display for HouseRuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unchanged => "These are already the game’s own rules.",
            Self::Draw => "This game cannot draw that many cards.",
            Self::Redeals => "This game cannot use that redeal limit.",
            Self::Empty => "This game cannot use that rule for empty columns.",
            Self::Build => "This game could not be won with columns built like that.",
            Self::Together => "Without free cells, this needs empty columns that take any card.",
            Self::Size => "This game cannot have a table of that size.",
            Self::Cards => "There are not enough cards for this many columns.",
            Self::UnknownGame => "This game does not take your own rules.",
        })
    }
}
impl std::error::Error for HouseRuleError {}

impl HouseRules {
    /// The current value of every setting the player may change in this game.
    pub fn of(spec: &GameSpec) -> Self {
        // Turns of their own count on the stock and the table as they are.
        if spec.course.is_some()
            || spec
                .stock
                .is_some_and(|stock| stock.redeals == Redeals::OneMoreEachPass)
        {
            return Self::default();
        }
        let stock = spec.stock.filter(|_| spec.gather.is_none());
        Self {
            draw: stock.filter(|_| max_draw(spec) > 1).map(|stock| stock.draw),
            redeals: stock.map(|stock| stock.redeals),
            empty: empty_columns(spec),
            build: column_build(spec),
            together: together(spec),
            ..Self::default()
        }
        .with_size(Size::of(spec))
    }

    const fn with_size(self, size: Size) -> Self {
        Self {
            columns: size.columns,
            cells: size.cells,
            decks: size.decks,
            ..self
        }
    }

    const fn size(self) -> Size {
        Size {
            columns: self.columns,
            cells: self.cells,
            decks: self.decks,
        }
    }

    /// The changes in size alone.
    fn new_size(self, own: Self) -> Size {
        Size {
            columns: self.columns.filter(|_| self.columns != own.columns),
            cells: self.cells.filter(|_| self.cells != own.cells),
            decks: self.decks.filter(|_| self.decks != own.decks),
        }
    }

    /// The game with its new size, which the other settings then build on.
    fn resized(self, spec: &GameSpec) -> Result<Cow<'_, GameSpec>, HouseRuleError> {
        let own = Self::of(spec);
        let size = self.new_size(own);
        if size.is_empty() {
            return Ok(Cow::Borrowed(spec));
        }
        let fits = |new: Option<u8>, own: Option<u8>, range: std::ops::RangeInclusive<u8>| {
            new.is_none_or(|n| own.is_some() && range.contains(&n))
        };
        if !fits(size.columns, own.columns, COLUMNS)
            || !fits(size.cells, own.cells, 0..=MAX_CELLS)
            || !fits(size.decks, own.decks, 1..=MAX_DECKS)
        {
            return Err(HouseRuleError::Size);
        }
        size.apply(spec)
            .map(Cow::Owned)
            .ok_or(HouseRuleError::Cards)
    }

    /// Every setting of the game with this ID, built-in or not.
    pub fn in_force(id: &str) -> Option<Self> {
        let Some((base, changes)) = parts(id) else {
            return built_in(id).map(|entry| Self::of(entry.spec()));
        };
        let spec = changes.resized(base.spec()).ok()?;
        let own = changes.own_with_spaces(&spec);
        Some(Self {
            draw: changes.draw.or(own.draw),
            redeals: changes.redeals.or(own.redeals),
            empty: changes.empty.or(own.empty),
            build: changes.build.or(own.build),
            together: changes.together.or(own.together),
            ..own.with_size(spec_size(base.spec(), changes))
        })
    }

    pub fn is_empty(self) -> bool {
        self == Self::default()
    }

    /// What an empty column takes with these changes.
    fn takes_any(self, spec: &GameSpec) -> bool {
        self.empty.map_or_else(
            || between(spec).is_some_and(|rule| rule.empty == EmptyAccepts::Any),
            |empty| empty == EmptyColumns::Any,
        )
    }

    /// Whether [`Together::Spaces`] means more than one card with these rules.
    fn has_spaces(self, spec: &GameSpec) -> bool {
        // Deep or suited cells count only where the game itself moves runs through them.
        let by_cells = spec.first_of(ZoneRole::Cell).is_some()
            && between(spec).is_some_and(|rule| rule.max_run == MaxRun::OneWithEmptyBuffers);
        has_cells(spec) || by_cells || self.takes_any(spec)
    }

    /// The game's own settings, as the changed rule for empty columns leaves them:
    /// moving over empty columns is moving one card when they do not take any card.
    fn own_with_spaces(self, spec: &GameSpec) -> Self {
        let mut own = Self::of(spec);
        if between(spec).is_some_and(|rule| rule.max_run == MaxRun::OneWithEmptyBuffers)
            && !self.takes_any(spec)
            && spec.first_of(ZoneRole::Cell).is_none()
        {
            own.together = own.together.map(|_| Together::One);
        }
        own
    }

    /// Drop settings that equal the built-in rule, so equal rules get one ID.
    /// `spec` has its new size already.
    fn changes_to(self, spec: &GameSpec) -> Self {
        let own = self.own_with_spaces(spec);
        // Without any space, moving over spaces is moving one card. Say so only
        // where the game does not move whole runs instead.
        let idle = self.together == Some(Together::Spaces)
            && !self.has_spaces(spec)
            && own.together != Some(Together::Runs);
        Self {
            draw: self.draw.filter(|_| self.draw != own.draw),
            redeals: if self.draw == Some(1)
                && self.redeals.or(own.redeals) == Some(Redeals::OneFewerEachPass)
            {
                // Single cards leave no further pass, which is no redeals.
                Some(Redeals::Limited(0))
            } else {
                self.redeals.filter(|_| self.redeals != own.redeals)
            },
            empty: self.empty.filter(|_| self.empty != own.empty),
            build: self.build.filter(|_| self.build != own.build),
            together: self
                .together
                .filter(|_| self.together != own.together && !idle),
            ..Self::default()
        }
    }

    /// The changes with one spelling, checked, and the game they are made in.
    fn settle(self, spec: &GameSpec) -> Result<(Self, Cow<'_, GameSpec>), HouseRuleError> {
        let sized = self.resized(spec)?;
        let size = self.new_size(Self::of(spec));
        let changes = self.changes_to(&sized);
        changes.check(&sized)?;
        let changes = changes.with_size(size);
        if changes.is_empty() {
            return Err(HouseRuleError::Unchanged);
        }
        Ok((changes, sized))
    }

    /// Whether these changes, from [`HouseRules::changes_to`], work in the game.
    fn check(self, spec: &GameSpec) -> Result<(), HouseRuleError> {
        let own = Self::of(spec);
        if let Some(draw) = self.draw {
            if own.draw.is_none() || !(1..=max_draw(spec)).contains(&draw) {
                return Err(HouseRuleError::Draw);
            }
        }
        if let Some(redeals) = self.redeals {
            if own.redeals.is_none()
                || match redeals {
                    Redeals::Unlimited => false,
                    Redeals::Limited(limit) => limit > MAX_REDEALS,
                    Redeals::OneFewerEachPass | Redeals::OneMoreEachPass => true,
                }
            {
                return Err(HouseRuleError::Redeals);
            }
        }
        if let Some(empty) = self.empty {
            // Kings start a column only where columns are built downwards.
            if own.empty.is_none() || (empty == EmptyColumns::Kings && !builds_down(spec)) {
                return Err(HouseRuleError::Empty);
            }
        }
        if let Some(build) = self.build {
            if own.build.is_none() || !build_choices(spec).contains(&build) {
                return Err(HouseRuleError::Build);
            }
        }
        if let Some(together) = self.together {
            if own.together.is_none()
                || (together == Together::Spaces && !(self.has_spaces(spec) && moves_ordered(spec)))
            {
                return Err(HouseRuleError::Together);
            }
        }
        Ok(())
    }

    fn suffix(self) -> String {
        let mut parts = Vec::new();
        if let Some(draw) = self.draw {
            parts.push(format!("d{draw}"));
        }
        match self.redeals {
            Some(Redeals::Unlimited) => parts.push("ru".into()),
            Some(Redeals::Limited(limit)) => parts.push(format!("r{limit}")),
            // Never a change, only the rule of the game itself; see `check`.
            Some(Redeals::OneFewerEachPass | Redeals::OneMoreEachPass) | None => (),
        }
        match self.empty {
            Some(EmptyColumns::Any) => parts.push("ea".into()),
            Some(EmptyColumns::Kings) => parts.push("ek".into()),
            Some(EmptyColumns::Nothing) => parts.push("en".into()),
            None => (),
        }
        parts.extend(self.build.map(|build| format!("b{}", build.letter())));
        parts.extend(
            self.together
                .map(|together| format!("m{}", together.letter())),
        );
        for (letter, number) in [('c', self.columns), ('f', self.cells), ('p', self.decks)] {
            parts.extend(number.map(|number| format!("{letter}{number}")));
        }
        parts.join("-")
    }

    /// Accepts any order; callers compare the canonical ID with the original.
    fn parse(suffix: &str) -> Option<Self> {
        let mut rules = Self::default();
        for part in suffix.split('-') {
            let mut chars = part.chars();
            let name = chars.next()?;
            if matches!(name, 'c' | 'f' | 'p') {
                let number = Some(chars.as_str().parse().ok()?);
                match name {
                    'c' => rules.columns = number,
                    'f' => rules.cells = number,
                    _ => rules.decks = number,
                }
                continue;
            }
            let value = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            let digit = value.to_digit(10).map(|digit| digit as u8);
            match (name, value) {
                ('d', _) => rules.draw = Some(digit?),
                ('r', 'u') => rules.redeals = Some(Redeals::Unlimited),
                ('r', _) => rules.redeals = Some(Redeals::Limited(digit?)),
                ('e', 'a') => rules.empty = Some(EmptyColumns::Any),
                ('e', 'k') => rules.empty = Some(EmptyColumns::Kings),
                ('e', 'n') => rules.empty = Some(EmptyColumns::Nothing),
                ('b', _) => {
                    rules.build = Some(Build::ALL.into_iter().find(|b| b.letter() == value)?);
                }
                ('m', _) => {
                    rules.together = Some(Together::ALL.into_iter().find(|t| t.letter() == value)?);
                }
                _ => return None,
            }
        }
        Some(rules)
    }

    /// Short text for the changes, e.g. `draw 2, 1 redeal, any card in empty columns`.
    pub fn describe(self) -> String {
        let mut text = String::new();
        let mut add = |part: &str| {
            if !text.is_empty() {
                text.push_str(", ");
            }
            text.push_str(part);
        };
        let count = |n: u8, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
        if let Some(decks) = self.decks {
            add(&count(decks, "deck"));
        }
        if let Some(columns) = self.columns {
            add(&count(columns, "column"));
        }
        match self.cells {
            Some(0) => add("no free cells"),
            Some(cells) => add(&count(cells, "free cell")),
            None => (),
        }
        if let Some(draw) = self.draw {
            add(&format!("draw {draw}"));
        }
        match self.redeals {
            Some(Redeals::Unlimited) => add("unlimited redeals"),
            Some(Redeals::Limited(0)) => add("no redeals"),
            Some(Redeals::Limited(1)) => add("1 redeal"),
            Some(Redeals::Limited(limit)) => add(&format!("{limit} redeals")),
            Some(Redeals::OneFewerEachPass | Redeals::OneMoreEachPass) | None => (),
        }
        match self.empty {
            Some(EmptyColumns::Any) => add("any card in empty columns"),
            Some(EmptyColumns::Kings) => add("only kings in empty columns"),
            Some(EmptyColumns::Nothing) => add("empty columns stay empty"),
            None => (),
        }
        match self.build {
            Some(Build::SameSuit) => add("build in the same suit"),
            Some(Build::Alternating) => add("build in alternating colours"),
            Some(Build::SameColour) => add("build in the same colour"),
            Some(Build::OtherSuit) => add("build on other suits"),
            Some(Build::AnySuit) => add("build in any suit"),
            None => (),
        }
        match self.together {
            Some(Together::One) => add("move one card at a time"),
            Some(Together::Spaces) => add("move as many cards as spaces allow"),
            Some(Together::Runs) => add("move whole runs"),
            None => (),
        }
        text
    }

    /// Validate these settings for a built-in game and return the variant's entry.
    pub fn apply(self, base: &str) -> Result<&'static Entry, HouseRuleError> {
        let entry = built_in(base).ok_or(HouseRuleError::UnknownGame)?;
        let (changes, _) = self.settle(entry.spec())?;
        let id = format!("{base}{SEPARATOR}{}", changes.suffix());
        lookup(&id).ok_or(HouseRuleError::UnknownGame)
    }
}

fn built_in(id: &str) -> Option<&'static Entry> {
    registry::entries()
        .iter()
        .find(|entry| entry.id().as_str() == id)
}

/// The built-in game and the changes in a variant's ID, if it is one.
pub fn parts(id: &str) -> Option<(&'static Entry, HouseRules)> {
    // Tables ask often, and a new size means dealing the game to see that it fits.
    static KNOWN: LazyLock<Mutex<HashMap<String, (&'static Entry, HouseRules)>>> =
        LazyLock::new(Mutex::default);
    let (base, suffix) = id.split_once(SEPARATOR)?;
    let known = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(&found) = known().get(id) {
        return Some(found);
    }
    let found = read_parts(base, suffix)?;
    known().insert(id.to_owned(), found);
    Some(found)
}

fn read_parts(base: &str, suffix: &str) -> Option<(&'static Entry, HouseRules)> {
    let entry = built_in(base)?;
    let changes = HouseRules::parse(suffix)?;
    // One spelling per rule set: anything else would split its history.
    let settled = |changes: HouseRules| {
        changes
            .settle(entry.spec())
            .is_ok_and(|(settled, _)| settled == changes)
    };
    let known = settled(changes) || {
        // Many games with cells moved single cards once. Variants that players made
        // to move runs there keep their ID, although it says nothing new now.
        let rest = HouseRules {
            together: None,
            ..changes
        };
        changes.together == Some(Together::Spaces)
            && entry.spec().first_of(ZoneRole::Cell).is_some()
            && rest
                .own_with_spaces(&*changes.resized(entry.spec()).ok()?)
                .together
                == Some(Together::Spaces)
            && (rest.is_empty() || settled(rest))
    };
    (known && changes.suffix() == suffix).then_some((entry, changes))
}

/// The size of the game with these changes, for the numbers that can change.
fn spec_size(base: &GameSpec, changes: HouseRules) -> Size {
    let own = Size::of(base);
    let new = changes.size();
    Size {
        columns: new.columns.or(own.columns),
        cells: new.cells.or(own.cells),
        decks: new.decks.or(own.decks),
    }
}

/// A different built-in game that already plays by exactly these rules.
pub fn equal_built_in(variant: &GameSpec) -> Option<&'static Entry> {
    let own = essence(variant);
    registry::entries().iter().find(|entry| {
        let spec = entry.spec();
        // Cheap tests first: the dialog asks in every frame.
        spec.decks == variant.decks
            && spec.zones.len() == variant.zones.len()
            && spec.deal == variant.deal
            && spec.rules.len() == variant.rules.len()
            && essence(spec) == own
    })
}

/// The rules alone, without what the piles are called, where they stand and in
/// which order they and the moves are listed.
fn essence(spec: &GameSpec) -> GameSpec {
    let mut spec = spec.clone();
    spec.id = GameId::new("");
    spec.title.clear();
    spec.rules_revision = 0;
    for rule in &mut spec.rules {
        if moves_singles(rule) {
            rule.run = rule.onto;
        }
    }
    spec.rules
        .sort_by_key(|rule| (rule.from as u8, rule.to as u8));
    // Piles that name each other by number keep their order.
    if spec.zones.iter().all(|zone| {
        zone.blocked_by.is_empty()
            && zone.opens_after.is_none()
            && zone.sleeps_until.is_none()
            && zone.refilled_by.is_empty()
            && zone.foundation_indicator.is_none()
    }) {
        spec.zones.sort_by_key(|zone| zone.role as u8);
        for zone in &mut spec.zones {
            zone.name.clear();
            zone.grid = (0, 0);
        }
    }
    spec
}

static VARIANTS: LazyLock<Mutex<HashMap<String, &'static Entry>>> = LazyLock::new(Mutex::default);

/// Resolve a variant's ID. Entries live as long as the program, like built-ins;
/// only valid canonical IDs are kept, so there can never be many of them.
pub(super) fn lookup(id: &str) -> Option<&'static Entry> {
    if !id.contains(SEPARATOR) {
        return None;
    }
    let mut known = VARIANTS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(entry) = known.get(id) {
        return Some(entry);
    }
    let entry: &'static Entry = Box::leak(Box::new(build(id)?));
    known.insert(id.to_owned(), entry);
    Some(entry)
}

fn build(id: &str) -> Option<Entry> {
    let (base, changes) = parts(id)?;
    let sized = changes.resized(base.spec()).ok()?;
    let was_any = HouseRules::of(&sized).empty == Some(EmptyColumns::Any);
    let mut spec = sized.into_owned();
    spec.id = GameId::new(id);
    let described = changes.describe();
    // "Klondike (draw three)" with another draw count is just "Klondike".
    let title = spec.title.clone();
    let name = match title.split_once(" (") {
        Some((name, _)) if changes.draw.is_some() => name,
        _ => title.as_str(),
    };
    spec.title = format!("{name}: {described}");
    if let Some(stock) = &mut spec.stock {
        stock.draw = changes.draw.unwrap_or(stock.draw);
        stock.redeals = changes.redeals.unwrap_or(stock.redeals);
    }
    if let Some(empty) = changes.empty {
        let cells = spec.first_of(ZoneRole::Cell).is_some();
        for rule in &mut spec.rules {
            if rule.to != ZoneRole::Tableau {
                continue;
            }
            rule.empty = empty.accepts();
            // A vacant column carries part of a long move only if it takes any card.
            rule.max_run = match rule.max_run {
                MaxRun::FreeCells if empty != EmptyColumns::Any => MaxRun::FreeCellsOnly,
                MaxRun::FreeCellsOnly if empty == EmptyColumns::Any && !was_any => {
                    MaxRun::FreeCells
                }
                MaxRun::OneWithEmptyBuffers if empty != EmptyColumns::Any && !cells => MaxRun::One,
                MaxRun::UnlimitedWithEmptyBuffers if empty != EmptyColumns::Any && cells => {
                    MaxRun::UnlimitedWithEmptyBuffers
                }
                MaxRun::UnlimitedWithEmptyBuffers | MaxRun::OneToEmpty
                    if empty != EmptyColumns::Any =>
                {
                    MaxRun::Unlimited
                }
                other => other,
            };
        }
    }
    if let Some(build) = changes.build {
        set_build(&mut spec, build);
    }
    if let Some(together) = changes.together {
        set_together(&mut spec, together);
    }
    spec.validate().ok()?;

    let mut metadata = *base.metadata();
    metadata.name = leak(spec.title.clone());
    metadata.other_names = &[];
    let resized = !changes.size().is_empty();
    metadata.desktop.board = if resized {
        BoardProfile::Grid(Grid::Large)
    } else {
        shared_board(metadata.desktop.board, &spec)
    };
    // What the game leaves to its rules follows the changed ones.
    // Hand-written sentences about building and runs would be wrong now.
    let mut written = metadata.written;
    if resized {
        written = RuleText {
            layout: leak(size::layout_text(&spec)?),
            objective: "",
            stock: "",
            ..written
        };
    }
    if resized || changes.build.is_some() || changes.together.is_some() {
        written.moves = &[];
    }
    let kept = (!resized).then_some(metadata.written);
    let mut texts = std::iter::once(written).chain(kept);
    let text = texts.find_map(|written| {
        rule_text::complete(written, &spec, metadata.family).map(|rules| (rules, written))
    });
    metadata.rules = match text {
        Some((rules, written)) => rules_text(rules, written, &spec, changes, &described),
        None if resized => return None,
        None => rules_text(metadata.rules, metadata.rules, &spec, changes, &described),
    };
    Some(Entry::derived(Arc::new(spec), metadata))
}

fn set_build(spec: &mut GameSpec, build: Build) {
    let Some(old) = between(spec).copied() else {
        return;
    };
    let onto = build.link(old.onto.rank);
    // Cards that moved together before still do, if they can still lie together.
    let run = if within(old.run, onto) || old.run.rank == RankStep::Any {
        old.run
    } else {
        onto
    };
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau && rule.onto.rank != RankStep::Never {
            rule.onto = onto;
        }
        if rule.run == old.run {
            rule.run = run;
        }
        // Cards that go one by one through the cells need only fit where they land.
        if matches!(rule.max_run, MaxRun::FreeCells | MaxRun::FreeCellsOnly)
            && rule.run.rank != RankStep::Any
        {
            rule.run = rule.onto;
        }
        // Runs that build like the columns have no mixed runs beside them.
        if rule.max_run == MaxRun::UnlimitedWithEmptyBuffers && rule.run == rule.onto {
            rule.max_run = MaxRun::Unlimited;
        }
    }
}

fn set_together(spec: &mut GameSpec, together: Together) {
    let cells = has_cells(spec);
    let own_way = spec.first_of(ZoneRole::Cell).is_some();
    let columns = |rule: &MoveRule| (rule.from, rule.to) == (ZoneRole::Tableau, ZoneRole::Tableau);
    for rule in spec.rules.iter_mut().filter(|rule| columns(rule)) {
        // What a run is matters only from now on.
        if moves_singles(rule) {
            rule.run = rule.onto;
        }
        rule.max_run = match together {
            Together::One => MaxRun::One,
            Together::Runs => MaxRun::Unlimited,
            Together::Spaces if own_way && rule.max_run == MaxRun::OneWithEmptyBuffers => {
                MaxRun::OneWithEmptyBuffers
            }
            Together::Spaces => match (cells, rule.empty == EmptyAccepts::Any) {
                (true, true) => MaxRun::FreeCells,
                (true, false) => MaxRun::FreeCellsOnly,
                (false, _) => MaxRun::OneWithEmptyBuffers,
            },
        };
    }
}

/// Variants always play on the shared table. A built-in game with a table of its
/// own declares no board for it, so name the shared board with the same piles.
fn shared_board(declared: BoardProfile, spec: &GameSpec) -> BoardProfile {
    let count = |role| spec.zones_of(role).len();
    match (
        declared,
        count(ZoneRole::Tableau),
        count(ZoneRole::Cell),
        count(ZoneRole::Foundation),
    ) {
        (BoardProfile::Automatic, 7, 0, 4) => BoardProfile::Columns(Strip::SevenSuited),
        (BoardProfile::Automatic, 8, 4, 4) => BoardProfile::Columns(Strip::Cells),
        (BoardProfile::Automatic, _, 1.., _) if spec.stock.is_none() => {
            BoardProfile::Grid(Grid::StockLattice { fan_height: 400 })
        }
        _ => declared,
    }
}

/// `written` tells which parts of `base` the game wrote by hand: they still
/// describe the original rules.
fn rules_text(
    base: RuleText,
    written: RuleText,
    spec: &GameSpec,
    changes: HouseRules,
    described: &str,
) -> RuleText {
    // The hand-written tip and layout may still speak of the original rules.
    let own = format!("Your own rules, which replace any other rule here: {described}.");
    let mut moves = vec![leak(own)];
    if !written.moves.is_empty() && (changes.build.is_some() || changes.together.is_some()) {
        moves.extend(rule_text::columns(spec).into_iter().map(leak));
    }
    moves.extend(base.moves);
    let stock = match spec.stock {
        Some(policy)
            if !written.stock.is_empty()
                && (changes.draw.is_some() || changes.redeals.is_some()) =>
        {
            let mut text = match policy.draw {
                1 => "Your own rules: turn one card at a time onto the waste.".to_owned(),
                draw => {
                    format!("Your own rules: turn up to {draw} cards at a time onto the waste.")
                }
            };
            text.push(' ');
            match policy.redeals {
                Redeals::Unlimited => {
                    text.push_str("Recycle the waste whenever the stock runs out.")
                }
                Redeals::OneFewerEachPass => {
                    text.push_str("Each pass turns one card fewer at a time, down to one.")
                }
                Redeals::OneMoreEachPass => {
                    text.push_str("Each pass turns another number of cards at a time.")
                }
                Redeals::Limited(0) => text.push_str("The waste cannot be recycled."),
                Redeals::Limited(1) => text.push_str("The waste can be recycled once."),
                Redeals::Limited(limit) => {
                    let _ = write!(text, "The waste can be recycled {limit} times.");
                }
            }
            let _ = write!(text, " Otherwise: {}", base.stock);
            leak(text)
        }
        _ => base.stock,
    };
    RuleText {
        summary: leak(format!("Your own rules: {described}.")),
        stock,
        moves: Vec::leak(moves),
        ..base
    }
}

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// What an empty column may be set to take in this game.
pub fn empty_choices(spec: &GameSpec) -> Vec<EmptyColumns> {
    [
        EmptyColumns::Any,
        EmptyColumns::Kings,
        EmptyColumns::Nothing,
    ]
    .into_iter()
    .filter(|&choice| choice != EmptyColumns::Kings || builds_down(spec))
    .collect()
}

/// The most cards a draw may turn: they must all fit on the waste.
pub fn max_draw(spec: &GameSpec) -> u8 {
    spec.first_of(ZoneRole::Waste)
        .and_then(|waste| spec.zones[waste.index()].capacity)
        .map_or(MAX_DRAW, |capacity| capacity.min(MAX_DRAW))
}

/// The ways of building that leave this game a way to be won.
pub fn build_choices(spec: &GameSpec) -> Vec<Build> {
    let Some(rule) = between(spec) else {
        return Vec::new();
    };
    Build::ALL
        .into_iter()
        .filter(|build| {
            // Finished runs are swept off the columns, so they must fit there.
            spec.collect
                .is_none_or(|collect| within(collect.link, build.link(rule.onto.rank)))
        })
        .collect()
}

/// How many cards may be set to move together when these settings are chosen.
pub fn together_choices(spec: &GameSpec, chosen: HouseRules) -> Vec<Together> {
    let sized = chosen.resized(spec).unwrap_or(Cow::Borrowed(spec));
    let spec = &*sized;
    Together::ALL
        .into_iter()
        .filter(|&choice| {
            choice != Together::Spaces || (chosen.has_spaces(spec) && moves_ordered(spec))
        })
        .collect()
}

/// Whether the game has cells for any card. A run may not fit in cells that
/// each take one suit, and a cell that holds a pile is not counted as room.
fn has_cells(spec: &GameSpec) -> bool {
    spec.zones.iter().any(|zone| {
        zone.role == ZoneRole::Cell
            && zone.fixed_suit.is_none()
            && zone.capacity.is_none_or(|most| most == 1)
    })
}

/// Whether every card that may lie on another by `inner` may do so by `outer`.
fn within(inner: Link, outer: Link) -> bool {
    let deck = || {
        let suits = Suit::ALL.into_iter();
        suits.flat_map(|suit| Rank::ALL.map(|rank| Card { rank, suit }))
    };
    deck().all(|upper| deck().all(|lower| !inner.holds(upper, lower) || outer.holds(upper, lower)))
}

fn between(spec: &GameSpec) -> Option<&MoveRule> {
    column_rules(spec).find(|rule| rule.from == ZoneRole::Tableau)
}

/// Whether a move takes one card, however the longer runs are described.
const fn moves_singles(rule: &MoveRule) -> bool {
    matches!(rule.max_run, MaxRun::One | MaxRun::OneWithEmptyBuffers)
}

/// Whether only ordered runs move, unlike in Yukon.
fn moves_ordered(spec: &GameSpec) -> bool {
    between(spec).is_some_and(|rule| moves_singles(rule) || rule.run.rank != RankStep::Any)
}

/// How every card that reaches a column builds on it, if they all do it alike.
fn column_build(spec: &GameSpec) -> Option<Build> {
    let rule = between(spec)?;
    let ranked = matches!(
        rule.onto.rank,
        RankStep::Descending
            | RankStep::Ascending
            | RankStep::Adjacent
            | RankStep::AdjacentWrap
            | RankStep::DescendingWrap
            | RankStep::DescendingAceHigh
            | RankStep::AscendingWrap
            | RankStep::DescendingShort
    );
    let alike = column_rules(spec)
        .all(|other| other.onto == rule.onto || other.onto.rank == RankStep::Never);
    (ranked && alike && plain_columns(spec))
        .then(|| Build::from_link(rule.onto))
        .flatten()
}

fn together(spec: &GameSpec) -> Option<Together> {
    let rule = between(spec)?;
    // Moving runs needs cards that build on each other.
    column_build(spec)?;
    // A covered card to raise is pressed like the head of a run.
    Together::of(rule.max_run).filter(|_| !spec.raise_buried)
}

/// Whether the columns follow the move rules alone.
fn plain_columns(spec: &GameSpec) -> bool {
    spec.reach.is_none()
        && spec.pair.is_none()
        && spec.clock.is_none()
        && spec.compaction.is_none()
        && spec
            .zones
            .iter()
            .all(|zone| zone.role != ZoneRole::Tableau || zone.onto_override.is_none())
}

fn column_rules(spec: &GameSpec) -> impl Iterator<Item = &MoveRule> {
    spec.rules
        .iter()
        .filter(|rule| rule.to == ZoneRole::Tableau)
}

fn builds_down(spec: &GameSpec) -> bool {
    column_rules(spec)
        .filter(|rule| rule.from == ZoneRole::Tableau)
        .all(|rule| {
            matches!(
                rule.onto.rank,
                RankStep::Descending | RankStep::DescendingShort
            )
        })
}

/// The game's one rule for empty columns, unless it is entangled with another
/// rule (refills, stock rows that need full columns, columns with rules of
/// their own) and so cannot be changed on its own.
fn empty_columns(spec: &GameSpec) -> Option<EmptyColumns> {
    let mixed = spec
        .zones
        .iter()
        .any(|zone| zone.role == ZoneRole::Tableau && zone.empty_override.is_some());
    if mixed
        || spec
            .refill
            .is_some_and(|refill| refill.to == ZoneRole::Tableau)
        || spec.deal_row.is_some_and(|row| row.require_no_empty)
        || spec.compaction.is_some()
        || spec.reach.is_some()
        || spec.pair.is_some()
        || spec.clock.is_some()
        || spec.allows_buried_draw()
        || !spec.rules.iter().any(|rule| {
            rule.from == ZoneRole::Tableau
                && rule.to == ZoneRole::Tableau
                && rule.onto.rank != RankStep::Never
        })
    {
        return None;
    }
    let mut rules = column_rules(spec).map(|rule| rule.empty);
    let first = rules.next()?;
    rules
        .all(|empty| empty == first)
        .then(|| EmptyColumns::from_accepts(first))
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::super::{save::SaveGame, Action, Game as _, Outcome, RuleGame};
    use super::*;

    fn rules(
        draw: Option<u8>,
        redeals: Option<Redeals>,
        empty: Option<EmptyColumns>,
    ) -> HouseRules {
        HouseRules {
            draw,
            redeals,
            empty,
            ..HouseRules::default()
        }
    }

    fn building(build: Option<Build>, together: Option<Together>) -> HouseRules {
        HouseRules {
            build,
            together,
            ..HouseRules::default()
        }
    }

    #[test]
    fn stored_ids_keep_their_meaning() {
        let changes = rules(Some(2), Some(Redeals::Limited(1)), Some(EmptyColumns::Any));
        let entry = changes.apply("klondike-draw1").unwrap();
        assert_eq!(entry.id().as_str(), "klondike-draw1--d2-r1-ea");
        let stock = entry.spec().stock.unwrap();
        assert_eq!((stock.draw, stock.redeals), (2, Redeals::Limited(1)));
        assert!(column_rules(entry.spec()).all(|rule| rule.empty == EmptyAccepts::Any));
        assert_eq!(
            entry.metadata().name,
            "Klondike: draw 2, 1 redeal, any card in empty columns"
        );
        let text = entry.metadata().rules;
        assert!(text
            .moves
            .contains(&"Any card or run can fill an empty column."));
        assert_eq!(
            text.stock,
            "Turn up to two cards at a time onto the waste. Only its top card can be played. \
             The waste can be turned over once."
        );
        let same = registry::lookup_str("klondike-draw1--d2-r1-ea").unwrap();
        assert!(std::ptr::eq(same, entry));

        let cells = registry::lookup_str("freecell--ek").unwrap().spec();
        assert_eq!(HouseRules::of(cells).empty, Some(EmptyColumns::Kings));
        // Other names belong to the game with its usual rules.
        let demon = registry::lookup_str("canfield").unwrap();
        assert!(!demon.metadata().other_names.is_empty());
        let own = rules(Some(2), None, None).apply("canfield").unwrap();
        assert!(own.metadata().other_names.is_empty());
        // Vacant columns no longer help to carry a long run.
        assert!(cells
            .rules
            .iter()
            .all(|rule| rule.max_run != MaxRun::FreeCells));
    }

    #[test]
    fn only_the_canonical_spelling_resolves() {
        for id in [
            "klondike-draw1--",
            "klondike-draw1--d1",
            "klondike-draw1--ru",
            "klondike-draw1--ek",
            "klondike-draw1--r1-d2",
            "klondike-draw1--d2-d3",
            "klondike-draw1--d0",
            "klondike-draw1--d9",
            "klondike-draw1--d22",
            "klondike-draw1--dé",
            "klondike-draw1--d2--r1",
            "freecell--d2",
            // Its waste holds one card, so a larger draw could never be made.
            "calculation--d2",
            "nothing--d2",
        ] {
            assert!(registry::lookup_str(id).is_none(), "{id}");
        }
        assert_eq!(
            rules(Some(1), None, None)
                .apply("klondike-draw1")
                .unwrap_err(),
            HouseRuleError::Unchanged
        );
        assert_eq!(
            rules(Some(3), None, None).apply("freecell").unwrap_err(),
            HouseRuleError::Draw
        );
    }

    #[test]
    fn a_variant_that_matches_a_built_in_game_is_recognised() {
        let three = rules(Some(3), None, None).apply("klondike-draw1").unwrap();
        assert_eq!(
            equal_built_in(three.spec()).unwrap().id().as_str(),
            "klondike-draw3"
        );
        let two = rules(Some(2), None, None).apply("klondike-draw1").unwrap();
        assert!(equal_built_in(two.spec()).is_none());
        // Added piles have other names and places than those of a built-in game.
        let seven = registry::lookup_str("freecell--c7-f5").unwrap();
        assert_eq!(
            equal_built_in(seven.spec()).unwrap().metadata().name,
            "Seven by Five"
        );
    }

    #[test]
    fn the_same_seed_deals_the_same_cards_as_the_built_in_game() {
        let plain = registry::lookup_str("klondike-draw1").unwrap();
        let own = registry::lookup_str("klondike-draw1--d2-r0-en").unwrap();
        let (plain, own) = (plain.start(5).unwrap(), own.start(5).unwrap());
        for (a, b) in plain.view().zones.iter().zip(&own.view().zones) {
            assert_eq!(a.cards, b.cards);
        }
        assert_ne!(plain.deal_id(), own.deal_id());
    }

    #[test]
    fn a_save_replays_with_the_rules_it_was_played_with() {
        let mut game = registry::lookup_str("klondike-draw1--d2-r0")
            .unwrap()
            .start(5)
            .unwrap();
        let mut save = SaveGame::new(game.deal_id());
        while game.can_apply(Action::Draw) {
            game.apply(Action::Draw).unwrap();
            save.actions.push(Action::Draw);
        }
        // 24 stock cards, two at a time, and no second pass.
        assert_eq!(save.actions.len(), 12);
        let read = SaveGame::decode(&save.encode().unwrap()).unwrap();
        let replayed = read.replay().unwrap();
        assert_eq!(replayed.deal_id(), game.deal_id());
        assert!(!replayed.can_apply(Action::Draw));
        // The built-in game refuses the same save instead of guessing.
        let mut other = read.clone();
        other.deal.game = GameId::new("klondike-draw1");
        other.actions.push(Action::DealRow);
        assert!(other.replay().is_err());
    }

    #[test]
    fn kings_can_start_the_columns_of_a_short_deck() {
        for id in ["strata--ek", "junction--ek"] {
            let game = registry::lookup_str(id).unwrap();
            assert!(
                column_rules(game.spec()).all(|rule| rule.empty == EmptyAccepts::Rank(Rank::King))
            );
        }
    }

    #[test]
    fn building_and_moving_runs_can_be_changed() {
        let entry = building(Some(Build::SameSuit), Some(Together::One))
            .apply("klondike-draw1")
            .unwrap();
        assert_eq!(entry.id().as_str(), "klondike-draw1--bs-m1");
        assert_eq!(
            entry.metadata().name,
            "Klondike: build in the same suit, move one card at a time"
        );
        let text = entry.metadata().rules.moves;
        assert!(text.contains(&"Build columns down in the same suit."));
        assert!(text.contains(&"Move one card at a time, never a run."));
        assert!(column_rules(entry.spec()).all(|rule| rule.onto.suit == SuitRule::Same));

        // The same moves as in the original, spread over other letters.
        let any = registry::lookup_str("forty-thieves--bn-mr").unwrap();
        let rule = between(any.spec()).unwrap();
        assert_eq!((rule.max_run, rule.run), (MaxRun::Unlimited, rule.onto));
        let cells = registry::lookup_str("freecell--ek-mr").unwrap();
        assert_eq!(between(cells.spec()).unwrap().max_run, MaxRun::Unlimited);

        // Yukon still moves any open cards, whatever they are built on.
        let yukon = registry::lookup_str("yukon--bs").unwrap();
        assert_eq!(between(yukon.spec()).unwrap().run.rank, RankStep::Any);

        // Only suited building can finish a suited run in Spider.
        let spider = registry::lookup_str("spider-4suit").unwrap().spec();
        assert_eq!(
            build_choices(spider),
            [Build::SameSuit, Build::SameColour, Build::AnySuit]
        );
        let suited = registry::lookup_str("spider-4suit--bs").unwrap();
        let text = suited.metadata().rules.moves;
        assert!(text.contains(&"Build columns down in the same suit."));
        for (id, error) in [
            ("spider-4suit", HouseRuleError::Build),
            ("klondike-draw1", HouseRuleError::Together),
        ] {
            let choice = building(
                (id == "spider-4suit").then_some(Build::Alternating),
                (id != "spider-4suit").then_some(Together::Spaces),
            );
            assert_eq!(choice.apply(id).unwrap_err(), error);
        }
    }

    #[test]
    fn one_rule_set_has_one_id() {
        // Moving over spaces is moving one card when nothing may fill a space.
        let forty = |rules: HouseRules| rules.apply("forty-thieves").map(|e| e.id().as_str());
        let empty = Some(EmptyColumns::Nothing);
        for together in [None, Some(Together::One)] {
            let rules = HouseRules {
                empty,
                together,
                ..HouseRules::default()
            };
            assert_eq!(forty(rules), Ok("forty-thieves--en"), "{together:?}");
        }
        let own = HouseRules::in_force("forty-thieves--en").unwrap();
        assert_eq!(own.empty, empty);
        assert_eq!(own.together, Some(Together::One));
        assert_eq!(forty(own), Ok("forty-thieves--en"));
        let left = HouseRules {
            together: Some(Together::Spaces),
            ..own
        };
        assert_eq!(forty(left), Ok("forty-thieves--en"));

        // Cells are a space of their own, for runs of any suit.
        let dawn = |id: &str| registry::lookup_str(id).map(|e| between(e.spec()).unwrap().max_run);
        assert_eq!(dawn("dawn-chorus--en"), Some(MaxRun::FreeCellsOnly));
        assert_eq!(dawn("dawn-chorus--en-m1"), Some(MaxRun::One));
        // An old variant that says what the game does by itself now.
        assert_eq!(dawn("dawn-chorus--en-ms"), Some(MaxRun::FreeCellsOnly));
        assert_eq!(dawn("eight-off--ms"), Some(MaxRun::FreeCellsOnly));
        for id in [
            "cascade--ms-f0",
            "cascade--bn-ms-f0",
            "soother--ea-ms",
            "soother--ea-bs-ms",
        ] {
            assert!(registry::lookup_str(id).is_some(), "{id}");
        }
        // A game's own way to move runs can be chosen again after a change.
        for id in [
            "soother",
            "zerline",
            "german-freecell",
            "eight-off",
            "doorway",
        ] {
            let spec = registry::lookup_str(id).unwrap().spec();
            let kings = HouseRules {
                empty: Some(EmptyColumns::Kings),
                ..HouseRules::of(spec)
            };
            let choices = together_choices(spec, kings);
            assert!(choices.contains(&Together::Spaces), "{id}");
        }
        // Mixed runs go through the spaces of a game that builds in any suit.
        for id in ["archipelago--bn", "north-wind--bo", "autumn-loop--bn"] {
            let rule = *between(registry::lookup_str(id).unwrap().spec()).unwrap();
            assert_eq!(rule.run, rule.onto, "{id}");
        }
        assert!(!has_cells(
            registry::lookup_str("four-colours").unwrap().spec()
        ));
    }

    /// The dialog hands over every setting of a game with one of them changed.
    #[test]
    fn one_changed_setting_among_the_games_own_gives_the_same_id() {
        for entry in registry::entries() {
            let own = HouseRules::of(entry.spec());
            for build in build_choices(entry.spec()) {
                if own.build.is_none() || own.build == Some(build) {
                    continue;
                }
                let all = HouseRules {
                    build: Some(build),
                    ..own
                };
                let id = |rules: HouseRules| rules.apply(entry.id().as_str()).map(Entry::id);
                assert_eq!(id(all), id(building(Some(build), None)), "{}", entry.id());
                let id = id(all).unwrap();
                assert_eq!(HouseRules::in_force(id.as_str()), Some(all), "{id}");
            }
        }
    }

    fn sized(columns: Option<u8>, cells: Option<u8>, decks: Option<u8>) -> HouseRules {
        HouseRules {
            columns,
            cells,
            decks,
            ..HouseRules::default()
        }
    }

    #[test]
    fn games_with_two_kinds_of_homes_take_more_decks() {
        for id in ["fifteen", "wheatsheaf"] {
            for decks in [1, 3, 4] {
                assert!(sized(None, None, Some(decks)).apply(id).is_ok(), "{id}");
            }
        }
    }

    /// Only single cards fit in the room that a run is measured by.
    #[test]
    fn a_cell_that_holds_a_pile_does_not_carry_runs() {
        let rules = HouseRules {
            together: Some(Together::Spaces),
            ..HouseRules::default()
        };
        assert!(rules.apply("squadron").is_err(), "it already does");
        assert!(rules.apply("soother").is_err());
        assert!(!has_cells(registry::lookup_str("soother").unwrap().spec()));
    }

    #[test]
    fn the_table_can_get_another_size() {
        let id = |rules: HouseRules, base| rules.apply(base).map(|entry| entry.id().as_str());
        assert_eq!(
            id(sized(Some(9), Some(2), Some(2)), "klondike-draw1"),
            Ok("klondike-draw1--c9-f2-p2")
        );
        let entry = registry::lookup_str("klondike-draw1--c9-f2-p2").unwrap();
        let spec = entry.spec();
        let count = |role| spec.zones_of(role).len();
        assert_eq!(count(ZoneRole::Tableau), 9);
        assert_eq!(count(ZoneRole::Cell), 2);
        assert_eq!(count(ZoneRole::Foundation), 8);
        assert_eq!(
            entry.metadata().rules.layout,
            "2 decks. 9 columns hold 1 to 9 cards, with the top cards face up. 2 free cells \
             start empty. The stock holds 59 cards."
        );
        let moves = entry.metadata().rules.moves;
        assert!(moves.iter().any(|line| line.contains("two cells")));

        // Without a stock the columns share all the cards.
        let cells = registry::lookup_str("freecell--c10-f3-p2").unwrap();
        assert_eq!(
            cells.metadata().rules.layout,
            "2 decks. 10 columns hold 10 to 11 cards, all face up. 3 free cells start empty."
        );
        // No cells: a run needs empty columns to move one by one.
        let none = registry::lookup_str("freecell--f0").unwrap();
        let rule = |entry: &Entry| between(entry.spec()).unwrap().max_run;
        assert_eq!(rule(none), MaxRun::OneWithEmptyBuffers);
        let forty = registry::lookup_str("forty-thieves--f1").unwrap();
        assert_eq!(rule(forty), MaxRun::FreeCells);

        // The dialog still holds the choice that the cells made possible.
        let kings = HouseRules {
            cells: Some(0),
            ..HouseRules::in_force("king-cell").unwrap()
        };
        assert_eq!(kings.together, Some(Together::Spaces));
        assert_eq!(id(kings, "king-cell"), Ok("king-cell--f0"));

        // Ten columns of a staircase leave nothing of one deck for the stock.
        assert_eq!(
            id(sized(Some(10), None, None), "klondike-draw1"),
            Err(HouseRuleError::Cards)
        );
        assert_eq!(
            id(sized(Some(10), None, Some(2)), "klondike-draw1"),
            Ok("klondike-draw1--c10-p2")
        );
        for wrong in [
            "c7", "c07", "c17", "c2", "f0", "f9", "p1", "p5", "c", "p2-c10", "c+9",
        ] {
            let id = format!("klondike-draw1--{wrong}");
            assert!(registry::lookup_str(&id).is_none(), "{id}");
        }
    }

    /// Small, large and mixed sizes of every game that offers them.
    #[test]
    fn every_offered_size_deals_all_cards_and_plays() {
        let (mut offered, mut refused) = ([0; 3], 0);
        for entry in registry::entries() {
            let own = HouseRules::of(entry.spec());
            let counts = [own.columns, own.cells, own.decks];
            for (sum, count) in offered.iter_mut().zip(counts) {
                *sum += usize::from(count.is_some());
            }
            let open_columns = |game: &RuleGame| {
                let columns = game.spec().zones_of(ZoneRole::Tableau);
                let mut cards = columns.into_iter().flat_map(|zone| game.zone(zone));
                cards.all(|card| card.face_up)
            };
            let open = open_columns(&entry.start(7).unwrap());
            let mut sizes = Vec::new();
            for columns in own.columns.iter().flat_map(|_| [3, 8, 16]) {
                sizes.push(sized(Some(columns), None, None));
                sizes.push(sized(
                    Some(columns),
                    own.cells.map(|_| 8),
                    own.decks.map(|_| 4),
                ));
            }
            sizes.extend(
                own.cells
                    .iter()
                    .flat_map(|_| [0, 3])
                    .map(|n| sized(None, Some(n), None)),
            );
            sizes.extend(
                own.decks
                    .iter()
                    .flat_map(|_| [1, 3])
                    .map(|n| sized(None, None, Some(n))),
            );
            for size in sizes {
                let variant = match size.apply(entry.id().as_str()) {
                    Ok(variant) => variant,
                    Err(HouseRuleError::Unchanged) => continue,
                    Err(HouseRuleError::Cards) => {
                        refused += 1;
                        continue;
                    }
                    Err(error) => panic!("{} {size:?}: {error}", entry.id()),
                };
                assert!(variant.id().as_str().len() <= 64 - "-d5-r9-ek-bs-m1".len());
                let mut game = variant.start(7).unwrap();
                assert!(
                    !open || open_columns(&game),
                    "{}: the columns are all open in the original",
                    variant.id()
                );
                let mut save = SaveGame::new(game.deal_id());
                for step in 0..12usize {
                    let legal = game.legal_actions();
                    if legal.is_empty() || game.outcome() != Outcome::Playing {
                        break;
                    }
                    let action = legal[(step * 7 + 3) % legal.len()];
                    game.apply(action).unwrap();
                    save.actions.push(action);
                }
                let read = SaveGame::decode(&save.encode().unwrap()).unwrap();
                assert_eq!(read.replay().unwrap().deal_id(), game.deal_id());
            }
        }
        assert!(offered.iter().all(|&games| games > 100), "{offered:?}");
        assert!(refused < 400, "{refused}");
    }

    /// Every offered setting, alone, on every built-in game: it resolves, fits
    /// the save format and can be played and taken back.
    #[test]
    fn every_offered_setting_plays_on_every_game() {
        let mut offered = 0;
        for entry in registry::entries() {
            assert!(!entry.id().as_str().contains(SEPARATOR), "{}", entry.id());
            let own = HouseRules::of(entry.spec());
            let mut choices = Vec::new();
            if own.draw.is_some() {
                choices.extend((1..=max_draw(entry.spec())).map(|n| rules(Some(n), None, None)));
            }
            if own.redeals.is_some() {
                choices.push(rules(None, Some(Redeals::Unlimited), None));
                choices.extend(
                    [0, 1, MAX_REDEALS].map(|n| rules(None, Some(Redeals::Limited(n)), None)),
                );
            }
            if own.empty.is_some() {
                choices.extend(
                    [
                        EmptyColumns::Any,
                        EmptyColumns::Kings,
                        EmptyColumns::Nothing,
                    ]
                    .map(|empty| rules(None, None, Some(empty))),
                );
            }
            if own.build.is_some() {
                choices.extend(
                    build_choices(entry.spec())
                        .into_iter()
                        .map(|build| self::building(Some(build), None)),
                );
            }
            if own.together.is_some() {
                choices.extend(
                    together_choices(entry.spec(), own)
                        .into_iter()
                        .map(|together| self::building(None, Some(together))),
                );
            }
            for choice in choices {
                let variant = match choice.apply(entry.id().as_str()) {
                    Ok(variant) => variant,
                    Err(HouseRuleError::Unchanged) => continue,
                    Err(HouseRuleError::Empty)
                        if choice.empty == Some(EmptyColumns::Kings)
                            && !builds_down(entry.spec()) =>
                    {
                        continue
                    }
                    Err(error) => panic!("{} {choice:?}: {error}", entry.id()),
                };
                offered += 1;
                let longest = format!("{}{SEPARATOR}d5-r9-ek-bs-m1", entry.id());
                assert!(longest.len() <= 64, "{longest}");
                let mut game = variant.start(7).unwrap();
                let mut opened = game.clone();
                if game.spec().opens_from.is_some() {
                    opened.apply(game.legal_actions()[0]).unwrap();
                }
                assert!(
                    choice.draw.is_none() || opened.can_apply(Action::Draw),
                    "{} can never draw",
                    variant.id()
                );
                let opening = game
                    .view()
                    .zones
                    .iter()
                    .map(|z| z.cards.to_vec())
                    .collect::<Vec<_>>();
                let mut save = SaveGame::new(game.deal_id());
                // There are many of these; a few moves show that they work.
                let steps: usize = if choice.build.is_some() || choice.together.is_some() {
                    12
                } else {
                    40
                };
                for step in 0..steps {
                    let legal = game.legal_actions();
                    if legal.is_empty() || game.outcome() != Outcome::Playing {
                        break;
                    }
                    let action = legal[(step * 7 + 3) % legal.len()];
                    game.apply(action).unwrap();
                    save.actions.push(action);
                }
                if game.outcome() == Outcome::Playing {
                    let read = SaveGame::decode(&save.encode().unwrap()).unwrap();
                    assert_eq!(read.replay().unwrap().deal_id(), game.deal_id());
                }
                while game.undo() {}
                let rewound = game
                    .view()
                    .zones
                    .iter()
                    .map(|z| z.cards.to_vec())
                    .collect::<Vec<_>>();
                assert_eq!(rewound, opening, "{}", variant.id());
            }
        }
        assert!(offered > 300, "{offered}");
    }
}
