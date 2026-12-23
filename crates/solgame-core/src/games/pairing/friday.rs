use std::sync::Arc;

use super::fourteen_out::fourteen_out;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, GameId, GameSpec, Layout, PairMatch, RefillRule, SingleRemoval, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("friday", "Friday", None);

pub fn friday() -> Arc<GameSpec> {
    use ZoneRole::{Reserve, Stock, Tableau};
    let mut game = fourteen_out();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    let discard = spec.zones.pop().expect("a discard pile");
    spec.zones.truncate(10);
    spec.zones
        .push(ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)));
    spec.zones.extend((0..3).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            Reserve,
            Layout::Pile,
            (i + 1, 0),
        )
        .capacity(1)
    }));
    spec.zones.push(discard);
    spec.deal = vec![
        DealStep::OneEach {
            role: Reserve,
            face_up: true,
        },
        DealStep::Heights {
            role: Tableau,
            heights: vec![3; 10],
            face_up_tail: 3,
        },
        DealStep::Rest {
            role: Stock,
            face_up: false,
        },
    ];
    let pair = spec.pair.as_mut().expect("pairs of fourteen");
    pair.matching = PairMatch::Sum(13);
    pair.single = SingleRemoval::Rank(Rank::King);
    pair.from.push(Reserve);
    spec.refill = Some(RefillRule {
        count: 1,
        from: Stock,
        to: Reserve,
        fallback: None,
    });
    spec.validate().expect("built-in Friday rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, friday, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Clear ten short columns and three cards beside the stock in pairs that add up to 13.",
        layout: "Ten columns hold three open cards each. Three more cards lie beside the stock as a reserve, and the other 19 are the stock.",
        tip: "Only the three reserve cards are replaced from the stock, so use them often to see more of it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum 13", "pairs", "automatic refill"],
    navigation: Navigation::Piles,
});
