use std::sync::Arc;

use super::spec::*;
use crate::{Rank, Suit};

pub const FAN: &str = "fan";

pub fn fan() -> Arc<GameSpec> {
    let mut zones = (0..18)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column % 9, column / 9),
            )
        })
        .collect::<Vec<_>>();
    zones.extend(Suit::ALL.into_iter().enumerate().map(|(pile, suit)| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile as u8, 0),
        )
        .capacity(13)
        .fixed_suit(suit)
    }));
    let link = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let rules = vec![
        MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: MaxRun::One,
            run: link,
            onto: Link {
                rank: RankStep::Descending,
                suit: SuitRule::Same,
                ..link
            },
            empty: EmptyAccepts::Rank(Rank::King),
        },
        MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            max_run: MaxRun::One,
            run: link,
            onto: Link {
                rank: RankStep::Ascending,
                suit: SuitRule::Same,
                ..link
            },
            empty: EmptyAccepts::Rank(Rank::Ace),
        },
    ];
    let spec = GameSpec {
        id: GameId::new(FAN),
        title: "Fan".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: [vec![3; 17], vec![1]].concat(),
            face_up_tail: 3,
        }],
        rules,
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in Fan rules are valid");
    Arc::new(spec)
}
