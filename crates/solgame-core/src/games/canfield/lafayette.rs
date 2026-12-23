use std::sync::Arc;

use super::builders::finish;
use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, RankStep, SuitRule,
    ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lafayette", "Lafayette", None);

pub fn lafayette() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(canfield());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.zones.retain(|zone| zone.role != ZoneRole::Foundation);
    spec.zones.extend((0..8).map(|i| {
        let (base, rank) = if i < 4 {
            (Rank::Ace, RankStep::Ascending)
        } else {
            (Rank::King, RankStep::Descending)
        };
        ZoneSpec::new(
            format!("foundation{}", i + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (i, 0),
        )
        .capacity(13)
        .empty_override(EmptyAccepts::Rank(base))
        .onto_override(Link {
            rank,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        })
    }));
    spec.deal.retain(|step| {
        !matches!(
            step,
            DealStep::Heights {
                role: ZoneRole::Foundation,
                ..
            }
        )
    });
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.onto.rank = RankStep::Descending;
            rule.empty = EmptyAccepts::Rank(Rank::Seven);
            if rule.from == ZoneRole::Tableau {
                rule.run.rank = RankStep::Descending;
            }
        }
    }
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    lafayette,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Canfield with foundations that build up from the Aces and down from the Kings.",
            layout: "Thirteen cards form the reserve and four cards start the columns. The other 35 cards are the stock, and the eight foundations start empty.",
            objective: "Play all 52 cards to eight foundations: four build up from the Aces and four down from the Kings, each in a single suit.",
            tip: "Each suit meets somewhere in the middle. Let the high cards go down from the King when the low ones are buried, or the other way round.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["reserve", "up and down", "draw three"],
        navigation: Navigation::Piles,
    },
);
