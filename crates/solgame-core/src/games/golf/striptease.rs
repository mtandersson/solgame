use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("striptease", "Striptease", None);

pub fn striptease() -> Arc<GameSpec> {
    use ZoneRole::{Discard, Foundation, Reserve, Tableau};
    let next = Link {
        rank: RankStep::AdjacentWithoutQueens,
        ..Link::ANY
    };
    let mut spec = GameSpec::named(IDENTITY);
    let row = |name: &str, role, layout, left, row| {
        let zones = (0..4u8)
            .map(|i| ZoneSpec::new(format!("{name}{}", i + 1), role, layout, (left + i, row)));
        zones.collect::<Vec<_>>()
    };
    spec.zones = [
        row("queen", Discard, Layout::Pile, 0, 0),
        row("foundation", Foundation, Layout::Pile, 5, 0),
        row("hidden", Reserve, Layout::Pile, 0, 1),
        row("tableau", Tableau, Layout::FanDown, 0, 2),
    ]
    .concat();
    // The hidden cards turn up together, once all open cards are gone.
    let columns = spec.zones_of(Tableau);
    for zone in &mut spec.zones {
        match zone.role {
            Discard => zone.capacity = Some(1),
            Reserve => {
                zone.capacity = Some(1);
                zone.blocked_by.clone_from(&columns);
            }
            _ => {}
        }
    }
    spec.deal = vec![
        DealStep::RanksToPiles {
            role: Discard,
            ranks: vec![Rank::Queen; 4],
        },
        DealStep::OneEach {
            role: Reserve,
            face_up: false,
        },
        DealStep::Heights {
            role: Tableau,
            heights: vec![11; 4],
            face_up_tail: 11,
        },
    ];
    spec.rules = [Tableau, Reserve]
        .map(|from| MoveRule {
            from,
            to: Foundation,
            max_run: MaxRun::One,
            run: Link::ANY,
            onto: next,
            empty: EmptyAccepts::Any,
        })
        .into();
    spec.flip_exposed = true;
    spec.win = WinRule::CountIn {
        role: Foundation,
        count: 48,
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, striptease, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Clear four long columns to reach the hidden cards that cover the Queens.",
        layout: "The four Queens lie in the top row, each with a hidden card in front of it. Four columns of eleven open cards lie below, and four foundations start empty.",
        objective: "Move all cards but the Queens to the foundations.",
        moves: &[
            "The last card of a column goes on any foundation if it is one rank higher or lower, whatever the suit. The Queens are left out, so Jack and King are neighbours, and so are King and Ace.",
            "Any card can start an empty foundation. Cards never move between columns.",
            "The four hidden cards turn up together when all columns are empty, and then go to the foundations by the same rule.",
        ],
        tip: "Keep the four foundations on different ranks. At the end you need places for four cards you have not seen.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["four foundations", "hidden cards", "no Queens"],
    navigation: Navigation::Piles,
});
