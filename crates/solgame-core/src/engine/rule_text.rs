//! Writes the parts of a game's help that follow from its [`GameSpec`]: the aim,
//! how cards move and what the stock does. A game's own text only adds what the
//! rules cannot say. A rule without a sentence here gives no text at all, so that
//! the registry refuses the game instead of leaving the rule out of its help.

use std::fmt::Write as _;

use super::registry::{Family, RuleText};
use super::{
    CollectRule, ColourRule, CompactionOrder, CompactionTrigger, DealRowRule, DealRowWidth,
    EmptyAccepts, GameSpec, GroupRule, HomeOrder, Link, MaxRun, MoveRule, PairMatch, PairReach,
    PairRule, RankAdvance, RankStep, Redeals, RefillRule, RuleGame, SingleRemoval, SpecialGroup,
    SuitRule, Turned, WinRule, ZoneId, ZoneRole, ZoneSpec,
};
use crate::{Rank, Suit};

use ZoneRole::{Cell, Foundation, Pyramid, Reserve, Stock, Tableau, Waste};

/// Fill in what `written` leaves empty.
pub(super) fn complete(written: RuleText, spec: &GameSpec, family: Family) -> Option<RuleText> {
    // Help calls the columns what the layout calls them.
    let named = |text: String| -> &'static str {
        if family == Family::Fans || written.layout.contains("fans of") {
            text.replace("column", "fan").leak()
        } else if written.layout.contains("heaps") {
            text.replace("column", "heap").leak()
        } else {
            text.leak()
        }
    };
    let whole = spec;
    let plain = without_jokers(spec);
    let spec = plain.as_ref().unwrap_or(spec);
    let one_suit = with_one_suit(spec);
    let spec = one_suit.as_ref().unwrap_or(spec);
    let mut text = written;
    if text.objective.is_empty() {
        text.objective = named(objective(spec)?);
    }
    if text.stock.is_empty() {
        // The jokers are part of what the stock deals.
        text.stock = named(stock(if whole.jokers > 0 { whole } else { spec })?);
    }
    if text.moves.is_empty() {
        let mut lines = moves(spec)?;
        if whole.jokers > 0 {
            lines.extend(joker_moves(spec));
        }
        let lines: Vec<_> = lines.into_iter().map(named).collect();
        text.moves = lines.leak();
    }
    Some(text)
}

/// The same game played with the ordinary cards alone.
fn without_jokers(spec: &GameSpec) -> Option<GameSpec> {
    if spec.jokers == 0 {
        return None;
    }
    let mut plain = spec.clone();
    plain.jokers = 0;
    plain.rules.retain(|rule| rule.to != ZoneRole::Discard);
    plain.zones.retain(|zone| zone.role != ZoneRole::Discard);
    plain.win = WinRule::AllCardsIn(Foundation);
    Some(plain)
}

fn joker_moves(spec: &GameSpec) -> Vec<String> {
    let mut lines = vec![
        "A joker in a column stands for any card that fits on the one below it. Build on it as on \
         that card."
            .to_owned(),
        "On an Ace, on a hidden card or at the bottom of a column a joker can be any card.".into(),
        "Jokers never go to the foundations. You can set an open joker aside at any time, but it \
         does not come back."
            .into(),
    ];
    let closed = |rule: &MoveRule| rule.to == Tableau && rule.empty == EmptyAccepts::None;
    if !spec.rules.iter().any(closed) {
        lines[1].push_str(" It can also start an empty column.");
    }
    if spec.collect.is_some() {
        lines.push("A run with a joker in it is not finished.".into());
    }
    lines
}

/// The rules of a game with a single suit, without the words about suits.
fn with_one_suit(spec: &GameSpec) -> Option<GameSpec> {
    let game = opening(spec)?;
    let mut cards = (0..spec.zones.len()).flat_map(|index| game.zone(ZoneId(index as u16)));
    let suit = cards.next()?.card.suit;
    if !cards.all(|card| card.card.suit == suit) {
        return None;
    }
    let mut spec = spec.clone();
    for rule in &mut spec.rules {
        for link in [&mut rule.run, &mut rule.onto] {
            if link.suit == SuitRule::Same {
                link.suit = SuitRule::Any;
            }
        }
    }
    Some(spec)
}

fn objective(spec: &GameSpec) -> Option<String> {
    if let Some(pair) = &spec.pair {
        let cleared = spec.win == WinRule::ZonesEmpty(Pyramid);
        return match spec.win {
            WinRule::AllCardsIn(role) if role == pair.to => {
                Some(format!("Remove all {} cards.", cards(spec)?))
            }
            WinRule::CountIn { role, count } if role == pair.to => {
                let left = cards(spec)?.checked_sub(count.into())?;
                Some(format!("Remove all but {} cards.", number(left)))
            }
            _ if cleared => Some("Clear the whole pyramid.".into()),
            _ => None,
        };
    }
    if let Some(collect) = spec.collect {
        let what = finished_run(spec, &collect)?;
        let runs = cards(spec)? / usize::from(collect.len);
        return (spec.win == WinRule::AllCardsIn(collect.to))
            .then(|| format!("Complete {} {what}.", number(runs)));
    }
    if let Some(target) = target(spec) {
        return Some(match spec.win {
            WinRule::ZonesEmpty(Tableau) => {
                let columns = spec.zones_of(Tableau).len();
                format!("Clear all {} columns.", number(columns))
            }
            WinRule::ZonesEmpty(Pyramid) => "Clear the whole pyramid.".into(),
            WinRule::AllCardsIn(role) if role == target.to => {
                let homes = spec.zones_of(role).len();
                let plural = if homes == 1 { "" } else { "s" };
                let count = if homes == 1 {
                    String::new()
                } else {
                    format!("{} ", number(homes))
                };
                format!(
                    "Play all {} cards to the {count}foundation{plural}.",
                    cards(spec)?
                )
            }
            _ => return None,
        });
    }
    if let WinRule::SortedColumns(link) = spec.win {
        let run = match (link.rank, link.colour, link.suit) {
            (RankStep::Descending, ColourRule::Any, SuitRule::Same) => "in one suit",
            (RankStep::Descending, ColourRule::Alternating, SuitRule::Any) => {
                "in alternating colours"
            }
            (RankStep::Ascending, ColourRule::Any, SuitRule::Same) => "in one suit",
            _ => return None,
        };
        let way = match link.rank {
            RankStep::Ascending => "Ace up to King",
            _ => "King down to Ace",
        };
        let columns = number(cards(spec)? / 13);
        return Some(format!(
            "Sort the cards into {columns} columns, each from {way} {run}."
        ));
    }
    if let Some(order) = spec.home_order {
        return homes_in_step(spec, order);
    }
    both_ways(spec)
        .or_else(|| from_any_card(spec))
        .or_else(|| foundations(spec))
        .or_else(|| mixed_homes(spec))
}

/// Homes of one suit each that look at each other for the ranks.
fn homes_in_step(spec: &GameSpec, order: HomeOrder) -> Option<String> {
    let homes = spec.zones_of(Foundation);
    let game = opening(spec)?;
    let dealt = !game.zone(*homes.first()?).is_empty();
    if homes.len() != 4 || spec.decks != 1 || spec.win != WinRule::AllCardsIn(Foundation) {
        return None;
    }
    let mut empties = spec
        .rules
        .iter()
        .filter(|rule| rule.to == Foundation)
        .map(|rule| rule.empty);
    let rest = match (order, dealt) {
        (HomeOrder::AsBefore, true)
            if empties.all(|empty| empty == EmptyAccepts::FoundationBase) =>
        {
            "The first takes its suit in any order. Each of the others starts with a card of the \
             rank dealt to the first, and then takes a card only if one of the same rank already \
             lies on the foundation to its left."
        }
        (HomeOrder::AllAlike, true)
            if empties.all(|empty| empty == EmptyAccepts::FoundationBase) =>
        {
            "All four get their ranks in the same order. The card dealt to the first starts it, \
             and the foundation with the most cards sets how it goes on."
        }
        (HomeOrder::AllAlike, false) if empties.all(|empty| empty == EmptyAccepts::Any) => {
            "All four get their ranks in the same order, which you choose: the foundation with \
             the most cards sets it for the others."
        }
        (HomeOrder::OneWay, true) if homes.iter().all(|&home| game.zone(home).len() == 1) => {
            "They start with the cards dealt there and all go the same way, up or down. The first \
             card you add decides which. Ace and King are neighbours."
        }
        _ => return None,
    };
    Some(format!("Build four foundations, one for each suit. {rest}"))
}

