//! Built-in declarations grouped by shared mechanics, independently of catalog filters.

use crate::engine::{EmptyAccepts, Link, MaxRun, RankStep, SuitRule};

pub(crate) mod bakers_dozen;
pub(crate) mod both_ways;
pub(crate) mod canfield;
pub(crate) mod column_heads;
pub(crate) mod courses;
pub(crate) mod fan;
pub(crate) mod flower_garden;
pub(crate) mod forty_thieves;
pub(crate) mod foundation_routes;
pub(crate) mod freecell;
pub(crate) mod gap_rows;
pub(crate) mod golf;
pub(crate) mod hands;
pub(crate) mod homes;
pub(crate) mod inverted;
pub(crate) mod jokers;
pub(crate) mod klondike;
pub(crate) mod large;
pub(crate) mod layers;
pub(crate) mod memory;
pub(crate) mod milligan;

pub(crate) mod osmosis;
pub(crate) mod other;
pub(crate) mod pairing;
pub(crate) mod prelude;
pub(crate) mod removal;
pub(crate) mod reserves;
pub(crate) mod row;
pub(crate) mod shapes;
pub(crate) mod small_piles;
pub(crate) mod spider;
pub(crate) mod stock_rows;
pub(crate) mod streets_and_alleys;
pub(crate) mod supply;
pub(crate) mod terrace;
pub(crate) mod two_ways_home;
pub(crate) mod yukon;

/// How runs move between columns. Where a run is of one suit but columns also take
/// other suits, a mixed run moves too if empty columns let it go part by part.
fn runs(run: Link, onto: Link, empty: EmptyAccepts) -> MaxRun {
    let down = matches!(run.rank, RankStep::Descending | RankStep::DescendingWrap);
    let mixes = run.suit == SuitRule::Same && run != onto && run.rank == onto.rank;
    if down && mixes && empty == EmptyAccepts::Any {
        MaxRun::UnlimitedWithEmptyBuffers
    } else {
        MaxRun::Unlimited
    }
}
