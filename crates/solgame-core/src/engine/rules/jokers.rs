//! What a joker stands for: in a column, any card that fits on the one below it.
//!
//! A joker never has a fixed meaning. The cards it can be follow from where it
//! lies, and a card fits on it if it fits on one of them. On a card that nothing
//! fits on, on a hidden card and at the foot of a column it can be any card.

use super::super::spec::Link;
use super::CardState;
use crate::{Card, Rank, Suit};

/// A set of ordinary cards, one bit each.
type Cards = u64;
const EVERY_CARD: Cards = (1 << 52) - 1;

fn bit(card: Card) -> Cards {
    1 << (card.suit as u32 * 13 + u32::from(card.rank.value()) - 1)
}

/// The cards of a set.
fn members(mut set: Cards) -> impl Iterator<Item = Card> {
    std::iter::from_fn(move || {
        let index = (set != 0).then(|| set.trailing_zeros() as usize)?;
        set &= set - 1;
        Some(Card {
            suit: Suit::ALL[index / 13],
            rank: Rank::ALL[index % 13],
        })
    })
}

/// What `card` can be by itself.
fn alone(card: Card) -> Cards {
    if card.is_joker() {
        EVERY_CARD
    } else {
        bit(card)
    }
}

/// What `card` can be when it follows a card out of `below`; nothing if it does not fit.
fn following(below: Cards, card: Card, link: Link) -> Cards {
    members(alone(card))
        .filter(|&upper| members(below).any(|lower| link.holds(upper, lower)))
        .fold(0, |set, upper| set | bit(upper))
}

/// What the top card of a pile can be.
fn top_of(pile: &[CardState], link: Link) -> Cards {
    let jokers = pile
        .iter()
        .rev()
        .take_while(|state| state.face_up && state.card.is_joker())
        .count();
    let below = pile[..pile.len() - jokers].last();
    let mut top = below
        .filter(|state| state.face_up)
        .map(|state| alone(state.card));
    for state in &pile[pile.len() - jokers..] {
        top = Some(match top.map(|below| following(below, state.card, link)) {
            None | Some(0) => EVERY_CARD,
            Some(set) => set,
        });
    }
    top.unwrap_or(0)
}

/// Whether these cards form one run by `link`, whatever the first joker is.
pub(super) fn linked(run: &[CardState], link: Link) -> bool {
    let Some((first, rest)) = run.split_first() else {
        return true;
    };
    rest.iter().fold(alone(first.card), |set, next| {
        following(set, next.card, link)
    }) != 0
}

/// Whether `card` can go on `pile`.
pub(super) fn fits(pile: &[CardState], card: Card, onto: Link) -> bool {
    following(top_of(pile, onto), card, onto) != 0
}

/// Whether `run` can go on `pile`: its first card by `onto` and the others by `link`.
/// A joker in front must be one and the same card for both.
pub(super) fn lands(pile: &[CardState], run: &[CardState], onto: Link, link: Link) -> bool {
    let Some((first, rest)) = run.split_first() else {
        return false;
    };
    let first = following(top_of(pile, onto), first.card, onto);
    rest.iter()
        .fold(first, |set, next| following(set, next.card, link))
        != 0
}

#[cfg(test)]
mod tests {
    use crate::engine::{assist, registry, Action, CardState, Game as _, RuleGame, ZoneRole};
    use crate::{Card, Rank, Suit};
    use ZoneRole::{Foundation, Tableau};

    fn joker(suit: Suit) -> Card {
        let rank = Rank::Joker;
        Card { suit, rank }
    }

    /// A game with these columns, these ranks home per suit and the rest in the last column.
    fn table(id: &str, homes: [usize; 4], columns: &[&[Card]], buried: &[Card]) -> RuleGame {
        let mut game = registry::lookup_str(id).unwrap().start(0).unwrap();
        let dealt: Vec<_> = game
            .state
            .zones
            .iter_mut()
            .flat_map(|pile| pile.drain(..))
            .collect();
        let open = |&card: &Card| CardState {
            face_up: true,
            ..*dealt.iter().find(|state| state.card == card).unwrap()
        };
        for (home, zone) in game.spec.zones_of(Foundation).into_iter().enumerate() {
            let suit = game.spec.zones[zone.index()].fixed_suit;
            let suit = suit.unwrap_or(Suit::ALL[home]);
            let cards = Rank::ALL[..homes[suit as usize]].iter();
            game.state.zones[zone.index()] =
                cards.map(|&rank| open(&Card { suit, rank })).collect();
        }
        let zones = game.spec.zones_of(Tableau);
        for (zone, cards) in zones.iter().zip(columns) {
            game.state.zones[zone.index()] = cards.iter().map(open).collect();
        }
        game.state.zones[zones.last().unwrap().index()] = buried.iter().map(open).collect();
        game
    }

    fn card(rank: Rank, suit: Suit) -> Card {
        Card { suit, rank }
    }

    #[test]
    fn the_place_for_jokers_holds_no_card_back() {
        let three = card(Rank::Three, Suit::Hearts);
        let buried = [
            card(Rank::Two, Suit::Diamonds),
            card(Rank::King, Suit::Spades),
        ];
        let homes = Suit::ALL.map(|suit| if suit == Suit::Diamonds { 1 } else { 2 });
        for id in ["freecell", "joker-freecell"] {
            let game = table(id, homes, &[&[three]], &buried);
            let action = assist::safe_foundation_action(&game);
            assert!(action.is_some(), "{id}");
        }
    }

    #[test]
    fn a_run_with_a_joker_moves_over_empty_columns() {
        let run = [
            card(Rank::Eight, Suit::Spades),
            joker(Suit::Hearts),
            card(Rank::Six, Suit::Spades),
        ];
        let nine = [card(Rank::Nine, Suit::Hearts)];
        let game = table("joker-klondike--ea-ms", [0; 4], &[&run, &nine], &[]);
        let columns = game.spec.zones_of(Tableau);
        let mut after = game.clone();
        after
            .apply(Action::CompoundMove {
                from: columns[0],
                count: 3,
                to: columns[1],
            })
            .unwrap();
        assert_eq!(after.zone(columns[1]).len(), 4);
    }

    /// It may still be named when there is nothing else to do.
    #[test]
    fn hints_do_not_carry_a_joker_to_and_fro_before_the_stock_is_used() {
        for id in ["joker-klondike", "joker-scorpion"] {
            for seed in 0..60 {
                let mut game = registry::lookup_str(id).unwrap().start(seed).unwrap();
                let mut seen = Vec::new();
                for _ in 0..200 {
                    let actions = assist::hints(&game);
                    let stock = |action: &Action| matches!(action, Action::Draw | Action::DealRow);
                    let Some(&action) = actions.first() else {
                        break;
                    };
                    let led_by_joker = match action {
                        Action::Move { from, count, .. } => {
                            let pile = game.zone(from);
                            pile[pile.len() - usize::from(count)].card.is_joker()
                        }
                        _ => false,
                    };
                    seen.push(game.state.zones.clone());
                    game.apply(action).unwrap();
                    let again = seen.contains(&game.state.zones);
                    let waiting = actions.iter().any(stock);
                    assert!(!(led_by_joker && again && waiting), "{id} {seed}");
                }
            }
        }
    }
}
