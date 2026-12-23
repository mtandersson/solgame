//! Writes the parts of a game's help that follow from its [`GameSpec`]: the aim,
//! how cards move and what the stock does. A game's own text only adds what the
//! rules cannot say. A rule without a sentence here gives no text at all, so that
//! the registry refuses the game instead of leaving the rule out of its help.

use std::fmt::Write as _;

use super::registry::RuleText;
use super::{
    ColourRule, DealRowWidth, EmptyAccepts, GameSpec, Link, MaxRun, MoveRule, RankStep, Redeals,
    RuleGame, SuitRule, WinRule, ZoneRole,
};
use crate::Rank;

use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

/// Fill in what `written` leaves empty.
pub(super) fn complete(written: RuleText, spec: &GameSpec) -> Option<RuleText> {
    let mut text = written;
    if text.objective.is_empty() {
        text.objective = objective(spec)?.leak();
    }
    if text.stock.is_empty() {
        text.stock = stock(spec)?.leak();
    }
    if text.moves.is_empty() {
        let lines: Vec<&'static str> = moves(spec)?.into_iter().map(|line| &*line.leak()).collect();
        text.moves = lines.leak();
    }
    Some(text)
}

fn objective(spec: &GameSpec) -> Option<String> {
    let homes = spec.zones_of(Foundation).len();
    let plain = spec
        .rules
        .iter()
        .filter(|rule| rule.to == Foundation && rule.from != Foundation)
        .all(|rule| rule.onto == UP_IN_SUIT && rule.empty == EmptyAccepts::Rank(Rank::Ace));
    let overridden = spec.zones.iter().any(|zone| {
        zone.role == Foundation
            && (zone.empty_override.is_some()
                || zone.onto_override.is_some()
                || zone.rank_groups.is_some())
    });
    if spec.win != WinRule::AllCardsIn(Foundation)
        || !plain
        || overridden
        || spec.run_suits.is_some()
        || homes != 4 * usize::from(spec.decks)
    {
        return None;
    }
    Some(format!(
        "Build {} foundations up from Ace to King, {} for each suit.",
        number(homes),
        number(spec.decks.into())
    ))
}

const UP_IN_SUIT: Link = Link {
    rank: RankStep::Ascending,
    colour: ColourRule::Any,
    suit: SuitRule::Same,
};

/// One sentence or two for each kind of move, always in this order: building the
/// columns, moving several cards, empty columns, other piles, the foundations.
fn moves(spec: &GameSpec) -> Option<Vec<String>> {
    let special_columns = spec.zones.iter().any(|zone| {
        zone.role == Tableau
            && (zone.empty_override.is_some()
                || zone.onto_override.is_some()
                || zone.capacity.is_some()
                || !zone.blocked_by.is_empty())
    });
    if special_columns
        || spec.reach.is_some()
        || spec.pair.is_some()
        || spec.collect.is_some()
        || spec.compaction.is_some()
        || spec.clock.is_some()
        || spec.has_manual_redeal()
    {
        return None;
    }
    let rule = |from, to| {
        spec.rules
            .iter()
            .find(move |rule| (rule.from, rule.to) == (from, to))
    };
    // Help promises that an open card plays to the columns and the foundations.
    for from in [Tableau, Waste] {
        if spec.first_of(from).is_some() {
            rule(from, Tableau)?;
            rule(from, Foundation)?;
        }
    }
    if spec.rules.iter().any(|rule| {
        !matches!(rule.to, Tableau | Foundation | Cell | Reserve)
            || spec.first_of(rule.to).is_none()
    }) {
        return None;
    }
    let between = rule(Tableau, Tableau)?;
    // Every card that reaches a column builds on it in the same way.
    if spec
        .rules
        .iter()
        .any(|rule| rule.to == Tableau && rule.onto != between.onto)
    {
        return None;
    }
    let mut lines = vec![building(between.onto)?, runs(between)?];
    lines.push(empty_columns(spec, between)?);
    lines.extend(side_piles(spec)?);
    lines.push(leaving_home(spec)?);
    if hides_cards(spec)? {
        lines.push("A hidden card turns up as soon as nothing lies on it.".into());
    }
    Some(lines)
}

