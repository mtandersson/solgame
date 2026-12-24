use std::sync::Arc;

use super::crescent::aces_and_kings;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameSpec, Layout, Link, MaxRun, RankStep, RefillRule,
    Rotation, SuitRule, Turned, ZoneRole, ZoneSpec,
};
use crate::games::freecell::table::Table;
use crate::games::large::finish;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rainbow-fan", "Rainbow Fan", None);

pub fn rainbow_fan() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Tableau};
    let mut spec = Table {
        deal: vec![
            DealStep::BatchEach {
                role: Tableau,
                count: 3,
                face_up: true,
            },
            DealStep::Rest {
                role: Stock,
                face_up: false,
            },
        ],
        build: Link {
            rank: RankStep::Adjacent,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        ..Table::new(2, 20, 0)
    }
    .spec(IDENTITY);
    aces_and_kings(&mut spec);
    let columns = spec.zones.iter_mut().filter(|zone| zone.role == Tableau);
    for (column, zone) in (0..).zip(columns) {
        zone.grid = (column % 10, 1 + column / 10);
    }
    let homes = spec.zones.iter_mut().filter(|zone| zone.role == Foundation);
    for (home, zone) in (2..).zip(homes) {
        zone.grid = (home, 0);
    }
    spec.zones
        .push(ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)));
    spec.refill = Some(RefillRule {
        count: 3,
        from: Stock,
        to: Tableau,
        fallback: None,
    });
    spec.rotations = Some(Rotation {
        times: 3,
        moves: Turned::TopToBottom,
    });
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, rainbow_fan, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Build up or down in suit on twenty fans, and three times put all the top cards at the bottom.",
        layout: "One Ace and one King of every suit start the eight foundations. Twenty open fans have three cards each, and the other 36 cards are the stock.",
        tip: "A turn uncovers the second card of every fan. Clear short fans first, since each one brings three new cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "fans", "three turns"],
    navigation: Navigation::Piles,
});
