/// New deals get a number of at most nine digits, short enough to read and type.
pub(crate) const RANDOM_DEALS: u64 = 999_999_999;

/// The number of a new deal, never `current` (#863).
pub fn random_deal(current: Option<u64>) -> u64 {
    // Tests play known deals: the source is replaced by a count.
    let random = if cfg!(test) {
        current.unwrap_or(0)
    } else {
        solgame_app::platform::random()
    };
    deal_from(random, current)
}

pub(crate) fn deal_from(random: u64, current: Option<u64>) -> u64 {
    let deal = random % RANDOM_DEALS + 1;
    if current == Some(deal) {
        deal % RANDOM_DEALS + 1
    } else {
        deal
    }
}
