use super::grid_builders::grid;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("crispy", "Crispy", None);

fn place_of((column, row): (u8, u8)) -> EmptyAccepts {
    let edge = |at| at == 0 || at == 3;
    match (edge(column), edge(row)) {
        (true, true) => EmptyAccepts::Rank(Rank::Jack),
        (false, true) => EmptyAccepts::Rank(Rank::King),
        (true, false) => EmptyAccepts::Rank(Rank::Queen),
        (false, false) => EmptyAccepts::None,
    }
}

pub fn crispy() -> Arc<GameSpec> {
    let ten = PairMatch::EqualUpTo(Rank::Ten);
    let mut spec = grid(IDENTITY, 16, 4, ten, PairReach::Any, SingleRemoval::Never);
    for zone in &mut spec.zones {
        match zone.role {
            ZoneRole::Tableau => zone.empty_override = Some(place_of(zone.grid)),
            _ => zone.grid.0 = 4,
        }
    }
    spec.rules = vec![MoveRule {
        from: ZoneRole::Tableau,
        to: ZoneRole::Tableau,
        max_run: MaxRun::One,
        run: Link::ANY,
        onto: Link {
            rank: RankStep::Never,
            ..Link::ANY
        },
        empty: EmptyAccepts::None,
    }];
    spec.compaction = Some(CompactionRule {
        to: ZoneRole::Tableau,
        trigger: CompactionTrigger::ManualFill,
        order: CompactionOrder::GapsOnly,
    });
    spec.win = WinRule::RestInPlace {
        role: ZoneRole::Discard,
        count: 40,
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, crispy, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Even),
        activation: Activation::SelectThenPlace,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Pair off the low cards and lead the court to its places round the edge.",
        layout: "Sixteen open cards lie in four rows of four. The other 36 cards are the stock. The corners belong to the Jacks, the middle of the top and bottom rows to the Kings and the middle of the sides to the Queens.",
        objective: "Remove the 40 cards from Ace to 10 and bring all twelve court cards to their places.",
        stock: "Press the stock to put a new card in every empty place. You can do it whenever there is a gap.",
        moves: &[
            "Remove two cards of the same rank, from Ace to 10. They may lie anywhere, and the suits do not matter.",
            "Move a Jack to an empty corner, a King to an empty place in the middle of the top or bottom row, and a Queen to one in the middle of the left or right side.",
            "No other card can be moved.",
        ],
        tip: "Seat the court as soon as a place is free. Before you deal, clear the places round the edge that still wait for their card.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["equal ranks", "grid", "court cards"],
    navigation: Navigation::Piles,
});
