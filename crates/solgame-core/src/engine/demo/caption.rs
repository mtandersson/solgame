//! Says which rule a move of the demo uses.
use crate::{
    engine::{
        Action, ColourRule, Course, EmptyAccepts, GapFit, Link, PairMatch, RankStep, RuleGame,
        SingleRemoval, SuitRule, WinRule, ZoneId, ZoneRole,
    },
    Card, Suit,
};

/// One or two short sentences on `action`, which is about to be played.
pub fn caption(game: &RuleGame, action: Action) -> String {
    let spec = game.spec();
    let top = |zone: ZoneId| {
        let card = game.zone(zone).last().filter(|card| card.face_up);
        card.map_or_else(|| "the card".to_owned(), |card| the(card.card))
    };
    match action {
        Action::Move { from, count, to } | Action::CompoundMove { from, count, to } => {
            placed(game, from, usize::from(count), to)
        }
        Action::ExtractBuried { from, index, to } if from == to => format!(
            "Once in the game, a covered card may come to the top of its fan: {}.",
            the(game.zone(from)[usize::from(index)].card)
        ),
        Action::ExtractBuried { from, index, to } => {
            let card = game.zone(from)[usize::from(index)].card;
            let text = if spec.loose_reserves {
                format!("Every open card of a reserve may be played: {}", the(card))
            } else if spec.course == Some(Course::BothEnds) {
                format!(
                    "The first card of a column may be played too: {}",
                    the(card)
                )
            } else if spec.open_pack_row() {
                format!("Every card of the open pack may be played: {}", the(card))
            } else {
                format!(
                    "Once in the game, a covered card may be played: {}",
                    the(card)
                )
            };
            match game.zone(to).last() {
                Some(target) => format!("{text} goes on {}.", the(target.card)),
                None => format!("{text}."),
            }
        }
        Action::Draw => {
            let open = game.open_card().and_then(|cell| game.zone(cell).last());
            if let Some(next) = open.map(|open| open.card) {
                return format!(
                    "{} goes on the waste, and the next card turns up.",
                    the(next)
                );
            }
            let stock = spec.first_of(ZoneRole::Stock);
            if stock.is_some_and(|zone| game.zone(zone).is_empty()) {
                return "The stock is empty, so the waste is turned over to be used again.".into();
            }
            match game.cards_per_draw() {
                count if count > 1 => {
                    format!("Turn {count} cards from the stock. Only the top one can be played.")
                }
                _ => "Turn a card from the stock.".into(),
            }
        }
        Action::DealRow if game.turns_wastes_next() => {
            "The stock is empty, so the wastes are turned over to be used again.".into()
        }
        Action::DealRow => {
            let to = spec.deal_row.map(|row| row.to);
            format!(
                "Deal new cards from the stock to {}.",
                match to {
                    Some(ZoneRole::Tableau) => "the columns",
                    Some(ZoneRole::Waste) => "the wastes",
                    Some(ZoneRole::Reserve) => "the reserve",
                    _ => "the table",
                }
            )
        }
        Action::TurnUp(zone) => turned(game, zone),
        Action::TurnLastReserve(zone) if spec.zones[zone.index()].role == ZoneRole::Tableau => {
            "Turn up the hidden card at the end of the column.".into()
        }
        Action::TurnLastReserve(_) => "Turn the last card of the reserve.".into(),
        Action::Fill => "Close the gaps and fill the table up from the stock.".into(),
        Action::Redeal if spec.gather.as_ref().is_some_and(|rule| rule.shuffled) => {
            "The cards on the table are gathered, shuffled and dealt again.".into()
        }
        Action::Redeal if spec.gather.is_some() => {
            "The cards on the table are gathered and dealt again.".into()
        }
        Action::Redeal if spec.turns_down() => {
            "Nothing more can be done here, so every top card goes to the bottom.".into()
        }
        Action::Redeal if spec.rotations.is_some() => {
            "Nothing more can be done here, so every bottom card comes to the top.".into()
        }
        Action::Redeal => {
            "Nothing more can be done here, so the loose cards are dealt again.".into()
        }
        Action::Remove(zone) => {
            let single = spec.pair.as_ref().map(|pair| pair.single);
            let card = top(zone);
            match single {
                Some(SingleRemoval::Dominated { .. }) => {
                    let card = capital(&card);
                    format!("{card} can go, because a higher card of its suit is open.")
                }
                _ => format!("{} can be removed on its own.", capital(&card)),
            }
        }
        Action::Pair(a, b) => {
            let why = match spec.pair.as_ref().map(|pair| pair.matching) {
                Some(PairMatch::Sum(total)) => format!("two cards that add up to {total}"),
                Some(PairMatch::EitherSum(low, high)) => {
                    format!("two cards that add up to {low} or {high}")
                }
                Some(PairMatch::SumOrHighPair { sum: total, .. }) => {
                    format!("two cards that add up to {total}, or two equal high cards")
                }
                Some(PairMatch::ElevenOrCourt) => {
                    "two cards that add up to 11, two Jacks, or a Queen and a King".into()
                }
                Some(PairMatch::EqualRank) => "two cards of the same rank".into(),
                Some(PairMatch::RankOrSuit) => "two cards of the same rank or suit".into(),
                Some(PairMatch::Near) => "two cards of the same or the next rank".into(),
                Some(PairMatch::Next { .. }) => "two cards of neighbouring ranks".into(),
                Some(PairMatch::SameSuit | PairMatch::SameSuitNonAce) => {
                    "two cards of one suit".into()
                }
                _ => "two cards that match".into(),
            };
            if matches!(
                spec.pair.as_ref().map(|pair| pair.matching),
                Some(PairMatch::Stretch(_))
            ) {
                let count = game.removed_by(action).len();
                return if count == 2 {
                    format!("Remove {} and {}.", top(a), top(b))
                } else {
                    format!("Remove the {count} cards from {} to {}.", top(a), top(b))
                };
            }
            format!("Remove {why}: {} and {}.", top(a), top(b))
        }
        Action::RemoveGroup(_) => match spec.group_rule() {
            Some(rule) => format!(
                "Remove cards that add up to {}, or a special group.",
                rule.total
            ),
            None => "Remove a group of cards that match.".into(),
        },
    }
}

