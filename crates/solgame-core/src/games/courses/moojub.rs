use super::builders::line;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("moojub", "Moojub", None);

pub fn moojub() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve};
    let mut zones = vec![ZoneSpec::stock((0, 0))];
    zones.extend((0..4).map(|i| {
        let name = format!("reserve{}", i + 1);
        ZoneSpec::new(name, Reserve, Layout::Pile, (1, i))
    }));
    zones.extend((0..32).map(|i| {
        let name = format!("foundation{}", i + 1);
        ZoneSpec::new(name, Foundation, Layout::Pile, (2 + i / 4, i % 4))
    }));
    let up = Link {
        rank: RankStep::AscendingWrap,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::OneEach {
                role: Reserve,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: vec![MoveRule {
            onto: up,
            ..line(Reserve, Foundation, RankStep::Any, EmptyAccepts::Any)
        }],
        deal_row: Some(DealRowRule {
            to: Reserve,
            require_no_empty: false,
            width: DealRowWidth::Full,
            per_pile: 1,
            redeals: 0,
        }),
        home_order: Some(HomeOrder::ColumnByColumn),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, moojub, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Thirty-two foundations in four rows, started strictly one after the other.",
        layout: "Four piles hold one open card each. Beside them is room for eight columns of four foundations, all empty. The other 48 cards are the stock.",
        objective: "Bring all 52 cards to the foundations. It does not matter how many of them you use.",
        stock: "Press the stock to deal one open card to each of the four piles. There is no redeal.",
        moves: &[
            "The top card of each pile can go on a foundation where the card before it in suit lies on top. The Ace comes after the King.",
            "Start new foundations from the top down in the first column, then in the second, and so on. The four in the first column need different suits. Each of the others takes the suit of the foundation to its left.",
            "A card cannot start a foundation while it fits on another one, or while a lower card of its suit is on top of a pile.",
        ],
        tip: "Look at the suit that has to start next. A pile that covers it with other cards holds up everything after it.",
    },
    difficulty: Difficulty::Hard,
    tags: &["many foundations", "strict order", "no redeal"],
    navigation: Navigation::Piles,
});
