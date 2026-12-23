use std::sync::Arc;

use super::double_klondike::double_klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep, Redeals,
    StockPolicy, SuitRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("batsford", "Batsford", None);
pub const BATSFORD: &str = IDENTITY.key;

pub fn batsford() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(double_klondike());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(0),
    });
    spec.zones.push(ZoneSpec::new(
        "tableau10",
        ZoneRole::Tableau,
        Layout::FanDown,
        (9, 1),
    ));
    spec.zones
        .push(ZoneSpec::new("reserve", ZoneRole::Reserve, Layout::Pile, (10, 0)).capacity(3));
    let same_rank = Link {
        rank: RankStep::Equal,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    // Empty reserve takes a king, and the same-rank link preserves that
    // invariant until the last king has been removed.
    for from in [ZoneRole::Tableau, ZoneRole::Waste] {
        spec.rules.push(MoveRule {
            from,
            to: ZoneRole::Reserve,
            max_run: MaxRun::One,
            run: same_rank,
            onto: same_rank,
            empty: EmptyAccepts::Rank(Rank::King),
        });
    }
    let exits: Vec<_> = spec
        .rules
        .iter()
        .filter(|rule| {
            rule.from == ZoneRole::Waste
                && matches!(rule.to, ZoneRole::Tableau | ZoneRole::Foundation)
        })
        .map(|rule| MoveRule {
            from: ZoneRole::Reserve,
            ..*rule
        })
        .collect();
    spec.rules.extend(exits);
    spec.validate().expect("built-in Batsford rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, batsford, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::TenReserve),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build with two decks and park extra Kings in a three-card reserve.",
        layout: "Ten columns start with one to ten cards, only their tips exposed. There are eight empty foundations, a King's reserve, and 49 stock cards.",
        stock: "Draw one to the waste each time. The stock cannot be recycled.",
        tip: "The last King stored is the first one you can take out. Keep that in mind when choosing which King to park.",
        objective: "Build eight foundations from Ace through King in suit.",
        moves: &[
            "Build columns downward in alternating colours; a correctly packed exposed run can move together. Only a King can head an empty column.",
            "Store up to three single Kings from tableau or waste in the reserve. Only its top King is playable, to a column or foundation.",
            "Start a foundation with an Ace and follow it with the next rank in the same suit.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "alternating colors", "king reserve", "no redeal"],
    navigation: Navigation::Piles,
});