/// Homes of several kinds, each kind with a start and a way of its own.
fn mixed_homes(spec: &GameSpec) -> Option<String> {
    let game = opening(spec)?;
    let into: Vec<_> = spec
        .rules
        .iter()
        .filter(|rule| rule.to == Foundation && rule.from != Foundation)
        .collect();
    let mut kinds: Vec<(Link, Rank, usize, Vec<Option<Suit>>)> = Vec::new();
    for id in spec.zones_of(Foundation) {
        let home = &spec.zones[id.index()];
        if home.rank_groups.is_some() || home.ranks.is_some() || home.foundation_indicator.is_some()
        {
            return None;
        }
        let onto = home.onto_override?;
        let first = match (game.zone(id).first(), home.empty_override) {
            (Some(card), _) => card.card.rank,
            (None, Some(EmptyAccepts::Rank(rank))) => rank,
            _ => return None,
        };
        let most = usize::from(home.capacity?);
        match kinds.last_mut() {
            Some((link, rank, cards, suits)) if (*link, *rank, *cards) == (onto, first, most) => {
                suits.push(home.fixed_suit);
            }
            _ => kinds.push((onto, first, most, vec![home.fixed_suit])),
        }
    }
    let held: usize = kinds
        .iter()
        .map(|(_, _, most, homes)| most * homes.len())
        .sum();
    if into.is_empty() || spec.win != WinRule::AllCardsIn(Foundation) || held != cards(spec)? {
        return None;
    }
    let one_suit = kinds[0].0.suit == SuitRule::Same;
    let (mut built, mut alone, mut round) = (Vec::new(), None, None);
    for (link, first, most, suits) in &kinds {
        let plain = match link.suit {
            // As many homes for every suit.
            SuitRule::Same => suits
                .chunks(4)
                .all(|four| four.iter().copied().eq(Suit::ALL.map(Some))),
            _ => suits.iter().all(Option::is_none),
        };
        if !plain || link.colour != ColourRule::Any || (link.suit == SuitRule::Same) != one_suit {
            return None;
        }
        let homes = number(suits.len());
        if *most == 1 {
            let text = format!(" The other {homes} take one {} each.", name(*first));
            if alone.replace(text).is_some() {
                return None;
            }
            continue;
        }
        let (way, step, note) = match link.rank {
            RankStep::Ascending => ("up", 1, None),
            RankStep::Descending => ("down", 12, None),
            RankStep::AscendingWrap => ("up", 1, Some(" The Ace comes after the King.")),
            RankStep::DescendingWrap => ("down", 12, Some(" The King comes after the Ace.")),
            RankStep::DescendingByTwo => ("down two ranks at a time", 11, None),
            RankStep::Advance(RankAdvance::Two) => (
                "up two ranks at a time",
                2,
                Some(" An Ace comes after a Queen, and a Two after a King."),
            ),
            _ => return None,
        };
        let last = (usize::from(first.value()) - 1 + step * (most - 1)) % 13;
        // The ranks on the way there, to see whether they go round the corner.
        let way_there: Vec<_> = (0..*most)
            .map(|i| (usize::from(first.value()) - 1 + step * i) % 13)
            .collect();
        let turns = way_there
            .windows(2)
            .any(|two| (two[1] < two[0]) == way.starts_with("up"));
        if turns {
            let note = note?;
            let one_by_one = |note: &str| !note.contains("Two");
            let note = match round {
                Some(other) if other == note => note,
                Some(other) if one_by_one(other) && one_by_one(note) => {
                    " King and Ace are neighbours."
                }
                Some(_) => return None,
                None => note,
            };
            round = Some(note);
        }
        let foundations = if built.is_empty() { " foundations" } else { "" };
        built.push(format!(
            "{homes}{foundations} {way} from {} to {}",
            name(*first),
            NAMES[last]
        ));
    }
    let built: Vec<_> = built.iter().map(String::as_str).collect();
    Some(format!(
        "Build {}, {}.{}{}",
        list(&built, "and"),
        if one_suit {
            "all in suit"
        } else {
            "whatever the suits"
        },
        round.unwrap_or_default(),
        alone.unwrap_or_default()
    ))
}

/// Homes that build up from the Ace and as many that build down from the King.
fn both_ways(spec: &GameSpec) -> Option<String> {
    let homes = spec.zones_of(Foundation);
    let way = |link: Link, first| match (link, first) {
        (link, EmptyAccepts::Rank(Rank::Ace)) if link.rank == RankStep::Ascending => Some(true),
        (link, EmptyAccepts::Rank(Rank::King)) if link.rank == RankStep::Descending => Some(false),
        _ => None,
    };
    let into: Vec<_> = spec
        .rules
        .iter()
        .filter(|rule| rule.to == Foundation)
        .collect();
    let mut up = 0;
    for &home in &homes {
        let home = &spec.zones[home.index()];
        let mut ways = into.iter().map(|rule| {
            let onto = home.onto_override.unwrap_or(rule.onto);
            let suited = (onto.colour, onto.suit) == (ColourRule::Any, SuitRule::Same);
            way(onto, home.empty_override.unwrap_or(rule.empty)).filter(|_| suited)
        });
        let first = ways.next()??;
        if ways.any(|way| way != Some(first))
            || home.capacity != Some(13)
            || home.rank_groups.is_some()
            || home.ranks.is_some()
            || home.foundation_indicator.is_some()
        {
            return None;
        }
        up += usize::from(first);
    }
    let all = spec.win == WinRule::AllCardsIn(Foundation)
        && spec.run_suits.is_none()
        && homes.len() == 8
        && up == 4;
    all.then(|| {
        "Build four foundations up from Ace to King and four down from King to Ace. Each suit has \
         one of each kind."
            .into()
    })
}

/// Homes that each go round all ranks from the card dealt there, in any suit.
fn from_any_card(spec: &GameSpec) -> Option<String> {
    let homes = spec.zones_of(Foundation);
    let mut into = spec.rules.iter().filter(|rule| rule.to == Foundation);
    let first = into.next()?;
    let game = opening(spec)?;
    let alike = into.all(|rule| (rule.onto, rule.empty) == (first.onto, first.empty))
        && homes.iter().all(|&home| {
            let zone = &spec.zones[home.index()];
            game.zone(home).len() == 1
                && zone.capacity == Some(13)
                && zone.empty_override.is_none()
                && zone.onto_override.is_none()
                && zone.fixed_suit.is_none()
                && zone.rank_groups.is_none()
                && zone.ranks.is_none()
                && zone.foundation_indicator.is_none()
        });
    if !alike
        || first.empty != EmptyAccepts::None
        || spec.win != WinRule::AllCardsIn(Foundation)
        || (first.onto.colour, first.onto.suit) != (ColourRule::Any, SuitRule::Any)
    {
        return None;
    }
    let (step, round) = match first.onto.rank {
        RankStep::AscendingWrap => ("", "The Ace comes after the King."),
        RankStep::Advance(RankAdvance::Two) => (
            ", two ranks at a time",
            "An Ace comes after a Queen, and a Two after a King.",
        ),
        _ => return None,
    };
    Some(format!(
        "Build {} foundations of thirteen cards up from the card dealt on each{step}, whatever the \
         suits. {round}",
        number(homes.len())
    ))
}

/// "runs from King down to Ace, each in a single suit", for games that take
/// finished runs off the columns.
fn finished_run(spec: &GameSpec, collect: &CollectRule) -> Option<&'static str> {
    let one_suit = with_one_suit(spec).is_some();
    let fours = (collect.from, collect.to, collect.len) == (Tableau, Foundation, 4);
    if fours && collect.link.rank == RankStep::Equal {
        let any = (collect.link.colour, collect.link.suit) == (ColourRule::Any, SuitRule::Any);
        return any.then_some("sets of four cards of the same rank");
    }
    if (collect.from, collect.to, collect.len) != (Tableau, Foundation, 13) {
        return None;
    }
    Some(
        match (collect.link.rank, collect.link.colour, collect.link.suit) {
            (RankStep::Descending, ColourRule::Any, SuitRule::Same) if one_suit => {
                "runs from King down to Ace"
            }
            (RankStep::Descending, ColourRule::Any, SuitRule::Same) => {
                "runs from King down to Ace, each in a single suit"
            }
            (RankStep::Descending, ColourRule::Any, SuitRule::Any) => {
                "runs from King down to Ace, whatever their suits"
            }
            (RankStep::Descending, ColourRule::Alternating, SuitRule::Any) => {
                "runs from King down to Ace, each in alternating colours"
            }
            (RankStep::Ascending, ColourRule::Any, SuitRule::Same) if one_suit => {
                "runs from Ace up to King"
            }
            (RankStep::Ascending, ColourRule::Any, SuitRule::Same) => {
                "runs from Ace up to King, each in a single suit"
            }
            (RankStep::DescendingWrap, ColourRule::Any, SuitRule::Same) => {
                "runs of thirteen cards going down, each in a single suit and from any rank"
            }
            _ => return None,
        },
    )
}

/// The aim of a game that sends every card to foundations of one kind.
fn foundations(spec: &GameSpec) -> Option<String> {
    let homes = spec.zones_of(Foundation);
    let mut kinds = spec
        .rules
        .iter()
        .filter(|rule| rule.to == Foundation && rule.from != Foundation)
        .map(|rule| (rule.onto, rule.empty));
    let (onto, first) = kinds.next()?;
    let overridden = homes.iter().any(|&zone| {
        let zone = &spec.zones[zone.index()];
        zone.empty_override.is_some()
            || zone.onto_override.is_some()
            || zone.rank_groups.is_some()
            || zone.ranks.is_some()
            || zone.foundation_indicator.is_some()
            || zone.capacity.is_some_and(|most| most != 13)
    });
    if spec.win != WinRule::AllCardsIn(Foundation)
        || kinds.any(|kind| kind != (onto, first))
        || overridden
        || spec.run_suits.is_some()
        || homes.len() != 4 * usize::from(spec.decks)
    {
        return None;
    }
    let build = format!("Build {} foundations", number(homes.len()));
    let suits = match (onto.colour, onto.suit) {
        (ColourRule::Any, SuitRule::Same) => {
            format!("{} for each suit", number(spec.decks.into()))
        }
        (ColourRule::Any, SuitRule::Any) => "whatever the suits".to_owned(),
        (ColourRule::Alternating, SuitRule::Any) => "in alternating colours".to_owned(),
        (ColourRule::Any, SuitRule::Next) => NEXT_SUIT.to_owned(),
        _ => return None,
    };
    let first = match first {
        EmptyAccepts::Rank(first) => first,
        EmptyAccepts::FoundationBase
        | EmptyAccepts::SharedFoundationBase
        | EmptyAccepts::InitialFoundationBase
            if onto.rank == RankStep::AscendingWrap =>
        {
            let game = opening(spec)?;
            let start = if homes.iter().any(|&zone| !game.zone(zone).is_empty()) {
                "the first card dealt there"
            } else {
                "the first card you send there"
            };
            return Some(format!(
                "{build} up from the rank of {start}, with the Ace after the King, {suits}."
            ));
        }
        _ => return None,
    };
    let course = match (onto.rank, first) {
        (RankStep::Ascending, Rank::Ace) => "up from Ace to King".to_owned(),
        (RankStep::AscendingShort, Rank::Ace) => {
            "up from Ace to King, with the Seven after the Ace".to_owned()
        }
        (RankStep::Descending, Rank::King) => "down from King to Ace".to_owned(),
        (RankStep::AscendingWrap, first) if first != Rank::Ace => format!(
            "up from {} to {}, with the Ace after the King",
            name(first),
            NAMES[usize::from(first.value()) - 2]
        ),
        (RankStep::DescendingWrap, first) if first != Rank::King => format!(
            "down from {} to {}, with the King after the Ace",
            name(first),
            NAMES[usize::from(first.value())]
        ),
        _ => return None,
    };
    Some(format!("{build} {course}, {suits}."))
}

