use std::sync::Arc;

use super::fourteen_out::fourteen_out;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameId, GameSpec, Layout, PairMatch, ZoneRole, ZoneSpec};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gay-gordons", "Gay Gordons", None);

pub fn gay_gordons() -> Arc<GameSpec> {
    use ZoneRole::{Reserve, Tableau};
    let mut game = fourteen_out();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    let discard = spec.zones.pop().expect("a discard pile");
    spec.zones.truncate(10);
    spec.zones
        .push(ZoneSpec::new("reserve", Reserve, Layout::FanDown, (10, 1)));
    spec.zones.push(discard);
    spec.deal = vec![
        DealStep::Heights {
            role: Tableau,
            heights: vec![5; 10],
            face_up_tail: 5,
        },
        DealStep::Rest {
            role: Reserve,
            face_up: true,
        },
        DealStep::SwapMiddleOfRank {
            role: Tableau,
            rank: Rank::Jack,
            with: Reserve,
        },
    ];
    let pair = spec.pair.as_mut().expect("pairs of fourteen");
    pair.matching = PairMatch::ElevenOrCourt;
    pair.from.push(Reserve);
    spec.validate()
        .expect("built-in Gay Gordons rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, gay_gordons, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Clear an open deck in pairs: sums of eleven, King with Queen, and Jack with Jack.",
        layout: "Ten open columns hold five cards each. The last two cards are the reserve. If a column gets more than two Jacks, those between the lowest and the highest change places with cards from the reserve.",
        tip: "Find the pairs that lie in the same column first, and plan how to reach the lower card in time.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["pairs", "sum 11", "no stock", "all visible"],
    navigation: Navigation::Piles,
}).also_called(&["Exit"]);