fn building(onto: Link) -> Option<String> {
    let (direction, round) = match onto.rank {
        RankStep::Descending => ("down", ""),
        RankStep::DescendingWrap => ("down", " A King goes on an Ace."),
        RankStep::Ascending => ("up", ""),
        RankStep::AscendingWrap => ("up", " An Ace goes on a King."),
        RankStep::Adjacent => ("up or down", ""),
        RankStep::AdjacentWrap => ("up or down", " King and Ace are neighbours."),
        _ => return None,
    };
    let cards = match (onto.colour, onto.suit) {
        (ColourRule::Alternating, SuitRule::Any) => " in alternating colours",
        (ColourRule::Same, SuitRule::Any) => " in the same colour",
        (ColourRule::Any, SuitRule::Same) => " in the same suit",
        (ColourRule::Any, SuitRule::Different) => " on any suit but the card’s own",
        (ColourRule::Any, SuitRule::Any) => ", whatever the suits",
        _ => return None,
    };
    Some(format!("Build columns {direction}{cards}.{round}"))
}

fn runs(rule: &MoveRule) -> Option<String> {
    // What may lie on each other in a run that moves as one.
    let ordered = if rule.run == rule.onto {
        "an ordered run"
    } else if rule.run.suit == SuitRule::Same && rule.run.rank == rule.onto.rank {
        "an ordered run of one suit"
    } else {
        ""
    };
    let loose = rule.run.rank == RankStep::Any
        && rule.run.colour == ColourRule::Any
        && rule.run.suit == SuitRule::Any;
    let one = "Move one card at a time, never a run.";
    Some(match rule.max_run {
        MaxRun::One => one.into(),
        MaxRun::Unlimited if loose => {
            "Move any open card together with all the cards on top of it, in whatever order they lie."
                .into()
        }
        _ if ordered.is_empty() => return None,
        MaxRun::Unlimited if rule.run == rule.onto => {
            "An ordered run moves as one, whole or only the end of it.".into()
        }
        MaxRun::Unlimited => format!("Several cards move together only as {ordered}."),
        MaxRun::UnlimitedWithEmptyBuffers => format!(
            "Several cards move together as {ordered}. A mixed run also moves if empty columns \
             would let you move it part by part."
        ),
        MaxRun::OneWithEmptyBuffers => {
            "Move one card at a time. A run moves in one step if empty columns would let you move \
             it card by card."
                .into()
        }
        MaxRun::FreeCells => format!(
            "Move {ordered} in one step if empty cells and columns would let you move it card by \
             card."
        ),
        MaxRun::FreeCellsOnly => {
            format!("Move {ordered} in one step if empty cells would let you move it card by card.")
        }
        MaxRun::OneWithZoneBuffers | MaxRun::WholePile => return None,
    })
}

fn empty_columns(spec: &GameSpec, between: &MoveRule) -> Option<String> {
    let takes = |empty| {
        spec.rules
            .iter()
            .filter(move |rule| rule.to == Tableau && rule.empty == empty)
    };
    let several = between.max_run != MaxRun::One;
    let same = spec
        .rules
        .iter()
        .filter(|rule| rule.to == Tableau)
        .all(|rule| rule.empty == between.empty);
    let rule = if same {
        match between.empty {
            EmptyAccepts::Any if several => "any card or run can fill an empty column.".to_owned(),
            EmptyAccepts::Any => "any card can fill an empty column.".to_owned(),
            EmptyAccepts::None => "empty columns stay empty.".to_owned(),
            EmptyAccepts::Rank(rank) => {
                let rank = with_article(rank);
                let run = if several {
                    format!(", or a run headed by {rank},")
                } else {
                    String::new()
                };
                format!("only {rank}{run} can fill an empty column.")
            }
            _ => return None,
        }
    } else {
        // Some piles may fill a gap with any card and the others never may.
        let count = |empty| takes(empty).count();
        let columns = spec.rules.iter().filter(|rule| rule.to == Tableau).count();
        if count(EmptyAccepts::Any) + count(EmptyAccepts::None) != columns {
            return None;
        }
        let from: Vec<_> = takes(EmptyAccepts::Any)
            .map(|rule| pile(spec, rule.from))
            .collect::<Option<_>>()?;
        format!(
            "only a card from {} can fill an empty column.",
            list(&from, "or")
        )
    };
    let Some(refill) = spec.refill else {
        return Some(capital(&rule));
    };
    if refill.to != Tableau {
        return None;
    }
    let source = |role| match role {
        Stock => Some("the stock"),
        role => pile(spec, role),
    };
    let (first, second) = (source(refill.from)?, refill.fallback);
    Some(match second {
        Some(role) => {
            let second = source(role)?;
            format!(
                "An empty column is filled at once from {first}, or from {second} if {first} is \
                 empty. When both are empty, {rule}"
            )
        }
        None => {
            format!("An empty column is filled at once from {first}. When {first} is empty, {rule}")
        }
    })
}