/// The only move of a game that plays every card on the waste or a foundation.
fn target(spec: &GameSpec) -> Option<&MoveRule> {
    let first = spec.rules.first()?;
    let alike = |rule: &MoveRule| {
        matches!(rule.from, Tableau | Pyramid | Waste)
            && matches!(rule.to, Waste | Foundation)
            && rule.max_run == MaxRun::One
            && (rule.to, rule.onto, rule.empty) == (first.to, first.onto, first.empty)
            && matches!(rule.onto.rank, RankStep::Adjacent | RankStep::AdjacentWrap)
            && (rule.onto.colour, rule.onto.suit) == (ColourRule::Any, SuitRule::Any)
    };
    let plain = spec.pair.is_none()
        && spec.collect.is_none()
        && spec.refill.is_none()
        && spec.compaction.is_none()
        && spec.reach.is_none()
        && spec.clock.is_none()
        && spec.sides.is_empty()
        && spec.longest_run.is_none()
        && spec.opens_from.is_none()
        && !spec.allows_buried_draw()
        && spec.zones.iter().all(|zone| {
            zone.empty_override.is_none()
                && zone.onto_override.is_none()
                && zone.fixed_suit.is_none()
                && (zone.role != Foundation || zone.capacity.is_none())
        });
    (plain && spec.rules.iter().all(alike)).then_some(first)
}

fn playing_on_a_target(spec: &GameSpec, target: &MoveRule) -> Option<Vec<String>> {
    let homes = spec.zones_of(target.to);
    let on = match (target.to, homes.len()) {
        (Waste, 1) => "the waste",
        (Foundation, 1) => "the foundation",
        (Foundation, _) => "any foundation",
        _ => return None,
    };
    let from: Vec<_> = spec.rules.iter().map(|rule| rule.from).collect();
    let card = if from.contains(&Pyramid) {
        "an uncovered card"
    } else {
        match from[..] {
            [Tableau] => "the top card of a column",
            [Waste] => "the top card of the waste",
            _ => return None,
        }
    };
    let mut lines = vec![format!(
        "Play {card} on {on} if it is one rank higher or lower, whatever the suit."
    )];
    lines.push(
        if target.onto.rank == RankStep::AdjacentWrap {
            "King and Ace are neighbours."
        } else {
            "King and Ace are not neighbours."
        }
        .into(),
    );
    let game = opening(spec)?;
    if homes.iter().any(|&zone| game.zone(zone).is_empty()) {
        match target.empty {
            EmptyAccepts::Any => lines.push(format!("Any top card can start {on}.")),
            // The first card of the stock starts the waste.
            _ if target.to == Waste => {}
            _ => return None,
        }
    }
    if from.contains(&Pyramid) {
        lines.push(uncovered(spec)?);
    } else if from.contains(&Tableau) {
        lines.push(if spec.deal_row.is_some() {
            "Cards never move between columns.".into()
        } else {
            "Cards never move between columns, and empty columns stay empty.".into()
        });
    }
    if from == [Tableau] && hides_cards(spec)? {
        lines.push("A hidden card turns up as soon as nothing lies on it.".into());
    }
    Some(lines)
}

/// What it takes to reach a card that others overlap.
fn uncovered(spec: &GameSpec) -> Option<String> {
    let mut text = "A card is uncovered when no other card lies on it.".to_owned();
    if hides_cards(spec)? {
        text.push_str(" A hidden card turns up as soon as it is uncovered.");
    }
    Some(text)
}

/// Cards that are selected first and then leave together.
fn removing_groups(group: GroupRule) -> Vec<String> {
    let suited = if group.one_suit { " of one suit" } else { "" };
    let few = usize::from(group.numeric_min);
    let many = usize::from(group.numeric_max);
    let count = if few == many {
        number(few)
    } else {
        format!("{} to {}", number(few), number(many))
    };
    let highest = name(group.highest_numeric);
    let mut lines = vec![if group.with_court {
        let courts: Vec<_> = NAMES[usize::from(group.highest_numeric.value())..].to_vec();
        format!(
            "Select {count} cards{suited} from Ace to {highest} that differ in rank and add up to \
             {}, and one {} to go with them. Ace counts as 1.",
            group.total,
            list(&courts, "or")
        )
    } else {
        format!(
            "Select {count} cards{suited} from Ace to {highest} that add up to {}. Ace counts as 1.",
            group.total
        )
    }];
    match group.special {
        SpecialGroup::Never => {}
        SpecialGroup::OneOfEach(ranks) => {
            let cards: Vec<_> = ranks.iter().map(|&rank| with_article(rank)).collect();
            let cards: Vec<_> = cards.iter().map(String::as_str).collect();
            let suits = if group.one_suit {
                "of one suit"
            } else {
                "of any suits"
            };
            lines.push(format!(
                "{}, {suits}, also leave together.",
                capital(&list(&cards, "and"))
            ));
        }
        SpecialGroup::SameRankFour(from) => {
            let ranks: Vec<_> = (from.value()..=13)
                .map(|value| format!("four {}s", NAMES[usize::from(value) - 1]))
                .collect();
            let ranks: Vec<_> = ranks.iter().map(String::as_str).collect();
            lines.push(format!(
                "{} also leave together.",
                capital(&list(&ranks, "or"))
            ));
        }
    }
    lines
}

/// Games that remove cards in pairs.
fn removing_pairs(spec: &GameSpec, pair: &PairRule) -> Option<Vec<String>> {
    let sources = [Pyramid, Tableau, Reserve, Waste, Stock];
    if !spec.rules.is_empty()
        || spec.collect.is_some()
        || spec.reach.is_some()
        || spec.clock.is_some()
        || spec.allows_buried_draw()
        || !pair.from.iter().all(|role| sources.contains(role))
        || spec.zones.iter().any(|zone| zone.manual_last_reveal)
    {
        return None;
    }
    // Side by side every card is free, elsewhere others may lie on it.
    let piles = spec.zones.iter().any(|zone| {
        pair.from.contains(&zone.role)
            && matches!(zone.role, Pyramid | Tableau)
            && (zone.capacity != Some(1) || !zone.blocked_by.is_empty())
    });
    let two = if piles {
        "two uncovered cards"
    } else {
        "two cards"
    };
    let values = |total: u8| {
        let faces: Vec<_> = [(11, "Jack as 11"), (12, "Queen as 12"), (13, "King as 13")]
            .into_iter()
            .filter(|&(value, _)| value < total)
            .map(|(_, text)| text)
            .collect();
        let mut all = vec!["Ace counts as 1"];
        all.extend(faces);
        list(&all, "and")
    };
    let mut lines = vec![match pair.matching {
        PairMatch::Sum(total) => format!(
            "Remove {two} whose ranks add up to {total}. {}.",
            values(total)
        ),
        PairMatch::EitherSum(low, high) => format!(
            "Remove {two} whose ranks add up to {low} or {high}. {}.",
            values(low.max(high))
        ),
        PairMatch::SumOrHighPair { sum, from } => {
            let equal: Vec<_> = (from.value()..=13)
                .map(|value| format!("two {}s", NAMES[usize::from(value) - 1]))
                .collect();
            let equal: Vec<_> = equal.iter().map(String::as_str).collect();
            let mut text = format!(
                "Remove {two} whose ranks add up to {sum}, or {}. {}.",
                list(&equal, "or"),
                values(sum)
            );
            for value in sum..from.value() {
                let _ = write!(
                    text,
                    " {}s are never removed.",
                    NAMES[usize::from(value) - 1]
                );
            }
            text
        }
        PairMatch::ElevenOrCourt => format!(
            "Remove {two} whose ranks add up to 11, two Jacks, or a Queen and a King. {}.",
            values(11)
        ),
        PairMatch::EqualRank => format!("Remove {two} of the same rank, whatever the suits."),
        PairMatch::RankAndColour => format!(
            "Remove {two} of the same rank and the same colour, such as two red Sixes."
        ),
        PairMatch::RankOtherColour => {
            format!("Remove {two} of the same rank, one red and one black.")
        }
        PairMatch::SameCard => {
            format!("Remove {two} that are exactly alike, with the same rank and the same suit.")
        }
        PairMatch::Near => format!(
            "Remove {two} of the same rank or of neighbouring ranks. King and Ace are not \
             neighbours."
        ),
        PairMatch::Next { round } => format!(
            "Remove {two} of neighbouring ranks, whatever the suits. King and Ace are {}neighbours.",
            if round { "" } else { "not " }
        ),
        PairMatch::SameSuit => format!("Remove {two} of the same suit, whatever the ranks."),
        PairMatch::CourtInSuit => {
            format!("Send {two} of one suit home together: a King and a Queen, or a Jack and an Ace.")
        }
        PairMatch::SameSuitNonAce => {
            format!("Remove {two} of the same suit. Aces are never removed.")
        }
        PairMatch::Group(group) => {
            let mut lines = removing_groups(group);
            if let SingleRemoval::Rank(rank) = pair.single {
                lines.push(format!("{} leaves by itself.", capital(&with_article(rank))));
            }
            lines.push(
                "Click the discard pile or press Enter to remove the cards you selected. Esc \
                 clears the selection."
                    .into(),
            );
            return Some(lines);
        }
        PairMatch::EqualUpTo(most) => format!(
            "Remove {two} of the same rank, from Ace to {}. The suits do not matter.",
            name(most)
        ),
        PairMatch::RankOrSuit => format!("Remove {two} of the same rank or the same suit."),
        PairMatch::Never | PairMatch::Stretch(_) => return None,
    }];
    match pair.single {
        SingleRemoval::Never => {}
        SingleRemoval::Rank(rank) if piles => {
            lines.push(format!("Remove an uncovered {} by itself.", name(rank)));
        }
        SingleRemoval::Rank(rank) => {
            lines.push(format!("Remove {} by itself.", with_article(rank)));
        }
        SingleRemoval::From(_) | SingleRemoval::Dominated { .. } | SingleRemoval::Enclosed => {
            return None
        }
    }
    match pair.reach {
        PairReach::Any => {}
        PairReach::Apart(_) | PairReach::InRow => return None,
        PairReach::FromMemory => lines.extend([
            "All cards lie face down. Turn up two of them. If they make a pair, they leave the \
             table by themselves."
                .into(),
            "If they do not, look at them and remember them. They are turned down again when you \
             turn up the next card."
                .into(),
            "There is no undo and no hint, because a card you have seen cannot be unseen.".into(),
        ]),
        PairReach::RowOrColumn => {
            lines.push("The two cards must lie in the same row or the same column.".into());
        }
        PairReach::Neighbors { diagonal } => {
            let touch = if diagonal {
                "by an edge or a corner"
            } else {
                "by an edge"
            };
            lines.push(format!(
                "The two cards must touch {touch}. The end of a row does not touch the start of \
                 the next."
            ));
        }
    }
    for &role in &pair.from {
        let several = spec.zones_of(role).len() > 1;
        match role {
            Pyramid => {}
            Tableau if !pair.from.contains(&Pyramid) => {}
            Tableau => lines.push(
                "The top cards of the side piles can be paired too, also with each other.".into(),
            ),
            Reserve => {
                let single = spec
                    .zones
                    .iter()
                    .all(|zone| zone.role != Reserve || zone.capacity == Some(1));
                lines.push(match (single, several) {
                    (true, _) => "The cards in the reserve can be paired too.".into(),
                    (false, false) => "The top card of the reserve can be paired too.".into(),
                    (false, true) => return None,
                });
            }
            Waste if several => lines.push(
                "The top cards of the wastes can be paired too, also with each other.".into(),
            ),
            Waste => lines.push("The top card of the waste can be paired too.".into()),
            Stock => lines.push(
                "The top of the stock lies open. Pick another card first and then the stock to \
                 pair the two."
                    .into(),
            ),
            _ => return None,
        }
    }
    if piles {
        lines.push(uncovered(spec)?);
    }
    let columns = &spec.zones[spec.first_of(pair.from[0])?.index()];
    if columns.role == Tableau
        && columns.capacity.is_none()
        && spec.refill.is_none_or(|refill| refill.to != Tableau)
        && spec.compaction.is_none()
    {
        lines.push(match spec.deal_row {
            None => "Empty columns stay empty.".into(),
            Some(row) if row.to == Tableau => {
                "Empty columns stay empty until the next deal.".into()
            }
            Some(_) => return None,
        });
    }
    Some(lines)
}

