use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("flake", "Flake", None);

pub fn flake() -> Arc<GameSpec> {
    up_and_down(IDENTITY, vec![9, 9, 9, 9, 8, 8], EmptyAccepts::Any).finish()
}

/// Open columns that build up and down one card at a time, and one foundation that
/// does the same.
pub(super) fn up_and_down(
    identity: BuiltinIdentity,
    heights: Vec<u8>,
    empty: EmptyAccepts,
) -> GameSpec {
    use ZoneRole::{Foundation, Tableau};
    let columns = heights.len() as u8;
    let mut spec = GameSpec::named(identity);
    spec.zones =
        vec![ZoneSpec::new("foundation1", Foundation, Layout::Pile, (columns / 2, 0)).capacity(52)];
    spec.zones.extend(ZoneSpec::columns(columns));
    spec.deal = vec![DealStep::Heights {
        role: Tableau,
        face_up_tail: heights.iter().copied().max().unwrap_or(0),
        heights,
    }];
    let rule = |to, empty| MoveRule {
        from: Tableau,
        to,
        max_run: MaxRun::One,
        run: Link::ANY,
        onto: Link {
            rank: RankStep::AdjacentWrap,
            ..Link::ANY
        },
        empty,
    };
    spec.rules = vec![rule(Tableau, empty), rule(Foundation, EmptyAccepts::Any)];
    spec
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, flake, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Order six columns until all 52 cards can go home in one long chain.",
        layout: "Six columns hold 52 open cards: the first four have nine and the others eight. The only foundation starts empty.",
        objective: "Bring all cards onto one foundation, each one rank higher or lower than the card before, whatever the suits. Any card can start it, and King and Ace are neighbours.",
        tip: "Leave the foundation empty for long. Build chains in the columns first, since a card that has gone home helps no more.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["one foundation", "up or down", "open cards"],
    navigation: Navigation::Piles,
});
