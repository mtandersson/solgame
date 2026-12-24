use super::table::{dealt_base, Feed, Table, ALTERNATING};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("jane", "Jane", None);

pub fn jane() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..ALTERNATING
    };
    let reserves = Feed::Reserves { count: 7, cards: 1 };
    let mut spec = Table {
        onto: down,
        run: down,
        empty: EmptyAccepts::BelowFoundationBase,
        ..Table::new(1, 7, reserves)
    }
    .spec(IDENTITY);
    dealt_base(&mut spec);
    // The open next card, which the stock replaces when it is played.
    let next = ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (1, 0)).capacity(1);
    spec.zones.push(next);
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Stock,
        to: ZoneRole::Waste,
        fallback: None,
    });
    let one_card = DealStep::OneEach {
        role: ZoneRole::Waste,
        face_up: true,
    };
    spec.deal.insert(spec.deal.len() - 1, one_card);
    let exits: Vec<_> = spec
        .rules
        .iter()
        .filter(|rule| rule.from == ZoneRole::Reserve)
        .map(|rule| MoveRule {
            from: ZoneRole::Waste,
            ..*rule
        })
        .collect();
    spec.rules.extend(exits);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, jane, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Agnes Bernauer with hidden cards, and an open card beside the stock.",
        layout: "One card starts its foundation and sets the starting rank for all four. Seven columns hold one to seven cards with only the last one open, and seven reserves hold one open card each. One more open card lies beside the stock of 15.",
        stock: "Deal one open card onto every reserve: two full rows, or fewer if you have played cards from beside the stock. The last row may be short. The stock also replaces the open card beside it. No redeal.",
        tip: "Play the card beside the stock whenever it fits: that turns up a new one without burying the reserves.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["dealt base rank", "reserves", "stock rows"],
    navigation: Navigation::Piles,
});
