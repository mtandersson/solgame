use std::sync::Arc;

use super::builders::{finish_variant, variant};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::{DealRowRule, DealRowWidth, DealStep, GameSpec, MaxRun, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("grounds-for-a-divorce", "Grounds for a Divorce", None);
pub const GROUNDS_FOR_A_DIVORCE: &str = IDENTITY.key;

pub fn grounds_for_a_divorce() -> Arc<GameSpec> {
    let mut spec = variant(SpiderProfile::FourSuit, IDENTITY);
    spec.deal[0] = DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![5; 10],
        face_up_tail: 5,
    };
    let transfer = &mut spec.rules[0];
    transfer.max_run = MaxRun::UnlimitedWithEmptyBuffers;
    transfer.run.rank = RankStep::DescendingWrap;
    transfer.onto.rank = RankStep::DescendingWrap;
    spec.collect
        .as_mut()
        .expect("Spider collects runs")
        .link
        .rank = RankStep::DescendingWrap;
    spec.deal_row = Some(DealRowRule {
        to: ZoneRole::Tableau,
        require_no_empty: false,
        width: DealRowWidth::OccupiedOnly,
        per_pile: 1,
    });
    finish_variant(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, grounds_for_a_divorce, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Spider,
    rules: RuleText {
        summary: "Wrap ranks through Ace and King, and deal to occupied columns only.",
        layout: "Two decks; all five cards in each of the ten columns start face up. The other 54 make up the stock.",
        stock: "Deal a card to each occupied column from left to right, or just to the first column if all are empty. Stop when the stock runs out. No redeal.",
        tip: "Keep a gap available for sorting; dealing does not fill it when another column holds a card.",
        objective: "Clear eight complete suited 13-card runs; any starting rank is allowed.",
        moves: &[
            "Build down regardless of suit, including King on Ace. Ordinary group moves take exposed cards in one suit.",
            "Move a mixed-suit descending sequence, including King on Ace, when spare columns let you move its suited packets separately.",
            "Use a movable card or suited group to fill a gap.",
            "A continuous 13-card run in one suit clears automatically, even if it wraps.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["runs", "two decks", "stock rows"],
    navigation: Navigation::Piles,
});
