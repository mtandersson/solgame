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

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("racing-aces", "Racing Aces", None);

pub fn racing_aces() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau};
    let mut spec = enlarge(aces_and_kings(), IDENTITY, 3, 6);
    // Unlike in the other large games, a card may go from one home to another.
    spec.rules = aces_and_kings().rules.clone();
    spec.zones
        .retain(|zone| !matches!(zone.role, Foundation | Reserve));
    spec.zones.extend((0..16).map(|i| {
        let (base, step, size) = match i / 4 {
            0 => (Rank::Ace, RankStep::Ascending, 13),
            1 => (Rank::Six, RankStep::Descending, 6),
            2 => (Rank::Seven, RankStep::Ascending, 7),
            _ => (Rank::King, RankStep::Descending, 13),
        };
        home(i, base, link(step, SuitRule::Any), size, (i as u8, 0))
    }));
    spec.zones.extend((0..3).map(|i| {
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
            heights: vec![13; 3],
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, racing_aces, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Four kinds of foundations race to take the cards of three decks.",
        layout: "Three open reserves of thirteen cards and six slots with one card each. The sixteen foundations start empty, and the other 111 cards form the stock.",
        stock: "Turn one card at a time onto the waste. The stock also fills empty slots at once while it lasts. There is no redeal.",
        tip: "Sixes and Sevens start foundations too, so bring them out early to give the middle ranks somewhere to go.",
        objective: "Move all 156 cards to the sixteen foundations.",
        moves: &[
            "From the left, four foundations go from Ace up to King, four from Six down to Ace, four from Seven up to King and four from King down to Ace. Suits do not matter.",
            "The top card of a reserve, a slot, the waste or another foundation can go to a foundation that takes it.",
            "A slot holds one card. Once the stock is empty, any available card can fill an empty slot.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "bidirectional homes", "foundation transfers"],
    navigation: Navigation::Piles,
});
