//! Clock Solitaire: thirteen piles of four, face down. Turn the top card of the
//! active pile and slip it under the pile of its rank; the pile that took it is
//! active next. You win when every card is face up before the fourth king.

use std::sync::Arc;

use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, Grid, Navigation, RuleText,
};
use crate::engine::{ClockRule, DealStep, GameId, GameSpec, Layout, WinRule, ZoneRole, ZoneSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("clock", "Clock", None);
pub const CLOCK: &str = IDENTITY.key;

pub fn clock() -> Arc<GameSpec> {
    // Zone `rank - 1` takes that rank: twelve hours, then the kings in the middle.
    let names = [
        "ace", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "jack",
        "queen", "kings",
    ];
    let zones = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let (x, y) = if i == 12 {
                (3, 1)
            } else {
                (i as u8 % 6, (i as u8 / 6) * 2)
            };
            ZoneSpec::new(*name, ZoneRole::Tableau, Layout::Pile, (x, y))
        })
        .collect();
    let spec = GameSpec {
        id: GameId::new(IDENTITY.key),
        title: IDENTITY.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![DealStep::BatchEach {
            role: ZoneRole::Tableau,
            count: 4,
            face_up: false,
        }],
        rules: Vec::new(),
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        flip_exposed: false,
        compaction: None,
        refill: None,
        reach: None,
        clock: Some(ClockRule {
            role: ZoneRole::Tableau,
        }),
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        win: WinRule::AllFaceUp,
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, clock, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Dial),
        activation: Activation::Forced,
        fan_all: true,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Turn cards around a clock face and find the kings last. Pure luck.",
        layout: "Thirteen piles of four face-down cards: twelve around the clock for Ace to Queen, and one in the middle for the kings.",
        tip: "There is nothing to decide. Each move is forced, so just play it out.",
        objective: "Turn every card face up before the fourth king appears.",
        moves: &[
            "Turn the top card of the middle pile and slide it face up under the pile of its rank.",
            "Then turn the top face-down card of that pile and repeat.",
            "The game is lost when the fourth king is turned with cards still face down.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["luck", "no decisions", "no stock"],
    navigation: Navigation::Piles,
}).also_called(&["Sundial"]);