fn turned(game: &RuleGame, zone: ZoneId) -> String {
    let card = game.zone(zone)[0].card;
    match game.turned_up()[..] {
        [(_, open)] if open == card => {
            format!("This is {} again. The pair leaves.", the(card))
        }
        [(_, open)] if game.is_pair(open, card) => {
            format!(
                "{} goes with {}. The pair leaves.",
                capital(&the(card)),
                the(open)
            )
        }
        [_] => "These two do not match, so both will be turned down again.".into(),
        [] => "Turn up a card and look at it.".into(),
        _ => "The two open cards are turned down, and a new one is turned up.".into(),
    }
}

fn placed(game: &RuleGame, from: ZoneId, count: usize, to: ZoneId) -> String {
    let spec = game.spec();
    let role = |zone: ZoneId| spec.zones[zone.index()].role;
    if spec.clock.is_some() {
        return "The turned card goes under the pile of its rank, and that pile is next.".into();
    }
    let pile = game.zone(from);
    let run = &pile[pile.len().saturating_sub(count)..];
    let (Some(first), Some(last)) = (run.first(), run.last()) else {
        return String::new();
    };
    if let WinRule::SuitedGapRows(grid) = spec.win {
        let card = capital(&the(first.card));
        let place = match grid.fit {
            GapFit::After => "next to the card before it in its suit",
            GapFit::AfterOrBefore => "beside its neighbour in the suit",
            GapFit::AfterAnySuit => "next to a card one rank lower",
            GapFit::Higher => "next to a lower card of its suit",
        };
        return format!("{card} fills the gap, {place}.");
    }
    if spec.reach.is_some() {
        if let Some(target) = game.zone(to).last() {
            let [card, target] = [last.card, target.card].map(the);
            let link = spec.rules.first().map(|rule| rule.onto.rank);
            let why = match link {
                Some(RankStep::SameRankOrSuit) => " They have the same rank or suit.",
                _ => "",
            };
            return format!("{} can go on {target}.{why}", capital(&card));
        }
    }
    let what = if count == 1 {
        the(first.card)
    } else {
        format!("the run from {} to {}", the(first.card), the(last.card))
    };
    if u8::try_from(count).is_ok_and(|count| game.changes_places(from, count, to)) {
        if let Some(other) = game.zone(to).first() {
            let [one, other] = [first.card, other.card].map(the);
            return format!("{} and {other} change places.", capital(&one));
        }
    }
    let mut text = match (role(to), game.zone(to).last()) {
        (ZoneRole::Cell, _) if spec.zones[to.index()].opens_after.is_some() => {
            return format!("Put {what} aside in the pocket.")
        }
        (ZoneRole::Cell, _) => return format!("Put {what} aside in a cell for now."),
        (ZoneRole::Foundation, None) => format!("{} starts a foundation.", capital(&what)),
        (ZoneRole::Reserve, _) => return format!("Put {what} aside in the reserve."),
        (ZoneRole::Discard, _) if first.card.is_joker() => {
            "The joker is not needed any more, so it is set aside.".into()
        }
        (_, None) => format!("{}{} goes there.", empty(game, to), capital(&what)),
        (place, Some(target)) => {
            let piles = match place {
                ZoneRole::Foundation => "Foundations",
                ZoneRole::Waste => "The waste",
                _ => "Columns",
            };
            let link = spec.zones[to.index()].onto_override.or_else(|| {
                let mut rules = spec.rules.iter();
                rules
                    .find(|rule| (rule.from, rule.to) == (role(from), place))
                    .map(|rule| rule.onto)
            });
            let home = &spec.zones[to.index()];
            let grouped = home.rank_groups.is_some() || home.ranks.is_some();
            let how = link.filter(|_| !grouped).and_then(building);
            let how = how.map_or_else(String::new, |how| {
                let verb = if place == ZoneRole::Waste {
                    "builds"
                } else {
                    "build"
                };
                format!("{piles} {verb} {how}. ")
            });
            format!("{how}{} goes on {}.", capital(&what), the(target.card))
        }
    };
    let uncovers = pile.len() > count && !pile[pile.len() - count - 1].face_up;
    if uncovers && spec.flip_exposed {
        text.push_str(" That turns up a new card.");
    }
    text
}

