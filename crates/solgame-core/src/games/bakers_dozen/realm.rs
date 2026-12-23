use std::sync::Arc;

use super::classic::bakers_dozen;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, RankStep, SuitRule,
    ZoneRole, ZoneSpec,
};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("realm", "Realm", None);
pub const REALM: &str = IDENTITY.key;

pub fn realm() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let mut game = bakers_dozen();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.zones
        .retain(|zone| zone.role != Tableau || zone.grid.0 < 8);
    spec.zones
        .extend(Suit::ALL.into_iter().enumerate().map(|(i, suit)| {
            ZoneSpec::new(
                format!("descending{}", i + 1),
                Foundation,
                Layout::Pile,
                (i as u8 + 4, 0),
            )
            .capacity(13)
            .fixed_suit(suit)
            .empty_override(EmptyAccepts::Rank(Rank::King))
            .onto_override(Link {
                rank: RankStep::Descending,
                suit: SuitRule::Same,
                colour: ColourRule::Any,
            })
        }));
    spec.deal = vec![DealStep::Heights {
        role: Tableau,
        heights: vec![7, 7, 7, 7, 6, 6, 6, 6],
        face_up_tail: 7,
    }];
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Tableau) {
        rule.onto.rank = RankStep::Adjacent;
        rule.onto.colour = ColourRule::Alternating;
    }
    spec.validate().expect("valid Realm");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, realm, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Build in both directions and send cards to either end of each suit.",
        layout: "Four open columns of seven cards followed by four open columns of six.",
        stock: "All cards start on the table; there is no stock.",
        tip: "A middle rank can fit either home as the two ends of its suit approach.",
        objective: "Move all 52 cards to the eight suited foundations, four rising from Ace and four falling from King.",
        moves: &[
            "Move one card onto an adjacent rank of the opposite colour, up or down. Ace and King do not touch.",
            "A vacant column cannot be refilled.",
            "The first four foundations start at Ace and build up in suit. The last four start at King and build down in suit. Foundation cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["open tableau", "two foundation directions"],
    navigation: Navigation::Piles,
});
