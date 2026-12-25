use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Suit;

use ZoneRole::{Foundation, Stock, Tableau};

/// One card at a time, whatever the suits.
pub(super) fn line(from: ZoneRole, to: ZoneRole, rank: RankStep, empty: EmptyAccepts) -> MoveRule {
    let link = Link { rank, ..Link::ANY };
    MoveRule {
        from,
        to,
        max_run: MaxRun::One,
        run: link,
        onto: link,
        empty,
    }
}

/// Three columns that get five rows from a deck of 32 cards before each of two
/// shuffles. Only cards of `suit` leave them.
pub(super) fn three_columns(identity: BuiltinIdentity, suit: Suit, replaces: bool) -> GameSpec {
    let mut zones = vec![
        ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("foundation1", Foundation, Layout::Pile, (1, 0)).fixed_suit(suit),
    ];
    zones.extend(ZoneSpec::columns(3));
    GameSpec {
        zones,
        left_out: SHORT_DECK.to_vec(),
        deal: vec![
            DealStep::OneEach {
                role: Tableau,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: vec![line(Tableau, Foundation, RankStep::Any, EmptyAccepts::Any)],
        deal_row: Some(DealRowRule {
            to: Tableau,
            require_no_empty: false,
            width: DealRowWidth::AllowFinalPartial,
            per_pile: 1,
            redeals: 0,
        }),
        // The first row of a round is dealt with the shuffle.
        most_draws: Some(4),
        gather: Some(GatherRule {
            redeals: 2,
            heights: vec![1; 3],
            order: GatherOrder::Rows,
            cells: false,
            shuffled: true,
            with_stock: true,
            faces: GatherFaces::Open,
            first: None,
        }),
        course: replaces.then_some(Course::Replaces),
        win: WinRule::CountIn {
            role: Foundation,
            count: 8,
        },
        ..GameSpec::named(identity)
    }
}