/// What an empty pile takes, if that is worth saying.
fn empty(game: &RuleGame, to: ZoneId) -> String {
    let spec = game.spec();
    let place = &spec.zones[to.index()];
    let mut rules = spec.rules.iter().filter(|rule| rule.to == place.role);
    let any = place.empty_override.or(rules.next().map(|rule| rule.empty));
    match (place.role, game.vacancy(to)) {
        (ZoneRole::Tableau, Some(vacancy)) => match vacancy.rank {
            Some(rank) => {
                let kind = name(rank.value());
                let other = match vacancy.or {
                    Some(other) => format!(" and {}s", name(other.value())),
                    None if spec.jokers > 0 => " and jokers".into(),
                    None => String::new(),
                };
                format!("An empty column takes only {kind}s{other}. ")
            }
            None if any == Some(EmptyAccepts::Any) => "An empty column takes any card. ".into(),
            None => "The column is empty. ".into(),
        },
        _ => "The pile is empty. ".into(),
    }
}

/// How a pile is built: "down in alternating colours".
fn building(link: Link) -> Option<String> {
    let direction = match link.rank {
        RankStep::Descending
        | RankStep::DescendingShort
        | RankStep::DescendingWrap
        | RankStep::DescendingAceHigh => "down",
        RankStep::Ascending | RankStep::AscendingShort | RankStep::AscendingWrap => "up",
        RankStep::Adjacent | RankStep::AdjacentWrap | RankStep::AdjacentWithoutQueens => {
            "up or down"
        }
        RankStep::UpInSuitOrDownInColour => {
            return Some("up in one suit, down in one colour, or with the same rank".into())
        }
        RankStep::DescendingByTwo
        | RankStep::DescendingByTwoAcesApart
        | RankStep::DescendingByTwoWrap => "down two ranks at a time",
        RankStep::MakesFourteen => return Some("to make fourteen".into()),
        RankStep::AscendingByThree => "up three ranks at a time",
        RankStep::Advance(step) => {
            let step = step.value();
            return Some(match step {
                1 => "up by one".into(),
                _ => format!("up by {step} at a time"),
            });
        }
        RankStep::Retreat(step) => {
            let step = step.value();
            return Some(match step {
                1 => "down by one".into(),
                _ => format!("down by {step} at a time"),
            });
        }
        RankStep::DescendingRoundFrom(_) => "down",
        RankStep::Lower => "down with any gaps",
        RankStep::Equal => return Some("with cards of the same rank".into()),
        RankStep::SuitedOrEqual => {
            return Some("down in one suit or with cards of the same rank".into())
        }
        RankStep::EqualOrDescending => "down or with the same rank",
        RankStep::DescendingBySuit => return Some("down in steps that depend on the suit".into()),
        RankStep::AscendingSuitAfterSuit => return Some("up, one suit after the other".into()),
        RankStep::SameRankOrSuit | RankStep::Any | RankStep::Never => return None,
    };
    let cards = match (link.colour, link.suit) {
        (_, SuitRule::Same) => " in one suit",
        (_, SuitRule::Next) => " from suit to suit in a fixed order",
        (_, SuitRule::Different) => " in different suits",
        (ColourRule::Alternating, _) => " in alternating colours",
        (ColourRule::Same, _) => " in one colour",
        (ColourRule::Any, SuitRule::Any) => ", whatever the suits",
    };
    Some(format!("{direction}{cards}"))
}

fn the(card: Card) -> String {
    if card.is_joker() {
        return "the joker".into();
    }
    let suit = match card.suit {
        Suit::Clubs => "clubs",
        Suit::Diamonds => "diamonds",
        Suit::Hearts => "hearts",
        Suit::Spades => "spades",
    };
    format!("the {} of {suit}", name(card.rank.value()))
}

fn name(rank: u8) -> &'static str {
    [
        "ace", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "jack",
        "queen", "king",
    ][usize::from(rank) - 1]
}

fn capital(text: &str) -> String {
    let (first, rest) = text.split_at(text.len().min(1));
    first.to_uppercase() + rest
}
