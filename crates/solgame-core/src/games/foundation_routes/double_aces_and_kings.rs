use std::sync::Arc;

use super::aces_and_kings::aces_and_kings;
use super::builders::{home, link};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, Layout, RankStep, SuitRule, ZoneRole, ZoneSpec};
use crate::games::large::{enlarge, finish};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("double-aces-and-kings", "Double Aces and Kings", None);

pub fn double_aces_and_kings() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau};
    let mut spec = enlarge(aces_and_kings(), IDENTITY, 4, 8);
    // Unlike in the other large games, a card may go from one home to another.
    spec.rules = aces_and_kings().rules.clone();
    spec.zones
        .retain(|zone| !matches!(zone.role, Foundation | Reserve));
    spec.zones.extend((0..16).map(|i| {
        let (base, step) = if i < 8 {
            (Rank::Ace, RankStep::Ascending)
        } else {
            (Rank::King, RankStep::Descending)
        };
        home(i, base, link(step, SuitRule::Any), 13, (i as u8, 0))
    }));
    spec.zones.extend((0..4).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            Reserve,
            Layout::FanDown,
            (i, 1),
        )
        .capacity(13)
    }));
    for slot in spec.zones.iter_mut().filter(|zone| zone.role == Tableau) {
        slot.capacity = Some(1);
    }
    spec.deal = vec![
        DealStep::Heights {
            role: Reserve,
            heights: vec![13; 4],
            face_up_tail: 13,
        },
        DealStep::OneEach {
            role: Tableau,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_aces_and_kings, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Aces and Kings with four decks and twice as many foundations.",
        layout: "Four open reserves of thirteen cards and eight slots with one card each. The sixteen foundations start empty, and the other 148 cards form the stock.",
        stock: "Turn one card at a time onto the waste. The stock also fills empty slots at once while it lasts. There is no redeal.",
        tip: "Where a rising and a falling foundation meet, moving a card across can open the rank you need.",
        objective: "Move all 208 cards to the sixteen foundations.",
        moves: &[
            "The eight foundations on the left go up from Ace, the eight on the right go down from King. Suits do not matter.",
            "The top card of a reserve, a slot, the waste or another foundation can go to a foundation that takes it.",
            "A slot holds one card. Once the stock is empty, any available card can fill an empty slot.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "bidirectional homes", "foundation transfers"],
    navigation: Navigation::Piles,
});
