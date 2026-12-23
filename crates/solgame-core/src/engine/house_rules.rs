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

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{Arc, LazyLock, Mutex};

use super::registry::{self, BoardProfile, Entry, Grid, RuleText, Strip, KINGS};
use super::rule_text;
use super::{EmptyAccepts, GameId, GameSpec, MaxRun, MoveRule, RankStep, Redeals, ZoneRole};
use crate::Rank;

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

/// Settings of a game. In a set of changes `None` keeps the built-in rule; in
/// [`HouseRules::of`] it means that the game does not have the setting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HouseRules {
    /// Cards turned from the stock at a time.
    pub draw: Option<u8>,
    pub redeals: Option<Redeals>,
    pub empty: Option<EmptyColumns>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HouseRuleError {
    /// Every setting equals the built-in rule.
    Unchanged,
    /// The game has no such setting, or the value does not work in it.
    Draw,
    Redeals,
    Empty,
    UnknownGame,
}

impl std::fmt::Display for HouseRuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unchanged => "These are already the game’s own rules.",
            Self::Draw => "This game cannot draw that many cards.",
            Self::Redeals => "This game cannot use that redeal limit.",
            Self::Empty => "This game cannot use that rule for empty columns.",
            Self::UnknownGame => "This game does not take your own rules.",
        })
    }
}
impl std::error::Error for HouseRuleError {}

impl HouseRules {
    /// The current value of every setting the player may change in this game.
    pub fn of(spec: &GameSpec) -> Self {
        Self {
            draw: spec
                .stock
                .filter(|_| max_draw(spec) > 1)
                .map(|stock| stock.draw),
            redeals: spec.stock.map(|stock| stock.redeals),
            empty: empty_columns(spec),
        }
    }

    pub const fn is_empty(self) -> bool {
        self.draw.is_none() && self.redeals.is_none() && self.empty.is_none()
    }

    /// Drop settings that equal the built-in rule, so equal rules get one ID.
    fn changes_to(self, spec: &GameSpec) -> Self {
        let own = Self::of(spec);
        Self {
            draw: self.draw.filter(|_| self.draw != own.draw),
            redeals: self.redeals.filter(|_| self.redeals != own.redeals),
            empty: self.empty.filter(|_| self.empty != own.empty),
        }
    }