/// One sentence or two for each kind of move, always in this order: building the
/// columns, moving several cards, empty columns, other piles, the foundations.
fn moves(spec: &GameSpec) -> Option<Vec<String>> {
    let mut lines = moves_once_open(spec)?;
    if let Some(role) = spec.opens_from {
        let first = match role {
            Tableau => "a column",
            Reserve => "a reserve",
            _ => return None,
        };
        lines.insert(
            0,
            format!(
                "Start by playing the top card of {first} to a foundation. Nothing else can be \
                 done before that."
            ),
        );
    }
    Some(lines)
}

/// The moves of a game, without the one that some games have to start with.
fn moves_once_open(spec: &GameSpec) -> Option<Vec<String>> {
    if let Some(pair) = &spec.pair {
        return removing_pairs(spec, pair);
    }
    if let Some(target) = target(spec) {
        return playing_on_a_target(spec, target);
    }
    let capacity = spec
        .first_of(Tableau)
        .and_then(|column| spec.zones[column.index()].capacity);
    let special_columns = spec.zones.iter().any(|zone| {
        zone.role == Tableau
            && (zone.empty_override.is_some()
                || zone.onto_override.is_some()
                || zone.capacity != capacity
                || zone.fixed_suit.is_some()
                || !zone.refilled_by.is_empty()
                || zone.closed_to.is_some()
                || !zone.blocked_by.is_empty())
    });
    if special_columns
        || spec.reach.is_some()
        || spec.zones.iter().any(|zone| zone.manual_last_reveal)
        || spec.compaction.is_some()
        || spec.heads.is_some()
        || spec.wakes_reserves
        || spec.clock.is_some()
        || (spec.allows_buried_draw() && !spec.raise_buried)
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
        if spec.first_of(from).is_some()
            && spec.collect.is_none()
            && !matches!(spec.win, WinRule::SortedColumns(_))
        {
            rule(from, Foundation)?;
        }
    }
    if spec.rules.iter().any(|rule| {
        !matches!(rule.to, Tableau | Foundation | Cell | Reserve)
            || spec.first_of(rule.to).is_none()
    }) {
        return None;
    }
    let between = rule(Tableau, Tableau);
    let sorting = matches!(spec.win, WinRule::SortedColumns(_));
    if !spec.rules.iter().any(|rule| rule.to == Tableau) {
        if spec.first_of(Tableau).is_none() {
            // Nothing but a waste to play from.
            let plain = spec
                .rules
                .iter()
                .all(|rule| (rule.from, rule.to) == (Waste, Foundation));
            return (plain && spec.first_of(Waste).is_some()).then(|| {
                vec![
                    "There are no columns. A card can only go from the waste to a foundation."
                        .into(),
                ]
            });
        }
        let mut lines = vec![
            "Only the top card of a column can be played. Nothing can be put on the columns."
                .into(),
        ];
        match spec.refill {
            Some(refill) if refill.count == 1 => lines.push(refilled_singly(spec, refill, None)?),
            Some(refill) => lines.push(refilled(refill, None)?),
            None if spec.deal_row.is_none() => {
                lines.push("Empty columns stay empty.".into());
            }
            None if spec.deal_row.is_some_and(|row| row.to == Tableau) => {
                lines.push("Empty columns stay empty until the next deal.".into());
            }
            None => return None,
        }
        lines.extend(side_piles(spec)?);
        lines.push(leaving_home(spec)?);
        if hides_cards(spec)? {
            lines.push("A hidden card turns up as soon as nothing lies on it.".into());
        }
        return Some(lines);
    }
    // Without moves between columns, the waste still builds on them.
    let build = between.or_else(|| rule(Waste, Tableau))?;
    if spec.first_of(Waste).is_some() {
        rule(Waste, Tableau)?;
    }
    // Every card that reaches a column builds on it in the same way.
    if spec
        .rules
        .iter()
        .any(|rule| rule.to == Tableau && rule.onto != build.onto && !only_fills_gaps(rule))
    {
        return None;
    }
    let free = (build.onto.rank, build.onto.colour, build.onto.suit)
        == (RankStep::Any, ColourRule::Any, SuitRule::Any);
    let mut lines = vec![match build.onto.rank {
        RankStep::Any if free && between.is_none() => {
            "The card on the waste can go on any column, whatever its rank and suit.".into()
        }
        RankStep::Never => "Nothing can be built on the columns.".into(),
        _ => building(build.onto, with_one_suit(spec).is_some())?,
    }];
    if spec.zones.iter().any(|zone| zone.one_way) {
        lines.push(
            "A column that goes up keeps going up, and one that goes down keeps going down. With \
             one card left it can go either way."
                .into(),
        );
    }
    lines.push(match between {
        Some(rule) if rule.onto.rank == RankStep::Never => {
            "Cards in the columns can only go to a foundation or to an empty column.".into()
        }
        Some(rule) => runs(spec, rule)?,
        None => "Cards never move between columns.".into(),
    });
    // A column that nothing can be built on needs no other limit.
    if let Some(most) = capacity.filter(|_| build.onto.rank != RankStep::Never) {
        lines.push(format!(
            "A column holds at most {} cards.",
            number(most.into())
        ));
    }
    lines.push(empty_columns(spec, build)?);
    lines.extend(side_piles(spec)?);
    if let Some(collect) = spec.collect {
        if spec
            .rules
            .iter()
            .any(|rule| rule.to == Foundation || rule.from == Foundation)
        {
            return None;
        }
        lines.push(
            match finished_run(spec, &collect)? {
                "sets of four cards of the same rank" => {
                    "Four cards of the same rank on top of each other go to the foundations by themselves."
                }
                "runs from King down to Ace" => {
                    "A full run from King to Ace goes to the foundations by itself."
                }
                "runs from King down to Ace, whatever their suits" => {
                    "A full run from King to Ace goes to the foundations by itself, whatever its \
                     suits."
                }
                "runs from Ace up to King" => {
                    "A full run from Ace to King goes to the foundations by itself."
                }
                "runs from Ace up to King, each in a single suit" => {
                    "A full run from Ace to King in one suit goes to the foundations by itself."
                }
                text if text.ends_with("alternating colours") => {
                    "A full run from King to Ace in alternating colours goes to the foundations by \
                     itself."
                }
                text if text.ends_with("any rank") => {
                    "Thirteen cards in order in one suit go to the foundations by themselves, \
                     whatever rank they start on."
                }
                _ => "A full run from King to Ace in one suit goes to the foundations by itself.",
            }
            .into(),
        );
    } else if !sorting {
        lines.push(leaving_home(spec)?);
    } else if spec.first_of(Foundation).is_some() {
        return None;
    }
    if spec.raise_buried {
        lines.push(
            "Once in the game you can bring a covered card to the top of its own column: press \
             it, then press the same column again."
                .into(),
        );
    }
    if hides_cards(spec)? {
        lines.push("A hidden card turns up as soon as nothing lies on it.".into());
    }
    Some(lines)
}

