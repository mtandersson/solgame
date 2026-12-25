use super::builders::one;
use super::two_way::{finished, kind, table, Supply, GAPS_ONLY};
use crate::games::prelude::*;
use ZoneRole::{Foundation, Waste};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("matriarchy", "Matriarchy", None);

pub fn matriarchy() -> Arc<GameSpec> {
    let mut spec = table(
        IDENTITY,
        2,
        Supply::Waste(0),
        [
            kind(2, Rank::Queen, RankStep::DescendingWrap, 12),
            kind(2, Rank::King, RankStep::AscendingWrap, 12).empty(),
        ],
    );
    spec.stock = Some(StockPolicy {
        draw: 2,
        redeals: Redeals::OneMoreEachPass,
    });
    spec.deal.push(DealStep::Heights {
        role: Waste,
        heights: vec![2],
        face_up_tail: 2,
    });
    spec.rules.push(one(Foundation, Foundation, GAPS_ONLY));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, matriarchy, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "The stock turns two cards at a time, then three, then four.",
        layout: "The eight Queens start eight foundations. There is room for eight Kings beside them. Two cards lie open on the waste, and the other 94 are the stock.",
        objective: "Bring all cards to the foundations, in suit. On a Queen build down towards the Ace, and on a King build up: Ace, Two, Three. A Queen and a King of the same suit share the thirteen ranks of that suit between them.",
        stock: "Turn two cards at a time in the first pass, three in the second and so on up to twelve, then eleven and downwards. If the stock runs out during a turn, turn the waste over and go on. There are ten redeals, and one more for each full suit on the foundations, up to seventeen.",
        moves: &[
            "The top card of the waste can go to a foundation.",
            "The top card of a foundation can go to another one that takes it.",
        ],
        tip: "Let the two foundations of a suit meet anywhere. Move cards between them when it helps the next card.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "both ways", "many redeals", "foundation transfers"],
    navigation: Navigation::Piles,
});
