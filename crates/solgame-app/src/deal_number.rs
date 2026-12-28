//! Fresh deal numbers, independent of the versioned shuffle and saved seeds.

/// New deals get a number of at most nine digits, short enough to read and type.
pub(crate) const RANDOM_DEALS: u64 = 999_999_999;

/// The source of a fresh random word. Selection of a valid deal number and
/// avoidance of the current deal are shared by every implementation.
pub(crate) trait DealNumberSource {
    fn next_word(&self) -> u64;
}

pub(crate) struct SystemDealNumbers;

impl DealNumberSource for SystemDealNumbers {
    fn next_word(&self) -> u64 {
        solgame_app::platform::random()
    }
}

/// The number of a new deal, never `current` (#863).
#[cfg(feature = "window")]
pub(crate) fn random_deal(current: Option<u64>) -> u64 {
    from_source(&SystemDealNumbers, current)
}

pub(crate) fn from_source(source: &dyn DealNumberSource, current: Option<u64>) -> u64 {
    deal_from(source.next_word(), current)
}

fn deal_from(random: u64, current: Option<u64>) -> u64 {
    let deal = random % RANDOM_DEALS + 1;
    if current == Some(deal) {
        deal % RANDOM_DEALS + 1
    } else {
        deal
    }
}

#[cfg(test)]
pub(crate) struct ScriptedDealNumbers(std::cell::RefCell<std::collections::VecDeque<u64>>);

#[cfg(test)]
impl ScriptedDealNumbers {
    pub(crate) fn new(words: impl IntoIterator<Item = u64>) -> Self {
        Self(std::cell::RefCell::new(words.into_iter().collect()))
    }

    pub(crate) fn remaining(&self) -> usize {
        self.0.borrow().len()
    }
}

#[cfg(test)]
impl DealNumberSource for ScriptedDealNumbers {
    fn next_word(&self) -> u64 {
        self.0
            .borrow_mut()
            .pop_front()
            .expect("unexpected request for a deal number")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_preserves_explicit_seeds_without_requesting_randomness() {
        let numbers = ScriptedDealNumbers::new([41]);
        for seed in [0, u64::MAX] {
            let args = ["--seed".to_owned(), seed.to_string()];
            assert_eq!(crate::start_seed_from(&numbers, args.into_iter()), seed);
        }
        assert_eq!(numbers.remaining(), 1);
        assert_eq!(crate::start_seed_from(&numbers, std::iter::empty()), 42);
        assert_eq!(numbers.remaining(), 0);
    }

    #[test]
    fn scripted_numbers_use_production_range_and_collision_handling() {
        let numbers = ScriptedDealNumbers::new([0, 0, RANDOM_DEALS - 1, RANDOM_DEALS, u64::MAX]);
        assert_eq!(from_source(&numbers, None), 1);
        assert_eq!(from_source(&numbers, Some(1)), 2);
        assert_eq!(from_source(&numbers, Some(RANDOM_DEALS)), 1);
        assert_eq!(from_source(&numbers, None), 1);
        assert_eq!(from_source(&numbers, None), u64::MAX % RANDOM_DEALS + 1);
        assert_eq!(numbers.remaining(), 0);
    }
}
