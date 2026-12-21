//! FreeCell as data. Equivalent to the legacy [`crate::freecell`] engine, except
//! that the pointless cell-to-cell move is not offered.

use std::sync::Arc;

use super::spec::*;
use crate::{freecell::Profile, Rank, Suit};

pub const FREECELL: &str = "freecell";
pub const SEVEN_BY_FOUR: &str = "seven-by-four";
pub const SEVEN_BY_FIVE: &str = "seven-by-five";
pub const FORECELL: &str = "forecell";
pub const BAKERS: &str = "bakers";
pub const EIGHT_OFF: &str = "eight-off";
pub const SEAHAVEN: &str = "seahaven-towers";

pub fn freecell() -> Arc<GameSpec> {
    build(Profile::Classic, FREECELL, "FreeCell")
}

pub fn forecell() -> Arc<GameSpec> {
    build(Profile::Classic, FORECELL, "ForeCell")
}

pub fn bakers() -> Arc<GameSpec> {
    build(Profile::Bakers, BAKERS, "Baker’s Game")
}

pub fn eight_off() -> Arc<GameSpec> {
    build(Profile::EightOff, EIGHT_OFF, "Eight Off")
}

pub fn seahaven() -> Arc<GameSpec> {
    build(Profile::Seahaven, SEAHAVEN, "Seahaven Towers")
}

pub fn seven_by_four() -> Arc<GameSpec> {
    build_with_layout(Profile::Classic, SEVEN_BY_FOUR, "Seven by Four", 7, 4)
}

pub fn seven_by_five() -> Arc<GameSpec> {
    build_with_layout(Profile::Classic, SEVEN_BY_FIVE, "Seven by Five", 7, 5)
}

fn build(profile: Profile, id: &str, title: &str) -> Arc<GameSpec> {
    build_with_layout(
        profile,
        id,
        title,
        profile.column_count(),
        profile.cell_count(),
    )
}

fn build_with_layout(
    profile: Profile,
    id: &str,
    title: &str,
    columns: usize,
    cells: usize,
) -> Arc<GameSpec> {
    let forecell = id == FORECELL;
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
        id: GameId::new(id),
        title: title.into(),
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
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

pub const KING_CELL: &str = "king-cell";

pub fn king_cell() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau};
    let mut game = build(Profile::Classic, KING_CELL, "KingCell");
    let spec = Arc::make_mut(&mut game);
    for rule in spec.rules.iter_mut().filter(|r| r.to == Tableau) {
        rule.onto.colour = ColourRule::Any;
        rule.run.colour = ColourRule::Any;
        rule.empty = EmptyAccepts::Rank(Rank::King);
        if rule.from == Tableau {
            rule.max_run = MaxRun::FreeCellsOnly;
        }
    }
    let takebacks = [Tableau, Cell].map(|to| {
        let template = spec
            .rules
            .iter()
            .find(|r| r.from == Tableau && r.to == to)
            .expect("FreeCell route");
        MoveRule {
            from: Foundation,
            max_run: MaxRun::One,
            ..*template
        }
    });
    let cell_to_cell = MoveRule {
        from: Cell,
        ..takebacks[1]
    };
    spec.rules.extend(takebacks);
    spec.rules.push(cell_to_cell);
    spec.validate().expect("valid KingCell");
    game
}