/// Cells and reserves: what they hold and where it comes from.
fn side_piles(spec: &GameSpec) -> Option<Vec<String>> {
    let mut lines = Vec::new();
    for role in [Cell, Reserve] {
        let zones: Vec<_> = spec.zones.iter().filter(|zone| zone.role == role).collect();
        let into: Vec<_> = spec.rules.iter().filter(|rule| rule.to == role).collect();
        let Some(first) = zones.first() else { continue };
        let from: Vec<_> = [Tableau, Waste, Foundation, Reserve, Cell]
            .into_iter()
            .filter(|&source| into.iter().any(|rule| rule.from == source))
            .map(|source| pile(spec, source))
            .collect::<Option<_>>()?;
        if from.len() != into.len() {
            return None;
        }
        let from = list(&from, "or");
        let leaves = |to| {
            spec.rules
                .iter()
                .any(|rule| (rule.from, rule.to) == (role, to))
        };
        if !leaves(Tableau) || !leaves(Foundation) || into.is_empty() {
            return None;
        }
        lines.push(match (role, first.capacity?, into[0].empty) {
            (Cell, 1, EmptyAccepts::Any) if zones.len() == 1 => {
                format!("The cell holds any one card from {from}, until it fits somewhere else.")
            }
            (Cell, 1, EmptyAccepts::Any) => format!(
                "Each of the {} cells holds any one card from {from}, until it fits somewhere else.",
                number(zones.len())
            ),
            (Reserve, most, EmptyAccepts::Rank(rank))
                if zones.len() == 1 && into.iter().all(|rule| rule.onto.rank == RankStep::Equal) =>
            {
                format!(
                    "The reserve holds up to {} {}s, placed one at a time from {from}. Only the \
                     last one in can be played.",
                    number(most.into()),
                    name(rank)
                )
            }
            _ => return None,
        });
    }
    Some(lines)
}

/// Whether and where cards may go from the foundations.
fn leaving_home(spec: &GameSpec) -> Option<String> {
    let mut to = Vec::new();
    for rule in spec.rules.iter().filter(|rule| rule.from == Foundation) {
        match rule.to {
            Tableau => to.insert(0, "back to a column where it fits"),
            Foundation => to.push("to another foundation of its suit"),
            Cell => to.push("to the cell"),
            _ => return None,
        }
    }
    Some(if to.is_empty() {
        "Cards stay on the foundations.".into()
    } else {
        format!("The top card of a foundation can go {}.", list(&to, "or"))
    })
}

fn stock(spec: &GameSpec) -> Option<String> {
    if spec.first_of(Stock).is_none() {
        return Some("All cards are dealt at the start; there is no stock.".into());
    }
    if let Some(policy) = spec.stock {
        let mut text = match policy.draw {
            1 => "Turn one card at a time onto the waste.".to_owned(),
            draw => format!(
                "Turn up to {} cards at a time onto the waste.",
                number(draw.into())
            ),
        };
        text.push_str(" Only its top card can be played. ");
        match policy.redeals {
            Redeals::Unlimited => text.push_str("Turn the waste over whenever the stock runs out."),
            Redeals::Limited(0) => text.push_str("There is no redeal."),
            Redeals::Limited(1) => text.push_str("The waste can be turned over once."),
            Redeals::Limited(2) => text.push_str("The waste can be turned over twice."),
            Redeals::Limited(times) => {
                let times = number(times.into());
                let _ = write!(text, "The waste can be turned over {times} times.");
            }
        }
        return Some(text);
    }
    let row = spec.deal_row?;
    let targets = spec.zones_of(row.to).len();
    let cards = opening(spec)?.zone(spec.first_of(Stock)?).len();
    let mut text = match (row.to, row.width) {
        (_, DealRowWidth::DivertFinalPartial { .. } | DealRowWidth::OccupiedOnly) => return None,
        (Tableau, _) if row.require_no_empty => {
            "Deal one open card onto each column. Every column must hold a card first.".to_owned()
        }
        (Tableau, _) => "Deal one open card onto each column, empty ones too.".to_owned(),
        (Waste, _) => format!(
            "Deal one open card onto each of the {} wastes. Only their top cards can be played.",
            number(targets)
        ),
        _ => return None,
    };
    let (rows, rest) = (cards / targets, cards % targets);
    let plural = if rows == 1 { "" } else { "s" };
    let _ = write!(text, " There are {} row{plural}", number(rows));
    if rest > 0 {
        let _ = write!(text, " and a last one of {}", number(rest));
    }
    text.push_str(", and no redeal.");
    if rows == 1 {
        text = text.replace(" There are one", " There is one");
    }
    Some(text)
}

