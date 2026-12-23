use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    ColourRule, DealStep, GameSpec, Link, MaxRun, RankStep, Redeals, StockPolicy, SuitRule,
    ZoneRole,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eight-sages", "Eight Sages", None);
pub const EIGHT_SAGES: &str = IDENTITY.key;

pub fn eight_sages() -> Arc<GameSpec> {
    let mut game = classic_stock_game(
        IDENTITY,
        (8, 1),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Alternating,
            suit: SuitRule::Any,
        },
        MaxRun::One,
        false,
    );
    let spec = Arc::make_mut(&mut game);
    spec.rules
        .retain(|rule| rule.from != ZoneRole::Tableau || rule.to != ZoneRole::Tableau);
    spec.deal.insert(
        1,
        DealStep::OneEach {
            role: ZoneRole::Waste,
            face_up: true,
        },
    );
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(1),
    });
    spec.validate().expect("valid Eight Sages rules");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eight_sages, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::EightCompact), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build down from the waste only; tableau tops may go to foundations.",
        layout: "Eight columns and the waste start with one open card each; 95 are left in the stock.",
        tip: "Avoid burying a useful card under a waste card that will not soon go home.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "draw one", "one redeal", "waste only"],
    navigation: Navigation::Piles,
});
