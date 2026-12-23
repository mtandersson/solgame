use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    ColourRule, DealStep, GameSpec, Link, MaxRun, MoveRule, RankStep, SuitRule, ZoneRole,
};
use crate::Suit;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("indian", "Indian", None);
pub const INDIAN: &str = IDENTITY.key;

pub fn indian() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau, Waste};
    let layout = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Different,
    };
    let mut game = classic_stock_game(IDENTITY, (10, 3), layout, MaxRun::One, false);
    let spec = Arc::make_mut(&mut game);
    spec.flip_exposed = true;
    spec.deal = vec![
        DealStep::Heights {
            role: Tableau,
            heights: vec![3; 10],
            face_up_tail: 2,
        },
        DealStep::OneEach {
            role: Waste,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    for (i, home) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == Foundation)
        .enumerate()
    {
        home.fixed_suit = Some(Suit::ALL[i / 2]);
    }
    let takebacks = [Tableau, Foundation].map(|to| {
        let template = spec
            .rules
            .iter()
            .find(|r| r.from == Tableau && r.to == to)
            .expect("stock family route");
        MoveRule {
            from: Foundation,
            ..*template
        }
    });
    spec.rules.extend(takebacks);
    spec.validate().expect("valid Indian");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, indian, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(10)), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build down across different suits and clear the hidden cards.",
        layout: "Ten columns start with a hidden card under two open cards. One open card starts in the waste.",
        tip: "A card of the same colour can fit, provided its suit is different.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundation building", "single cards"],
    navigation: Navigation::Piles,
});