fn opening(spec: &GameSpec) -> Option<RuleGame> {
    RuleGame::new(std::sync::Arc::new(spec.clone()), 0).ok()
}

fn hides_cards(spec: &GameSpec) -> Option<bool> {
    let game = opening(spec)?;
    Some(
        spec.flip_exposed
            && spec
                .zones_of(Tableau)
                .into_iter()
                .any(|zone| game.zone(zone).iter().any(|card| !card.face_up)),
    )
}

fn pile(spec: &GameSpec, role: ZoneRole) -> Option<&'static str> {
    let several = spec.zones_of(role).len() > 1;
    Some(match role {
        Tableau => "a column",
        Foundation => "a foundation",
        Waste if several => "a waste",
        Waste => "the waste",
        Reserve if several => "a reserve",
        Reserve => "the reserve",
        Cell if several => "a cell",
        Cell => "the cell",
        _ => return None,
    })
}

fn list(words: &[&str], last: &str) -> String {
    match words {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [start @ .., end] => format!("{} {last} {end}", start.join(", ")),
    }
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

fn name(rank: Rank) -> &'static str {
    [
        "Ace", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Jack",
        "Queen", "King",
    ][usize::from(rank.value()) - 1]
}

fn with_article(rank: Rank) -> String {
    let article = if matches!(rank.value(), 1 | 8) {
        "an"
    } else {
        "a"
    };
    format!("{article} {}", name(rank))
}

/// Small numbers in words, as in the hand-written texts.
fn number(count: usize) -> String {
    const WORDS: [&str; 17] = [
        "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen",
    ];
    WORDS
        .get(count)
        .map_or_else(|| count.to_string(), |word| (*word).to_owned())
}

#[cfg(test)]
mod tests {
    use super::super::registry;
    use super::*;

    fn klondike() -> GameSpec {
        registry::lookup_str("klondike-draw1")
            .unwrap()
            .spec()
            .clone()
    }

    #[test]
    fn klondike_reads_as_its_rules_say() {
        let text = complete(RuleText::FROM_SPEC, &klondike()).unwrap();
        assert_eq!(
            text.objective,
            "Build four foundations up from Ace to King, one for each suit."
        );
        assert_eq!(
            text.stock,
            "Turn one card at a time onto the waste. Only its top card can be played. Turn the \
             waste over whenever the stock runs out."
        );
        assert_eq!(
            text.moves,
            [
                "Build columns down in alternating colours.",
                "An ordered run moves as one, whole or only the end of it.",
                "Only a King, or a run headed by a King, can fill an empty column.",
                "The top card of a foundation can go back to a column where it fits.",
                "A hidden card turns up as soon as nothing lies on it.",
            ]
        );
    }

    #[test]
    fn what_a_game_writes_itself_is_kept() {
        let written = RuleText {
            stock: "By hand.",
            ..RuleText::FROM_SPEC
        };
        let text = complete(written, &klondike()).unwrap();
        assert_eq!(text.stock, "By hand.");
        assert!(!text.moves.is_empty());
    }

    #[test]
    fn a_rule_without_a_sentence_gives_no_text() {
        let told = |change: fn(&mut GameSpec)| {
            let mut spec = klondike();
            change(&mut spec);
            complete(RuleText::FROM_SPEC, &spec).is_some()
        };
        assert!(told(|_| ()));
        assert!(!told(|spec| spec.rules[0].max_run = MaxRun::WholePile));
        assert!(!told(
            |spec| spec.rules[0].empty = EmptyAccepts::FoundationBase
        ));
        assert!(!told(|spec| spec.rules[1].onto.rank = RankStep::Equal));
        assert!(!told(|spec| {
            let columns = spec.first_of(Tableau).unwrap();
            spec.zones[columns.index()].empty_override = Some(EmptyAccepts::None);
        }));
        assert!(!told(|spec| spec.win = WinRule::AllFaceUp));
        // A move out of the waste to a pile that no sentence mentions.
        assert!(!told(|spec| spec.rules[1].to = Reserve));
    }
}