    fn check(self, spec: &GameSpec) -> Result<(), HouseRuleError> {
        let own = Self::of(spec);
        if let Some(draw) = self.draw {
            if own.draw.is_none() || !(1..=max_draw(spec)).contains(&draw) {
                return Err(HouseRuleError::Draw);
            }
        }
        if let Some(redeals) = self.redeals {
            if own.redeals.is_none()
                || matches!(redeals, Redeals::Limited(limit) if limit > MAX_REDEALS)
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
        if self.is_empty() {
            return Err(HouseRuleError::Unchanged);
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
            None => (),
        }
        match self.empty {
            Some(EmptyColumns::Any) => parts.push("ea".into()),
            Some(EmptyColumns::Kings) => parts.push("ek".into()),
            Some(EmptyColumns::Nothing) => parts.push("en".into()),
            None => (),
        }
        parts.join("-")
    }

    /// Accepts any order; callers compare the canonical ID with the original.
    fn parse(suffix: &str) -> Option<Self> {
        let mut rules = Self::default();
        for part in suffix.split('-') {
            let mut chars = part.chars();
            let (name, value) = (chars.next()?, chars.next()?);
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
        if let Some(draw) = self.draw {
            add(&format!("draw {draw}"));
        }
        match self.redeals {
            Some(Redeals::Unlimited) => add("unlimited redeals"),
            Some(Redeals::Limited(0)) => add("no redeals"),
            Some(Redeals::Limited(1)) => add("1 redeal"),
            Some(Redeals::Limited(limit)) => add(&format!("{limit} redeals")),
            None => (),
        }
        match self.empty {
            Some(EmptyColumns::Any) => add("any card in empty columns"),
            Some(EmptyColumns::Kings) => add("only kings in empty columns"),
            Some(EmptyColumns::Nothing) => add("empty columns stay empty"),
            None => (),
        }
        text
    }

    /// Validate these settings for a built-in game and return the variant's entry.
    pub fn apply(self, base: &str) -> Result<&'static Entry, HouseRuleError> {
        let entry = built_in(base).ok_or(HouseRuleError::UnknownGame)?;
        self.check(entry.spec())?;
        let changes = self.changes_to(entry.spec());
        if changes.is_empty() {
            return Err(HouseRuleError::Unchanged);
        }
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
    let (base, suffix) = id.split_once(SEPARATOR)?;
    let entry = built_in(base)?;
    let changes = HouseRules::parse(suffix)?;
    // One spelling per rule set: anything else would split its history.
    (changes.changes_to(entry.spec()) == changes
        && changes.suffix() == suffix
        && changes.check(entry.spec()).is_ok())
    .then_some((entry, changes))
}

/// A different built-in game that already plays by exactly these rules.
pub fn equal_built_in(variant: &GameSpec) -> Option<&'static Entry> {
    registry::entries().iter().find(|entry| {
        let mut spec = entry.spec().clone();
        spec.id = variant.id.clone();
        spec.title.clone_from(&variant.title);
        spec.rules_revision = variant.rules_revision;
        spec == *variant
    })
}

static VARIANTS: LazyLock<Mutex<HashMap<String, &'static Entry>>> = LazyLock::new(Mutex::default);

/// Resolve a variant's ID. Entries live as long as the program, like built-ins;
/// only valid canonical IDs are kept, so there can never be many of them.
pub(super) fn lookup(id: &str) -> Option<&'static Entry> {
    if !id.contains(SEPARATOR) {
        return None;
    }
    let mut known = VARIANTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(entry) = known.get(id) {
        return Some(entry);
    }
    let entry: &'static Entry = Box::leak(Box::new(build(id)?));
    known.insert(id.to_owned(), entry);
    Some(entry)
}

fn build(id: &str) -> Option<Entry> {
    let (base, changes) = parts(id)?;
    let mut spec = base.spec().clone();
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
        let was_any = HouseRules::of(base.spec()).empty == Some(EmptyColumns::Any);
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
                MaxRun::OneWithEmptyBuffers if empty != EmptyColumns::Any => MaxRun::One,
                MaxRun::UnlimitedWithEmptyBuffers if empty != EmptyColumns::Any => {
                    MaxRun::Unlimited
                }
                other => other,
            };
        }
    }
    spec.validate().ok()?;

    let mut metadata = *base.metadata();
    metadata.name = leak(spec.title.clone());
    metadata.other_names = &[];
    metadata.desktop.board = shared_board(metadata.desktop.board, &spec);
    // What the game leaves to its rules follows the changed ones.
    metadata.rules = match rule_text::complete(metadata.written, &spec, metadata.family) {
        Some(rules) => rules_text(rules, metadata.written, &spec, changes, &described),
        None => rules_text(metadata.rules, metadata.rules, &spec, changes, &described),
    };
    Some(Entry::derived(Arc::new(spec), metadata))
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
    moves.extend(
        base.moves
            .iter()
            .filter(|&&rule| changes.empty.is_none() || rule != KINGS),
    );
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

fn column_rules(spec: &GameSpec) -> impl Iterator<Item = &MoveRule> {
    spec.rules
        .iter()
        .filter(|rule| rule.to == ZoneRole::Tableau)
}

fn builds_down(spec: &GameSpec) -> bool {
    column_rules(spec)
        .filter(|rule| rule.from == ZoneRole::Tableau)
        .all(|rule| matches!(rule.onto.rank, RankStep::Descending))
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
    use super::super::{save::SaveGame, Action, Game as _, Outcome};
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
                let longest = format!("{}{SEPARATOR}d5-r9-ek", entry.id());
                assert!(longest.len() <= 64, "{longest}");
                let mut game = variant.start(7).unwrap();
                assert!(
                    choice.draw.is_none() || game.can_apply(Action::Draw),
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
                for step in 0..40usize {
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
