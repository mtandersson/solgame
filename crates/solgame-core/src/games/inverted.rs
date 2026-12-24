//! Turns a game around: what went from King to Ace goes from Ace to King, and back.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Rank;

/// The rules of `source` with every direction turned around. Foundations go down
/// from the King, columns go up, and what took only a King takes only an Ace.
/// The deal stays as it is, and cards on the foundations stay there.
pub(crate) fn inverted(source: Arc<GameSpec>, identity: BuiltinIdentity) -> GameSpec {
    let mut spec = Arc::unwrap_or_clone(source);
    spec.id = GameId::new(identity.key);
    spec.title = identity.title.into();
    spec.rules_revision = 1;
    spec.rules.retain(|rule| rule.from != ZoneRole::Foundation);
    for rule in &mut spec.rules {
        turn(&mut rule.run);
        turn(&mut rule.onto);
        turn_empty(&mut rule.empty);
    }
    for zone in &mut spec.zones {
        zone.onto_override.iter_mut().for_each(turn);
        zone.empty_override.iter_mut().for_each(turn_empty);
    }
    if let Some(collect) = &mut spec.collect {
        turn(&mut collect.link);
    }
    spec
}

fn turn(link: &mut Link) {
    link.rank = match link.rank {
        RankStep::Descending => RankStep::Ascending,
        RankStep::Ascending => RankStep::Descending,
        RankStep::DescendingWrap => RankStep::AscendingWrap,
        RankStep::AscendingWrap => RankStep::DescendingWrap,
        same @ (RankStep::Adjacent
        | RankStep::AdjacentWrap
        | RankStep::Equal
        | RankStep::SameRankOrSuit
        | RankStep::Any
        | RankStep::Never) => same,
        other => unreachable!("no mirror for {other:?}"),
    };
}

fn turn_empty(empty: &mut EmptyAccepts) {
    *empty = match *empty {
        EmptyAccepts::Rank(Rank::King) => EmptyAccepts::Rank(Rank::Ace),
        EmptyAccepts::Rank(Rank::Ace) => EmptyAccepts::Rank(Rank::King),
        same @ (EmptyAccepts::Any | EmptyAccepts::None) => same,
        other => unreachable!("no mirror for {other:?}"),
    };
}
