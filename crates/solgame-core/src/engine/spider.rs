//! Spider suit profiles as data. One and two suits match the legacy [`crate::spider`] engine.
//! Spiderette shares its movement and automatic run collection.

pub use crate::games::spider::black_widow::{black_widow, BLACK_WIDOW};
pub use crate::games::spider::four_suit::SPIDER_4SUIT;
pub use crate::games::spider::grounds_for_a_divorce::{
    grounds_for_a_divorce, GROUNDS_FOR_A_DIVORCE,
};
pub use crate::games::spider::one_suit::SPIDER_1SUIT;
pub use crate::games::spider::relaxed_spider::{relaxed_spider, RELAXED_SPIDER};
pub use crate::games::spider::spiderette::{spiderette, SPIDERETTE};
pub use crate::games::spider::tarantula::{tarantula, TARANTULA};
pub use crate::games::spider::two_suit::SPIDER_2SUIT;
pub use crate::games::spider::will_o_the_wisp::{will_o_the_wisp, WILL_O_THE_WISP};
pub use crate::games::spider::{spider, spider_with_profile};

pub const SPIDER_4SUIT_SHUFFLE_REVISION: u8 = 1;
pub const SPIDERETTE_SHUFFLE_REVISION: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiderProfile {
    OneSuit,
    TwoSuit,
    FourSuit,
    Spiderette,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpideretteSuits {
    One,
    Two,
    Four,
}

#[cfg(test)]
mod variant_tests {
    use super::*;
    use crate::engine::{registry, save::SaveGame, Action, Game as _, ZoneRole};

    #[test]
    fn spider_variants_preserve_their_seeded_openings_and_save_ids() {
        for (id, heights, open, stock_count, homes) in [
            (BLACK_WIDOW, [vec![6; 4], vec![5; 6]].concat(), 1, 50, 8),
            (TARANTULA, [vec![6; 4], vec![5; 6]].concat(), 1, 50, 8),
            (RELAXED_SPIDER, [vec![6; 4], vec![5; 6]].concat(), 1, 50, 8),
            (WILL_O_THE_WISP, vec![3; 7], 1, 31, 4),
            (GROUNDS_FOR_A_DIVORCE, vec![5; 10], 5, 54, 8),
        ] {
            let entry = registry::lookup_str(id).unwrap();
            let mut game = entry.start(17).unwrap();
            let spec = game.spec();
            let stock = spec.first_of(ZoneRole::Stock).unwrap();
            let columns = spec.zones_of(ZoneRole::Tableau);
            assert_eq!(spec.zones_of(ZoneRole::Foundation).len(), homes, "{id}");
            assert_eq!(game.zone(stock).len(), stock_count, "{id}");
            assert_eq!(columns.len(), heights.len(), "{id}");
            for (col, height) in columns.into_iter().zip(heights) {
                let pile = game.zone(col);
                assert_eq!(pile.len(), height, "{id}");
                for (i, card) in pile.iter().enumerate() {
                    assert_eq!(card.face_up, i >= height - open, "{id}");
                }
            }

            let mut save = SaveGame::new(game.deal_id());
            assert_eq!(game.spec().id.as_str(), id);
            game.apply(Action::DealRow).unwrap();
            save.actions.push(Action::DealRow);
            let restored = SaveGame::decode(&save.encode().unwrap())
                .unwrap()
                .replay()
                .unwrap();
            assert_eq!(restored.deal_id(), game.deal_id(), "{id}");
            assert_eq!(restored.view(), game.view(), "{id}");
        }
    }

    #[test]
    fn wisp_final_row_reaches_only_the_first_three_columns() {
        let mut game = registry::lookup_str(WILL_O_THE_WISP)
            .unwrap()
            .start(17)
            .unwrap();
        let columns = game.spec().zones_of(ZoneRole::Tableau);
        let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
        for remaining in [24, 17, 10, 3] {
            game.apply(Action::DealRow).unwrap();
            assert_eq!(game.zone(stock).len(), remaining);
        }
        let heights: Vec<_> = columns.iter().map(|&col| game.zone(col).len()).collect();
        game.apply(Action::DealRow).unwrap();
        assert!(game.zone(stock).is_empty());
        for (i, &col) in columns.iter().enumerate() {
            assert_eq!(game.zone(col).len(), heights[i] + usize::from(i < 3));
        }
    }
}
