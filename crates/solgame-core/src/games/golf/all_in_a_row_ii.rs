use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("all-in-a-row-ii", "All in a Row II", None);

pub fn all_in_a_row_ii() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau};
    let mut spec = GameSpec::named(IDENTITY);
    spec.zones = vec![
        ZoneSpec::new("foundation1", Foundation, Layout::Pile, (12, 0)).capacity(52),
        ZoneSpec::new("row", Reserve, Layout::Pile, (0, 0)),
    ];
    spec.zones.extend(ZoneSpec::columns(13));
    spec.deal = vec![DealStep::Heights {
        role: Tableau,
        heights: vec![4; 13],
        face_up_tail: 4,
    }];
    let up = Link {
        rank: RankStep::AscendingWrap,
        ..Link::ANY
    };
    spec.rules = vec![
        MoveRule {
            from: Tableau,
            to: Reserve,
            max_run: MaxRun::One,
            run: up,
            onto: up,
            empty: EmptyAccepts::Any,
        },
        MoveRule {
            from: Reserve,
            to: Foundation,
            max_run: MaxRun::WholeRunOfSeveral,
            run: up,
            onto: Link::ANY,
            empty: EmptyAccepts::Any,
        },
    ];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, all_in_a_row_ii, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        activation: Activation::PlayOnClick,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Lay rows of two or more cards that go up, until all columns are empty.",
        layout: "Thirteen columns hold four open cards each. The row and the foundation start empty.",
        objective: "Bring all cards to the foundation in rows of two or more cards.",
        moves: &[
            "The last card of any column starts a row. Each next card is one rank higher, whatever the suit, and an Ace follows a King.",
            "End the row when you like: move it as a whole to the foundation and start the next one. A single card cannot go there.",
            "Cards never move between columns, and empty columns stay empty.",
        ],
        tip: "Never leave a card alone: before you start a row, see what comes after its first card, and which card would then be left without a neighbour.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["rows", "any suit", "open cards"],
    navigation: Navigation::Piles,
});
