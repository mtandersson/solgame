use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    Rotation, SuitRule, Turned, ZoneRole, ZoneSpec,
};
use crate::games::freecell::table::{Table, SAME_SUIT};
use crate::games::large::finish;
use crate::{Card, Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("crescent", "Crescent", None);

/// One Ace and one King of every suit start the eight foundations: four build up
/// and four down.
pub(super) fn aces_and_kings(spec: &mut GameSpec) {
    use ZoneRole::{Foundation, Tableau};
    let bases = [Rank::Ace, Rank::King];
    let seeds: Vec<_> = bases
        .iter()
        .flat_map(|&rank| {
            Suit::ALL.map(|suit| DealStep::SpecificCard {
                role: Foundation,
                card: Card { suit, rank },
                face_up: true,
            })
        })
        .collect();
    spec.deal.splice(0..0, seeds);
    let homes = spec.zones.iter_mut().filter(|zone| zone.role == Foundation);
    for home in homes.skip(4) {
        home.empty_override = Some(EmptyAccepts::Rank(Rank::King));
        home.onto_override = Some(SAME_SUIT);
    }
    // Where two homes of a suit meet, cards pass from one to the other.
    let home = *spec
        .rules
        .iter()
        .find(|rule| (rule.from, rule.to) == (Tableau, Foundation))
        .expect("cards go home from the columns");
    spec.rules.push(MoveRule {
        from: Foundation,
        ..home
    });
}

/// Sixteen open columns of six in an arc, one Ace and one King of every suit at
/// home, and this many turns of all columns.
pub(super) fn turning(identity: BuiltinIdentity, turns: u8) -> Arc<GameSpec> {
    use ZoneRole::{Stock, Tableau};
    let deal = vec![DealStep::BatchEach {
        role: Tableau,
        count: 6,
        face_up: true,
    }];
    let mut spec = Table {
        deal,
        build: Link {
            rank: RankStep::AdjacentWrap,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        ..Table::new(2, 16, 0)
    }
    .spec(identity);
    aces_and_kings(&mut spec);
    // Always empty: it only holds the turns.
    spec.zones
        .push(ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)));
    spec.rotations = Some(Rotation {
        times: turns,
        moves: Turned::BottomToTop,
    });
    finish(spec)
}

pub fn crescent() -> Arc<GameSpec> {
    turning(IDENTITY, 3)
}

pub(super) const DESKTOP: DesktopProfile = DesktopProfile {
    board: BoardProfile::Grid(Grid::Crescent),
    ..DesktopProfile::DEFAULT
};
pub(super) const LAYOUT: &str = "One Ace and one King of every suit start the eight foundations. The other 96 cards form sixteen open fans of six, in an arc around them.";

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, crescent, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Fans,
    rules: RuleText {
        summary: "Build up or down in suit on an arc of sixteen fans, and three times bring all the bottom cards to the top.",
        layout: LAYOUT,
        tip: "Before you turn the fans, look at the bottom cards: they are the ones you get. Do not empty a fan without need, since nothing can fill it again.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "open", "both directions", "three turns", "no stock"],
    navigation: Navigation::Piles,
}).also_called(&["La Demi-Lune", "Open Crescent"]);
