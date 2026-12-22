use std::sync::Arc;

use super::builders::base;
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameId, GameSpec, RankStep, ZoneRole};
use crate::{Rank, Suit};

pub const DEUCES: &str = "deuces";

pub fn deuces() -> Arc<GameSpec> {
    let mut spec = base();
    spec.id = GameId::new(DEUCES);
    spec.title = "Deuces".into();
    for (foundation, suit) in spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == ZoneRole::Foundation)
        .zip(Suit::ALL.into_iter().cycle())
    {
        foundation.fixed_suit = Some(suit);
    }
    spec.deal = vec![
        DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Two,
        },
        DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto.rank = RankStep::AscendingWrap;
            rule.empty = EmptyAccepts::Rank(Rank::Two);
        }
    }
    spec.validate().expect("built-in Deuces rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::new(DEUCES, deuces, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Deuces",
    family: Family::Other,
    rules: RuleText {
        summary: "Build eight suited foundations from Two through King, then Ace.",
        layout: "Two decks. Each suit has two home piles, each seeded with a Two. Ten tableau columns start with one card each.",
        stock: "Draw one card at a time to the waste. Its top card is playable and there is no redeal.",
        tip: "There are two home piles for each suit. Both are available when they show the same next rank.",
        objective: "Move all 104 cards to the eight foundations, ending each with an Ace.",
        moves: &[
            "Move one top card at a time. On the tableau, build down one rank in the same suit.",
            "Any exposed single card can fill an empty column.",
            "On each foundation, build up in suit from Two through King, and place the Ace last.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["le deux", "two decks", "twos home", "draw one", "no redeal"],
    navigation: Navigation::Piles,
});
