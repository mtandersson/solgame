use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triple-alliance", "Triple Alliance", None);

pub fn triple_alliance() -> Arc<GameSpec> {
    eighteen_piles(IDENTITY, 1, 3, 2)
}

/// Sixteen piles of one height and two of another. All sets of three but one can go.
pub(super) fn eighteen_piles(
    identity: BuiltinIdentity,
    decks: u8,
    high: u8,
    low: u8,
) -> Arc<GameSpec> {
    let mut zones: Vec<_> = ZoneSpec::row("cell", Cell, Layout::Pile, 3, (0, 0))
        .map(|cell| cell.capacity(1))
        .collect();
    zones.push(ZoneSpec::new("foundation", Foundation, Layout::Pile, (4, 0)).capacity(52 * decks));
    zones.extend((0..18).map(|i| {
        let name = format!("tableau{}", i + 1);
        ZoneSpec::new(name, Tableau, Layout::FanDown, (i % 9, i / 9))
    }));
    let spec = GameSpec {
        decks,
        zones,
        deal: vec![DealStep::Heights {
            role: Tableau,
            heights: [vec![high; 16], vec![low; 2]].concat(),
            face_up_tail: high,
        }],
        rules: vec![MoveRule::single(
            Tableau,
            Cell,
            Link::ANY.step(RankStep::Never),
            EmptyAccepts::RunWithMates(3),
        )],
        collect: Some(CollectRule {
            from: Cell,
            to: Foundation,
            len: 3,
            link: Link::ANY,
            across: true,
        }),
        win: WinRule::CountIn {
            role: Foundation,
            count: 52 * u16::from(decks) / 3 * 3,
        },
        ..GameSpec::named(identity)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_alliance, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Fans(9)),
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
})
.also_called(&["Triplets"]);