/// How columns build and which cards move together, for a game whose other rules
/// are in its own words.
pub(super) fn columns(spec: &GameSpec) -> Vec<String> {
    let rule = spec
        .rules
        .iter()
        .find(|rule| (rule.from, rule.to) == (Tableau, Tableau));
    rule.map_or_else(Vec::new, |rule| {
        building(rule.onto, with_one_suit(spec).is_some())
            .into_iter()
            .chain(runs(spec, rule))
            .collect()
    })
}

/// How the suits follow each other for [`SuitRule::Next`].
const NEXT_SUIT: &str =
    "with clubs on hearts, diamonds on clubs, spades on diamonds and hearts on \
                         spades";

/// A reserve whose cards may fill an empty column but never build on another.
fn only_fills_gaps(rule: &MoveRule) -> bool {
    (rule.from, rule.onto.rank, rule.empty) == (Reserve, RankStep::Never, EmptyAccepts::Any)
}

fn building(onto: Link, one_suit: bool) -> Option<String> {
    if (onto.rank, onto.colour, onto.suit) == (RankStep::Equal, ColourRule::Any, SuitRule::Any) {
        return Some("Build columns with cards of the same rank.".into());
    }
    if (onto.rank, onto.colour, onto.suit)
        == (RankStep::SuitedOrEqual, ColourRule::Any, SuitRule::Any)
    {
        return Some(
            "Build columns down in the same suit, or with cards of the same rank in any suit."
                .into(),
        );
    }
    if onto.rank == RankStep::DescendingBySuit {
        return Some(
            "Build columns down in the same suit: clubs by one rank, spades by two, hearts by \
             three and diamonds by four. The King comes after the Ace."
                .into(),
        );
    }
    if onto.suit == SuitRule::Next {
        return (onto.rank == RankStep::Descending)
            .then(|| format!("Build columns down, {NEXT_SUIT}."));
    }
    if (onto.rank, onto.colour, onto.suit)
        == (
            RankStep::EqualOrDescending,
            ColourRule::Alternating,
            SuitRule::Any,
        )
    {
        return Some(
            "Build columns in alternating colours with a card of the same rank or one rank lower."
                .into(),
        );
    }
    let (direction, round) = match onto.rank {
        RankStep::Descending => ("down", ""),
        RankStep::DescendingShort => ("down", " An Ace goes on a Seven."),
        RankStep::DescendingWrap => ("down", " A King goes on an Ace."),
        RankStep::DescendingAceHigh => (
            "down",
            " The Ace ranks above the King, so no Ace goes on a Two.",
        ),
        RankStep::Ascending => ("up", ""),
        RankStep::AscendingWrap => ("up", " An Ace goes on a King."),
        RankStep::Adjacent => ("up or down", ""),
        RankStep::DescendingByTwo => ("down two ranks at a time", ""),
        RankStep::DescendingByTwoWrap => (
            "down two ranks at a time",
            " A Queen goes on an Ace, and a King on a Two.",
        ),
        RankStep::AdjacentWrap => ("up or down", " King and Ace are neighbours."),
        _ => return None,
    };
    let cards = match (onto.colour, onto.suit) {
        (ColourRule::Alternating, SuitRule::Any) => " in alternating colours",
        (ColourRule::Same, SuitRule::Any) => " in the same colour",
        (ColourRule::Any, SuitRule::Same) => " in the same suit",
        (ColourRule::Any, SuitRule::Different) => " on any suit but the card’s own",
        (ColourRule::Any, SuitRule::Any) if one_suit => "",
        (ColourRule::Any, SuitRule::Any) => ", whatever the suits",
        _ => return None,
    };
    Some(format!("Build columns {direction}{cards}.{round}"))
}

/// Whether the cards on top come along in whatever order they lie.
fn any_order(rule: &MoveRule) -> bool {
    rule.max_run == MaxRun::Unlimited
        && (rule.run.rank, rule.run.colour, rule.run.suit)
            == (RankStep::Any, ColourRule::Any, SuitRule::Any)
}

/// What carries the cards of a run that moves card by card or part by part.
fn spaces(spec: &GameSpec, rule: &MoveRule) -> String {
    let cells = match spec.zones_of(ZoneRole::Cell).len() {
        0 => return "empty columns".into(),
        1 => "room in the cell",
        _ => "room in the cells",
    };
    if rule.empty == EmptyAccepts::Any {
        format!("{cells} and empty columns")
    } else {
        cells.into()
    }
}

fn runs(spec: &GameSpec, rule: &MoveRule) -> Option<String> {
    let spaces = spaces(spec, rule);
    // What may lie on each other in a run that moves as one.
    let ordered = if rule.run == rule.onto {
        "an ordered run"
    } else if rule.run.suit == SuitRule::Same && rule.run.rank == rule.onto.rank {
        "an ordered run of one suit"
    } else if rule.run.suit == SuitRule::Any && rule.run.rank == rule.onto.rank {
        match rule.run.colour {
            ColourRule::Same => "an ordered run of one colour",
            ColourRule::Alternating => "an ordered run in alternating colours",
            _ => "",
        }
    } else {
        ""
    };
    let one = "Move one card at a time, never a run.";
    Some(match rule.max_run {
        MaxRun::One => one.into(),
        MaxRun::Unlimited if any_order(rule) => {
            "Move any open card together with all the cards on top of it, in whatever order they lie."
                .into()
        }
        MaxRun::OneWithEmptyBuffers => {
            format!(
                "Move one card at a time. A run moves in one step if {spaces} would let you move \
                 it card by card."
            )
        }
        MaxRun::Unlimited if rule.run == rule.onto && rule.run.rank == RankStep::Equal => {
            "Cards of the same rank move together, all of them or only some.".into()
        }
        MaxRun::Unlimited if rule.run == rule.onto && rule.run.rank == RankStep::SuitedOrEqual => {
            "Several cards move together if they all go down in one suit or are all of the same \
             rank. A mix of the two does not move."
                .into()
        }
        _ if ordered.is_empty()
            || matches!(rule.run.rank, RankStep::Equal | RankStep::SuitedOrEqual) =>
        {
            return None
        }
        MaxRun::Unlimited if rule.run == rule.onto => {
            "An ordered run moves as one, whole or only the end of it.".into()
        }
        MaxRun::Unlimited => format!("Several cards move together only as {ordered}."),
        MaxRun::OneOrWholeRun if rule.run == rule.onto => {
            "Move the last card of a column, or the whole column at once.".into()
        }
        MaxRun::OneToEmpty if rule.run == rule.onto => {
            "An ordered run moves as one between columns, whole or only the end of it.".into()
        }
        MaxRun::OneToEmpty => {
            format!("Several cards move together between columns only as {ordered}.")
        }
        MaxRun::UnlimitedWithEmptyBuffers => format!(
            "Several cards move together as {ordered}. A mixed run also moves if {spaces} \
             would let you move it part by part."
        ),
        MaxRun::FreeCells => format!(
            "Move {ordered} in one step if empty cells and columns would let you move it card by \
             card."
        ),
        MaxRun::FreeCellsOnly => {
            format!("Move {ordered} in one step if empty cells would let you move it card by card.")
        }
        MaxRun::OneWithZoneBuffers
        | MaxRun::WholePile
        | MaxRun::WholeRun
        | MaxRun::OneOrWholeRun
        | MaxRun::WholeRunOfSeveral => return None,
    })
}

