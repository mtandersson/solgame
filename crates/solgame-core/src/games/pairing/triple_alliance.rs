use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triple-alliance", "Triple Alliance", None);

pub fn triple_alliance() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau};
    let mut zones: Vec<_> = (0..3)
        .map(|i| ZoneSpec::new(format!("cell{}", i + 1), Cell, Layout::Pile, (i, 0)).capacity(1))
        .collect();
    zones.push(ZoneSpec::new("foundation", Foundation, Layout::Pile, (4, 0)).capacity(52));
    zones.extend((0..18).map(|i| {
        let name = format!("tableau{}", i + 1);
        ZoneSpec::new(name, Tableau, Layout::FanDown, (i % 9, i / 9))
    }));
    let spec = GameSpec {
        zones,
        deal: vec![DealStep::Heights {
            role: Tableau,
            heights: [vec![3; 16], vec![2; 2]].concat(),
            face_up_tail: 3,
        }],
        rules: vec![MoveRule {
            from: Tableau,
            to: Cell,
            max_run: MaxRun::One,
            run: Link::ANY,
            onto: Link {
                rank: RankStep::Never,
                ..Link::ANY
            },
            empty: EmptyAccepts::RunWithMates(3),
        }],
        collect: Some(CollectRule {
            from: Cell,
            to: Foundation,
            len: 3,
            link: Link::ANY,
            across: true,
        }),
        win: WinRule::CountIn {
            role: Foundation,
            count: 51,
        },
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_alliance, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(9)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Clear eighteen small fans by taking three ranks in a row at a time.",
        layout: "All cards lie open in eighteen piles, sixteen with three cards and two with two. The three cells are empty.",
        objective: "Bring 51 cards to the foundation, so that a single card is left.",
        moves: &[
            "Bring three top cards of neighbouring ranks to the cells, in any order, such as 6, 5 and 7. The suits do not matter.",
            "King and Ace are neighbours, so Queen, King and Ace belong together, and so do King, Ace and 2.",
            "As soon as the three cells are full, their cards go to the foundation.",
            "A card in a cell cannot go back to the piles.",
        ],
        tip: "Check that all three cards are within reach before you take the first one. The card that leaves may free the next.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["runs of three", "all cards open", "cells"],
    navigation: Navigation::Piles,
})
.also_called(&["Triplets"]);
