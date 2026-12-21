//! Traditional Baker's Dozen on the shared rules engine.

use std::sync::Arc;

use super::spec::*;
use crate::{Rank, Suit};

pub const BAKERS_DOZEN: &str = "bakers-dozen";

pub fn bakers_dozen() -> Arc<GameSpec> {
    let mut zones = (0..13)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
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

    let run = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let spec = GameSpec {
        id: GameId::new(BAKERS_DOZEN),
        title: "Baker's Dozen".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![4; 13],
                face_up_tail: 4,
            },
            DealStep::StableRankFirst {
                role: ZoneRole::Tableau,
                rank: Rank::King,
            },
        ],
        rules: vec![
            MoveRule {
                from: ZoneRole::Tableau,
                to: ZoneRole::Tableau,
                max_run: MaxRun::One,
                run,
                onto: Link {
                    rank: RankStep::Descending,
                    ..run
                },
                empty: EmptyAccepts::None,
            },
            MoveRule {
                from: ZoneRole::Tableau,
                to: ZoneRole::Foundation,
                max_run: MaxRun::One,
                run,
                onto: Link {
                    rank: RankStep::Ascending,
                    suit: SuitRule::Same,
                    ..run
                },
                empty: EmptyAccepts::Rank(Rank::Ace),
            },
        ],
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

pub const PORTUGUESE_SOLITAIRE: &str = "portuguese-solitaire";

pub fn portuguese_solitaire() -> Arc<GameSpec> {
    let mut game = bakers_dozen();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(PORTUGUESE_SOLITAIRE);
    spec.title = "Portuguese Solitaire".into();
    spec.deal.truncate(1);
    for rule in spec
        .rules
        .iter_mut()
        .filter(|rule| rule.to == ZoneRole::Tableau)
    {
        rule.empty = EmptyAccepts::Rank(Rank::King);
    }
    let mut return_to_tableau = spec.rules[0];
    return_to_tableau.from = ZoneRole::Foundation;
    spec.rules.push(return_to_tableau);
    spec.validate().expect("valid Portuguese Solitaire");
    game
}

pub const REALM: &str = "realm";

pub fn realm() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let mut game = bakers_dozen();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(REALM);
    spec.title = "Realm".into();
    spec.zones
        .retain(|zone| zone.role != Tableau || zone.grid.0 < 8);
    spec.zones
        .extend(Suit::ALL.into_iter().enumerate().map(|(i, suit)| {
            ZoneSpec::new(
                format!("descending{}", i + 1),
                Foundation,
                Layout::Pile,
                (i as u8 + 4, 0),
            )
            .capacity(13)
            .fixed_suit(suit)
            .empty_override(EmptyAccepts::Rank(Rank::King))
            .onto_override(Link {
                rank: RankStep::Descending,
                suit: SuitRule::Same,
                colour: ColourRule::Any,
            })
        }));
    spec.deal = vec![DealStep::Heights {
        role: Tableau,
        heights: vec![7, 7, 7, 7, 6, 6, 6, 6],
        face_up_tail: 7,
    }];
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Tableau) {
        rule.onto.rank = RankStep::Adjacent;
        rule.onto.colour = ColourRule::Alternating;
    }
    spec.validate().expect("valid Realm");
    game
}
