//! Shared native-profile cell-game construction.

use std::sync::Arc;

use super::forecell::FORECELL;
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::{freecell::Profile, Rank, Suit};

pub(super) fn build(profile: Profile, identity: BuiltinIdentity) -> Arc<GameSpec> {
    build_with_layout(
        profile,
        identity,
        profile.column_count(),
        profile.cell_count(),
    )
}

pub(super) fn build_with_layout(
    profile: Profile,
    identity: BuiltinIdentity,
    columns: usize,
    cells: usize,
) -> Arc<GameSpec> {
    let forecell = identity.key == FORECELL;
    let mut zones = Vec::new();
    for i in 0..cells as u8 {
        zones.push(
            ZoneSpec::new(
                format!("cell{}", i + 1),
                ZoneRole::Cell,
                Layout::Pile,
                (i, 0),
            )
            .capacity(1),
        );
    }
    for (i, suit) in Suit::ALL.into_iter().enumerate() {
        zones.push(
            ZoneSpec::new(
                format!("foundation{}", i + 1),
                ZoneRole::Foundation,
                Layout::Pile,
                (cells as u8 + i as u8, 0),
            )
            .fixed_suit(suit),
        );
    }
    for i in 0..columns as u8 {
        zones.push(ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i, 1),
        ));
    }
    let any = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let build_down = profile.tableau_link();
    let build_up = Link {
        rank: RankStep::Ascending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let to_tableau = |from, max_run| MoveRule {
        from,
        to: ZoneRole::Tableau,
        max_run,
        run: build_down,
        onto: build_down,
        empty: if forecell {
            EmptyAccepts::Rank(Rank::King)
        } else {
            profile.vacancy()
        },
    };
    let to_foundation = |from| MoveRule {
        from,
        to: ZoneRole::Foundation,
        max_run: MaxRun::One,
        run: any,
        onto: build_up,
        empty: EmptyAccepts::Rank(Rank::Ace),
    };
    let to_cell = |from| MoveRule {
        from,
        to: ZoneRole::Cell,
        max_run: MaxRun::One,
        run: any,
        onto: any,
        empty: EmptyAccepts::Any,
    };
    let mut rules = vec![
        to_tableau(
            ZoneRole::Tableau,
            if forecell {
                MaxRun::FreeCellsOnly
            } else {
                profile.max_tableau_run()
            },
        ),
        to_tableau(ZoneRole::Cell, MaxRun::One),
        to_cell(ZoneRole::Tableau),
        to_foundation(ZoneRole::Tableau),
        to_foundation(ZoneRole::Cell),
    ];
    if forecell || profile == Profile::Seahaven {
        rules.push(to_cell(ZoneRole::Cell));
    }
    let spec = GameSpec {
        id: GameId::new(identity.key),
        title: identity.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: if let Some(height) = if forecell {
            Some(6)
        } else {
            profile.opening_height()
        } {
            vec![
                DealStep::Heights {
                    role: ZoneRole::Tableau,
                    heights: vec![height as u8; columns],
                    face_up_tail: height as u8,
                },
                DealStep::RoundRobin {
                    role: ZoneRole::Cell,
                    face_up: true,
                },
            ]
        } else {
            vec![DealStep::RoundRobin {
                role: ZoneRole::Tableau,
                face_up: true,
            }]
        },
        rules,
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        flip_exposed: false,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