fn empty_columns(spec: &GameSpec, between: &MoveRule) -> Option<String> {
    let takes = |empty| {
        spec.rules
            .iter()
            .filter(move |rule| rule.to == Tableau && rule.empty == empty)
    };
    let several = !matches!(between.max_run, MaxRun::One | MaxRun::OneOrWholeRun);
    let same = spec
        .rules
        .iter()
        .filter(|rule| rule.to == Tableau)
        .all(|rule| rule.empty == between.empty);
    // Where columns only take cards from other piles, those must be named.
    let outside = between.empty == EmptyAccepts::Any
        && !spec
            .rules
            .iter()
            .any(|rule| (rule.from, rule.to) == (Tableau, Tableau));
    let rule = if same && !outside {
        match between.empty {
            EmptyAccepts::Any if any_order(between) => {
                "any open card, with all the cards on top of it, can fill an empty column."
                    .to_owned()
            }
            EmptyAccepts::Rank(rank) if any_order(between) => format!(
                "only {}, with all the cards on top of it, can fill an empty column.",
                with_article(rank)
            ),
            EmptyAccepts::Any if between.max_run == MaxRun::OneToEmpty => {
                "any card can fill an empty column, but only one card at a time.".to_owned()
            }
            EmptyAccepts::Any if several => "any card or run can fill an empty column.".to_owned(),
            EmptyAccepts::Any => "any card can fill an empty column.".to_owned(),
            EmptyAccepts::None if spec.deal_row.is_some_and(|row| row.to == Tableau) => {
                "empty columns stay empty until the next deal.".to_owned()
            }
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
            EmptyAccepts::RankFirst(rank) if several => {
                let one = with_article(rank);
                format!(
                    "only {one}, or a run headed by {one}, can fill an empty column. Once every {} \
                     is at the bottom of a column, any card or run can.",
                    name(rank)
                )
            }
            EmptyAccepts::RankUntil(rank, Stock) => {
                let one = with_article(rank);
                let (first, then) = if any_order(between) {
                    (
                        format!("{one}, with all the cards on top of it,"),
                        "any open card can, with all the cards on top of it",
                    )
                } else if several {
                    (
                        format!("{one}, or a run headed by {one},"),
                        "any card or run can",
                    )
                } else {
                    (one, "any card can")
                };
                format!(
                    "only {first} can fill an empty column until the stock is empty. Then {then}."
                )
            }
            EmptyAccepts::EitherRank(rank, other) if !several => format!(
                "only {} or {} can fill an empty column.",
                with_article(rank),
                with_article(other)
            ),
            EmptyAccepts::BelowFoundationBase => {
                let run = if several {
                    ", or a run headed by one,"
                } else {
                    ""
                };
                format!(
                    "only a card one rank below the first cards of the foundations{run} can fill \
                     an empty column."
                )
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
    let Some(refill) = spec.refill.filter(|refill| refill.to != Waste) else {
        return Some(capital(&rule));
    };
    if refill.count != 1 {
        return refilled(refill, Some(&rule));
    }
    if refill.to != Tableau {
        return None;
    }
    if spec.refills_once {
        // Nothing is on the waste yet when the game opens.
        return Some(format!(
            "After the first card on a foundation, the stock fills all empty columns. Later on, \
             {rule}"
        ));
    }
    refilled_singly(spec, refill, Some(&rule))
}

/// Columns that get one card as soon as they are empty; `then` is the rule for
/// empty columns once there is nothing left to fill them with.
fn refilled_singly(spec: &GameSpec, refill: RefillRule, then: Option<&str>) -> Option<String> {
    if refill.to != Tableau || refill.count != 1 {
        return None;
    }
    let rule = then.unwrap_or("it stays empty.");
    let source = |role| match role {
        Stock => Some("the stock"),
        role => pile(spec, role),
    };
    let (first, second) = (source(refill.from)?, refill.fallback);
    if spec.zones_of(refill.from).len() > 1 {
        let second = source(second?)?;
        return Some(format!(
            "An empty column is filled at once from {first}, the one with most cards. When those \
             are empty, it is filled from {second}. When that is empty too, {rule}"
        ));
    }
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

/// Columns that take several cards at once from the stock; `then` is the rule
/// for empty columns once it has run out.
fn refilled(refill: RefillRule, then: Option<&str>) -> Option<String> {
    if refill.to != Tableau || refill.count < 2 {
        return None;
    }
    let count = number(refill.count.into());
    if (refill.from, refill.fallback) == (Waste, Some(Stock)) {
        let then = then.unwrap_or("empty columns stay empty.");
        return Some(format!(
            "An empty column gets the top {count} cards of the waste at once, or as many as there \
             are. If the waste is empty, it gets the next {count} of the stock. When both are \
             empty, {then}"
        ));
    }
    if (refill.from, refill.fallback) != (Stock, None) {
        return None;
    }
    let then = match then {
        Some(rule) => format!(" When the stock is empty, {rule}"),
        None => " When the stock is empty, empty columns stay empty.".to_owned(),
    };
    Some(format!(
        "An empty column gets the next {count} cards of the stock at once.{then}"
    ))
}

/// Cells and reserves: what they hold and where it comes from.
fn side_piles(spec: &GameSpec) -> Option<Vec<String>> {
    let mut lines = Vec::new();
    for role in [Cell, Reserve] {
        let zones: Vec<_> = spec.zones.iter().filter(|zone| zone.role == role).collect();
        let into: Vec<_> = spec.rules.iter().filter(|rule| rule.to == role).collect();
        let Some(first) = zones.first() else { continue };
        if first.opens_after.is_some() {
            lines.push(pocket(spec)?);
            continue;
        }
        if let Some(line) = ranked_cells(spec, &zones, &into) {
            lines.push(line);
            continue;
        }
        let suited = first.fixed_suit.is_some();
        if zones.iter().any(|zone| {
            zone.empty_override.is_some()
                || zone.onto_override.is_some()
                || zone.manual_last_reveal
                || !zone.blocked_by.is_empty()
                || zone.opens_after.is_some()
                || zone.fixed_suit.is_some() != suited
                || (zone.capacity != first.capacity && !into.is_empty())
        }) || (suited && role != Cell)
        {
            return None;
        }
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
        let sorting = matches!(spec.win, WinRule::SortedColumns(_));
        let building = spec.rules.iter().any(|rule| rule.to == Tableau);
        let until = if building {
            "until it fits somewhere else"
        } else {
            "until it fits on a foundation"
        };
        // Where no column is built on, every card only fills gaps and the
        // sentences about the columns say so.
        let columns_build = spec
            .rules
            .iter()
            .any(|rule| rule.to == Tableau && rule.onto.rank != RankStep::Never);
        let fills_gaps = columns_build
            && spec
                .rules
                .iter()
                .any(|rule| rule.to == Tableau && rule.from == role && only_fills_gaps(rule));
        if role == Reserve && building && into.is_empty() && (fills_gaps || !leaves(Tableau)) {
            if zones.len() != 1 || !leaves(Foundation) {
                return None;
            }
            let gaps = if fills_gaps {
                " or into an empty column"
            } else {
                ""
            };
            lines.push(format!(
                "The top card of the reserve can only go to a foundation{gaps}. Nothing goes back \
                 there."
            ));
            continue;
        }
        if (building && !leaves(Tableau))
            || (!leaves(Foundation) && spec.collect.is_none() && !sorting)
        {
            return None;
        }
        if into.is_empty() {
            let single = zones.iter().all(|zone| zone.capacity == Some(1));
            lines.push(match (role, zones.len()) {
                (Reserve, 1) => {
                    "The top card of the reserve can be played. Nothing goes back there.".into()
                }
                (Reserve, 2) if single => {
                    "Both cards in the reserve can be played. Nothing goes back there.".into()
                }
                (Reserve, count) if single => format!(
                    "All {} cards in the reserve can be played. Nothing goes back there.",
                    number(count)
                ),
                (Reserve, _) => {
                    "The top card of each reserve can be played. Nothing goes back there.".into()
                }
                _ => return None,
            });
            continue;
        }
        if first.capacity.is_none() {
            lines.push(match role {
                Reserve => built_reserves(spec, &into)?,
                _ => run_cell(spec, &zones, &into)?,
            });
            continue;
        }
        lines.push(match (role, first.capacity?, into[0].empty) {
            (Cell, 1, EmptyAccepts::Any) if zones.len() == 1 && !suited => {
                format!("The cell holds any one card from {from}, {until}.")
            }
            (Cell, 1, EmptyAccepts::Any) if suited => format!(
                "Each of the {} cells holds one card of its own suit from {from}, {until}.",
                number(zones.len())
            ),
            (Cell, 1, EmptyAccepts::Any) if zones.iter().any(|zone| zone.vanishes) => format!(
                "Each of the {} cells holds any one card from {from}, {until}. The last cell is gone \
                 once its first card has left it.",
                number(zones.len())
            ),
            (Cell, 1, EmptyAccepts::Any) => format!(
                "Each of the {} cells holds any one card from {from}, {until}.",
                number(zones.len())
            ),
            (Cell | Reserve, most, EmptyAccepts::Any)
                if zones.len() == 1 && into.iter().all(|rule| rule.onto.rank == RankStep::Any) =>
            {
                let most = if usize::from(most) >= cards(spec)? {
                    "any number of".to_owned()
                } else {
                    format!("up to {}", number(most.into()))
                };
                format!(
                    "The {} holds {most} cards, placed one at a time from {from}. Only the last \
                     one in can be played.",
                    if role == Cell { "cell" } else { "reserve" },
                )
            }
            (Reserve, most, EmptyAccepts::Rank(rank))
                if zones.len() == 1
                    && into.iter().all(|rule| rule.onto.rank == RankStep::Equal) =>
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

/// Two cells for one card each, of a rank of their own.
fn ranked_cells(spec: &GameSpec, zones: &[&ZoneSpec], into: &[&MoveRule]) -> Option<String> {
    let &[one, other] = zones else {
        return None;
    };
    let rank = |zone: &ZoneSpec| match zone.empty_override {
        Some(EmptyAccepts::Rank(rank))
            if (zone.role, zone.capacity, zone.fixed_suit) == (Cell, Some(1), None) =>
        {
            Some(with_article(rank))
        }
        _ => None,
    };
    let leaves = |to| {
        spec.rules
            .iter()
            .any(|rule| (rule.from, rule.to) == (Cell, to))
    };
    let from: Vec<_> = into
        .iter()
        .map(|rule| pile(spec, rule.from))
        .collect::<Option<_>>()?;
    let text = format!(
        "One cell holds only {} and the other only {}, from {}, until it fits somewhere else.",
        rank(one)?,
        rank(other)?,
        list(&from, "or")
    );
    (leaves(Tableau) && leaves(Foundation)).then_some(text)
}

/// Several reserves that are built on in the same way as the columns.
fn built_reserves(spec: &GameSpec, into: &[&MoveRule]) -> Option<String> {
    let rule = |from, to| {
        spec.rules
            .iter()
            .find(|rule| (rule.from, rule.to) == (from, to))
    };
    let (columns, out) = (rule(Tableau, Tableau)?, rule(Reserve, Tableau)?);
    let (back, across) = (rule(Tableau, Reserve)?, rule(Reserve, Reserve)?);
    let known = into.len() == 2
        && (columns.onto.rank, columns.onto.colour, columns.onto.suit)
            == (RankStep::Descending, ColourRule::Any, SuitRule::Same)
        && [out, back, across].iter().all(|rule| {
            (rule.run, rule.onto, rule.empty) == (columns.run, columns.onto, EmptyAccepts::Any)
        })
        && back.max_run == MaxRun::OneToEmpty;
    let leaving = match (out.max_run, across.max_run) {
        _ if !known => return None,
        (MaxRun::One, MaxRun::One) => {
            "Only the top card leaves a reserve, but a run from a column can go onto a card there."
        }
        (MaxRun::Unlimited, MaxRun::OneToEmpty) => {
            "Runs move from and to the reserves as between columns."
        }
        _ => return None,
    };
    Some(format!(
        "Build the reserves down in the same suit too, with cards from a column or another \
         reserve. {leaving} An empty reserve takes any card, but only one at a time."
    ))
}

/// A cell that holds one card or one run while it lasts.
fn run_cell(spec: &GameSpec, zones: &[&ZoneSpec], into: &[&MoveRule]) -> Option<String> {
    let rule = |from| {
        spec.rules
            .iter()
            .find(|rule| (rule.from, rule.to) == (from, Tableau))
    };
    let &[into] = into else {
        return None;
    };
    let (columns, back) = (rule(Tableau)?, rule(Cell)?);
    let known = zones.len() == 1
        && into.from == Tableau
        && (into.onto.rank, into.empty) == (RankStep::Never, EmptyAccepts::Any)
        && [into, columns, back]
            .iter()
            .all(|rule| (rule.max_run, rule.run) == (MaxRun::Unlimited, columns.onto));
    known.then(|| {
        "The cell holds one card or one ordered run from a column. The run can leave whole, or \
         only the end of it. Nothing more goes there until the cell is empty."
            .into()
    })
}

/// The one place for cards that opens when the stock has run out.
fn pocket(spec: &GameSpec) -> Option<String> {
    let &[zone] = spec.zones_of(Cell).as_slice() else {
        return None;
    };
    let zone = &spec.zones[zone.index()];
    let rule = |from, to| {
        spec.rules
            .iter()
            .find(|rule| (rule.from, rule.to) == (from, to))
    };
    let (into, back, home) = (
        rule(Tableau, Cell)?,
        rule(Cell, Tableau)?,
        rule(Cell, Foundation)?,
    );
    let between = rule(Tableau, Tableau)?;
    let known = zone.capacity.is_none()
        && zone.fixed_suit.is_none()
        && zone.empty_override.is_none()
        && zone.onto_override.is_none()
        && zone.blocked_by.is_empty()
        && !spec
            .rules
            .iter()
            .any(|rule| rule.to == Cell && rule.from != Tableau)
        && (into.max_run, into.run) == (between.max_run, between.run)
        && (into.onto.rank, into.empty) == (RankStep::Never, EmptyAccepts::Any)
        && (back.max_run, back.run) == (MaxRun::WholeRun, between.run)
        // No run in the columns also goes up in suit, so only a single card goes home.
        && (home.max_run, home.run) == (MaxRun::WholeRun, home.onto)
        && home.onto.suit == SuitRule::Same
        && between.run.colour == ColourRule::Alternating;
    known.then(|| {
        "The pocket opens when the stock has run out. It holds one card or one ordered run from a \
         column. A run leaves the pocket whole, and only a single card can go from there to a \
         foundation."
            .into()
    })
}

/// Whether and where cards may go from the foundations.
fn leaving_home(spec: &GameSpec) -> Option<String> {
    let mut to = Vec::new();
    for rule in spec.rules.iter().filter(|rule| rule.from == Foundation) {
        match rule.to {
            Tableau if rule.onto.rank == RankStep::Never => to.insert(0, "to an empty column"),
            Tableau => to.insert(0, "back to a column where it fits"),
            Foundation
                if spec.zones.iter().any(|zone| zone.role == Foundation)
                    && spec.zones.iter().all(|zone| {
                        zone.role != Foundation
                            || zone
                                .onto_override
                                .is_some_and(|onto| onto.suit == SuitRule::Any)
                    }) =>
            {
                to.push("to another foundation where it fits");
            }
            Foundation => to.push("to another foundation of its suit"),
            Cell if spec.zones_of(Cell).len() > 1 => to.push("to an empty cell"),
            Cell => to.push("to the cell"),
            Reserve => to.push("to the reserve"),
            _ => return None,
        }
    }
    let mut covers = spec
        .zones
        .iter()
        .filter(|zone| zone.role == Foundation)
        .map(|zone| zone.blocked_by.as_slice());
    let cover = covers.next().unwrap_or_default();
    if covers.any(|other| other != cover) {
        return None;
    }
    match cover {
        [] => {}
        [stock] if spec.zones[stock.index()].role == Stock && !to.is_empty() => {
            return Some(format!(
                "Once the stock has run out, the top card of a foundation can go {}.",
                list(&to, "or")
            ));
        }
        _ => return None,
    }
    Some(if to.is_empty() {
        "Cards stay on the foundations.".into()
    } else {
        format!("The top card of a foundation can go {}.", list(&to, "or"))
    })
}

fn stock(spec: &GameSpec) -> Option<String> {
    if spec.gather.is_some() {
        return None;
    }
    if let Some(turn) = spec.rotations {
        let supply = match spec.refill {
            Some(refill) if refill.from == Stock => "The stock only fills empty columns.",
            _ => "There is no stock.",
        };
        let moves = match turn.moves {
            Turned::BottomToTop => "the bottom card of every column moves to its top",
            Turned::TopToBottom => "the top card of every column moves to its bottom",
        };
        return Some(format!(
            "{supply} {}, whenever you like, you can turn the columns (D): {moves}, and the other \
             cards keep their order.",
            match turn.times {
                1 => "Once".to_owned(),
                2 => "Twice".to_owned(),
                times => format!("{} times", capital(&number(times.into()))),
            }
        ));
    }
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
        let waste = &spec.zones[spec.first_of(Waste)?.index()];
        match waste.capacity {
            None => {}
            Some(1) if policy.draw == 1 => {
                text.push_str(" The waste holds one card: play it before you turn the next.");
            }
            Some(_) => return None,
        }
        // Games that build say in their moves how empty columns fill up.
        if let Some(refill) = spec.refill.filter(|_| spec.pair.is_some()) {
            if (refill.from, refill.to, refill.fallback, refill.count) != (Stock, Tableau, None, 1)
            {
                return None;
            }
            text.push_str(" The stock also fills every gap on the table at once.");
        }
        // In Golf the waste is where cards go, and none leave it.
        if waste.capacity == Some(1) {
            // Said above.
        } else if spec.rules.iter().any(|rule| rule.from == Waste) {
            text.push_str(" Only its top card can be played.");
        } else if spec.pair.is_some() && policy.draw > 1 {
            text.push_str(" Only its top card can be paired.");
        }
        text.push(' ');
        match policy.redeals {
            Redeals::OneFewerEachPass => {
                let _ = write!(
                    text,
                    "Each time the stock runs out, turn the waste over and draw one card fewer at \
                     a time: {}. After that there is no redeal.",
                    (1..policy.draw)
                        .rev()
                        .map(|draw| number(draw.into()).to_string())
                        .collect::<Vec<_>>()
                        .join(", then ")
                );
            }
            Redeals::OneMoreEachPass => return None,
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
    if let Some(gaps) = filling_gaps(spec) {
        return Some(gaps);
    }
    if let Some(row) = spec.deal_row.filter(|row| row.per_pile > 1) {
        return several_each(spec, row);
    }
    let row = spec.deal_row?;
    if let Some(refill) = spec.refill {
        let plain = (refill.from, refill.to, refill.fallback) == (Stock, Tableau, None)
            && (row.to, row.width, row.require_no_empty)
                == (Tableau, DealRowWidth::AllowFinalPartial, false);
        return plain.then(|| {
            "Deal one open card onto each column. The stock also fills empty columns, so the last \
             row may be short. There is no redeal."
                .into()
        });
    }
    let targets = spec.zones_of(row.to).len();
    let cards = opening(spec)?.zone(spec.first_of(Stock)?).len();
    let mut text = match (row.to, row.width) {
        (Tableau, DealRowWidth::OccupiedOnly) => {
            return Some(
                "Deal one open card onto each column that holds a card, until the stock runs out. \
                 There is no redeal."
                    .into(),
            )
        }
        (Tableau, DealRowWidth::FirstOnly) => {
            return Some(
                "Deal one open card at a time, always onto the first column. There is no redeal."
                    .into(),
            )
        }
        (Tableau, DealRowWidth::SkipKingRuns(link))
            if (link.rank, link.colour, link.suit)
                == (RankStep::Descending, ColourRule::Alternating, SuitRule::Any) =>
        {
            return Some(
                "Deal one open card onto each column, empty ones too, until the stock runs out. A \
                 column that ends in a run in alternating colours from a King down gets no card. \
                 There is no redeal."
                    .into(),
            )
        }
        (
            _,
            DealRowWidth::DivertFinalPartial { .. }
            | DealRowWidth::OccupiedOnly
            | DealRowWidth::FirstOnly
            | DealRowWidth::OneFewerEachPass
            | DealRowWidth::LastRowTo(_)
            | DealRowWidth::DropsOnto(_)
            | DealRowWidth::RankSentHome(_)
            | DealRowWidth::NextAtRank(_)
            | DealRowWidth::UnderItsRank
            | DealRowWidth::EmptyFirst
            | DealRowWidth::GapsThenRow(_)
            | DealRowWidth::BetweenReserves
            | DealRowWidth::LastOneOpen
            | DealRowWidth::SkipKingRuns(_),
        ) => return None,
        (Tableau, _) if row.require_no_empty => {
            "Deal one open card onto each column. Every column must hold a card first.".to_owned()
        }
        (Tableau, _) => "Deal one open card onto each column, empty ones too.".to_owned(),
        (Waste, _) => format!(
            "Deal one open card onto each of the {} wastes. Only their top cards can be {}.",
            number(targets),
            if spec.pair.is_some() {
                "paired"
            } else {
                "played"
            }
        ),
        _ => return None,
    };
    let (rows, rest) = (cards / targets, cards % targets);
    if rows == 0 {
        // One deal that does not reach every pile.
        let must = if row.require_no_empty {
            " Every column must hold a card first."
        } else {
            ""
        };
        return (row.to == Tableau).then(|| {
            format!(
                "Deal the last {} cards, open, onto the first {} columns, once.{must}",
                number(rest),
                number(rest)
            )
        });
    }
    let plural = if rows == 1 { "" } else { "s" };
    let _ = write!(text, " There are {} row{plural}", number(rows));
    if rest > 0 {
        let _ = write!(text, " and a last one of {}", number(rest));
    }
    match row.redeals {
        0 => text.push_str(", and no redeal."),
        times => {
            let times = match times {
                1 => "once".to_owned(),
                2 => "twice".to_owned(),
                times => format!("{} times", number(times.into())),
            };
            let _ = write!(
                text,
                " the first time through. When the stock is empty, the wastes can be turned over \
                 {times}: the first one is dealt again first."
            );
        }
    }
    if rows == 1 {
        text = text.replace(" There are one", " There is one");
    }
    Some(text)
}

/// A stock that deals several cards to each pile in turn.
fn several_each(spec: &GameSpec, row: DealRowRule) -> Option<String> {
    let each = usize::from(row.per_pile);
    let deal = each * spec.zones_of(row.to).len();
    let cards = opening(spec)?.zone(spec.first_of(Stock)?).len();
    let what = match row.to {
        Tableau => "column",
        Reserve => "reserve",
        Waste if spec.pair.is_none() => "waste",
        _ => return None,
    };
    let short = !cards.is_multiple_of(deal);
    if spec.gather.is_some() || row.require_no_empty || (short && row.to != Waste) {
        return None;
    }
    if row.to == Waste {
        let last = if short {
            " The last deal is a short one."
        } else {
            ""
        };
        return Some(format!(
            "Deal {} open cards at a time onto each of the {} wastes. Only their top cards can be \
             played.{last} There is no redeal.",
            number(each),
            number(spec.zones_of(Waste).len())
        ));
    }
    let lasts = match cards / deal {
        1 => "once".to_owned(),
        deals => format!("for {} such deals", number(deals)),
    };
    Some(format!(
        "Deal {} open cards onto each {what}, one {what} after the other. The stock lasts {lasts}, \
         and there is no redeal.",
        number(each)
    ))
}

/// A stock that is never drawn by hand and only fills the gaps on the table.
fn filling_gaps(spec: &GameSpec) -> Option<String> {
    let by_hand = spec.stock.is_some() || spec.deal_row.is_some();
    let single = spec
        .zones
        .iter()
        .filter(|zone| zone.role == Tableau)
        .all(|zone| zone.capacity == Some(1));
    if by_hand {
        return None;
    }
    if spec.pair.is_none() {
        if let Some(refill) = spec.refill.filter(|refill| refill.to == Waste) {
            let waste = &spec.zones[spec.first_of(Waste)?.index()];
            let plain = (refill.from, refill.fallback, refill.count) == (Stock, None, 1);
            return (plain && waste.capacity == Some(1)).then(|| {
                "The next card turns up on the waste as soon as you have played the last one. \
                 There is no redeal."
                    .into()
            });
        }
        let refill = spec
            .refill
            .filter(|refill| (refill.from, refill.to) == (Stock, Tableau))?;
        return Some(match refill.count {
            1 => "The stock is never dealt by hand. It only fills empty columns.".into(),
            count => format!(
                "The stock is never dealt by hand. It only fills empty columns, {} cards at a time.",
                number(count.into())
            ),
        });
    }
    match (spec.refill, spec.compaction) {
        (Some(refill), None)
            if refill.count == 1
                && (refill.from, refill.to, refill.fallback) == (Stock, Tableau, None) =>
        {
            let gap = if single { "gap" } else { "empty column" };
            Some(format!(
                "The stock fills every {gap} at once and is never drawn by hand. When it runs \
                 out, {gap}s stay empty."
            ))
        }
        (Some(refill), None)
            if (refill.from, refill.to, refill.fallback, refill.count)
                == (Stock, Reserve, None, 1) =>
        {
            Some(
                "The stock fills every gap in the reserve at once and is never drawn by hand. \
                 When it runs out, gaps stay empty."
                    .into(),
            )
        }
        (None, Some(rule)) if rule.to == Tableau && rule.order == CompactionOrder::CloseUp => Some(match rule.trigger {
            CompactionTrigger::AfterRemoval => {
                "After each removal the cards left slide forward in reading order, and the stock \
                 fills the end of the grid. It is never drawn by hand."
                    .into()
            }
            CompactionTrigger::ManualFill => {
                "Use Fill (the stock slot or D) whenever there are gaps: the cards left slide \
                 forward in reading order, and the stock fills the end of the grid."
                    .into()
            }
        }),
        _ => None,
    }
}

fn opening(spec: &GameSpec) -> Option<RuleGame> {
    RuleGame::new(std::sync::Arc::new(spec.clone()), 0).ok()
}

/// How many cards are in play.
fn cards(spec: &GameSpec) -> Option<usize> {
    let game = opening(spec)?;
    let zones = 0..spec.zones.len();
    Some(
        zones
            .map(|index| game.zone(ZoneId(index as u16)).len())
            .sum(),
    )
}

fn hides_cards(spec: &GameSpec) -> Option<bool> {
    let game = opening(spec)?;
    Some(
        spec.flip_exposed
            && spec
                .zones_of(Tableau)
                .into_iter()
                .chain(spec.zones_of(Pyramid))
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

const NAMES: [&str; 13] = [
    "Ace", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Jack", "Queen",
    "King",
];

fn name(rank: Rank) -> &'static str {
    NAMES[usize::from(rank.value()) - 1]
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
        let text = complete(RuleText::FROM_SPEC, &klondike(), Family::Klondike).unwrap();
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
        let text = complete(written, &klondike(), Family::Klondike).unwrap();
        assert_eq!(text.stock, "By hand.");
        assert!(!text.moves.is_empty());
    }

    #[test]
    fn a_rule_without_a_sentence_gives_no_text() {
        let told = |change: fn(&mut GameSpec)| {
            let mut spec = klondike();
            change(&mut spec);
            complete(RuleText::FROM_SPEC, &spec, Family::Klondike).is_some()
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

    #[test]
    fn cells_that_keep_to_a_suit_say_so() {
        let game = registry::lookup_str("four-colours").unwrap();
        assert!(game
            .metadata()
            .rules
            .moves
            .iter()
            .any(|line| line.contains("one card of its own suit")));
    }

    #[test]
    fn a_deal_that_never_fills_a_row_names_the_columns_it_reaches() {
        let game = registry::lookup_str("chinese-solitaire").unwrap();
        assert_eq!(
            game.metadata().rules.stock,
            "Deal the last three cards, open, onto the first three columns, once."
        );
    }

    #[test]
    fn each_kind_of_game_reads_as_its_rules_say() {
        let rules = |id| registry::lookup_str(id).unwrap().metadata().rules;
        // Three of the four suits are in play, so there are twelve runs.
        assert_eq!(
            rules("chinese-spider").objective,
            "Complete twelve runs from King down to Ace, each in a single suit."
        );
        assert_eq!(rules("spider-1suit").moves[0], "Build columns down.");
        assert_eq!(
            rules("golf-non-wrapping").moves,
            [
                "Play the top card of a column on the waste if it is one rank higher or lower, \
                 whatever the suit.",
                "King and Ace are not neighbours.",
                "Cards never move between columns, and empty columns stay empty.",
            ]
        );
        assert_eq!(
            rules("thirteens").moves,
            [
                "Remove two cards whose ranks add up to 13. Ace counts as 1, Jack as 11 and Queen \
                 as 12.",
                "Remove a King by itself.",
            ]
        );
        assert!(rules("black-hole").moves[0].contains("top card of a fan"));
    }

    #[test]
    fn a_waste_for_one_card_says_that_it_must_be_played_first() {
        let game = registry::lookup_str("calculation").unwrap();
        assert!(game
            .metadata()
            .rules
            .stock
            .contains("play it before you turn the next"));
    }

    #[test]
    fn deals_and_refills_of_several_cards_say_how_many() {
        let rules = |id| registry::lookup_str(id).unwrap().metadata().rules;
        assert_eq!(
            rules("cicely").stock,
            "Deal four open cards onto each column, one column after the other. The stock lasts \
             for two such deals, and there is no redeal."
        );
        assert_eq!(
            rules("chelicera").stock,
            "The stock is never dealt by hand. It only fills empty columns, three cards at a time."
        );
        assert!(rules("tournament").moves[1].contains("the next four cards"));
        // The hand-written text tells how the columns are gathered.
        assert!(rules("seven-by-seven").stock.contains("deal them again"));
    }

    #[test]
    fn games_with_a_chosen_first_card_say_how_to_start() {
        let moves = |id: &str| registry::lookup_str(id).unwrap().metadata().rules.moves;
        // Built in suit instead of in alternating colours.
        let queen = moves("queen-of-italy--bs");
        assert!(queen[1].starts_with("Start by playing the top card of a column"));
        assert!(queen.iter().any(|line| line.contains("Later on, any card")));
        assert!(moves("terrace--bs")[1].starts_with("Start by playing"));
    }

    #[test]
    fn groups_say_what_leaves_together_and_alone() {
        let moves = |id: &str| registry::lookup_str(id).unwrap().metadata().rules.moves;
        assert!(
            moves("suit-elevens")[0].starts_with("Select two cards of one suit from Ace to Ten")
        );
        assert!(moves("suit-elevens")[1].contains("of one suit"));
        assert!(moves("nines").contains(&"A Nine leaves by itself."));
        assert!(moves("eighteens")[0].contains("one Jack, Queen or King"));
        assert!(moves("tens")[1].starts_with("Four Tens, four Jacks"));
        assert!(moves("block-ten")[0].ends_with("Tens are never removed."));
        assert!(!moves("tens-out")[0].contains("never"));
    }
}
