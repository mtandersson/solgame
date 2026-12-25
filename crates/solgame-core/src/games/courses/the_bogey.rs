use super::builders::line;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("the-bogey", "The Bogey", None);

pub fn the_bogey() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Discard, Tableau, Waste};
    let single =
        |name: String, role, x| ZoneSpec::new(name, role, Layout::Pile, (x, 0)).capacity(1);
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        single("waste".into(), Waste, 1),
        ZoneSpec::new("discard", Discard, Layout::Pile, (8, 0)),
    ];
    zones.extend((0..5).map(|i| {
        let hand = single(format!("cell{}", i + 1), Cell, 2 + i);
        // The forced card goes first.
        hand.blocked_by(vec![ZoneId(1)])
    }));
    zones.extend(ZoneSpec::columns(12));
    let lower = |from| {
        let rule = line(from, Tableau, RankStep::Lower, EmptyAccepts::Any);
        let suited = Link {
            suit: SuitRule::Same,
            ..rule.onto
        };
        MoveRule {
            onto: suited,
            ..rule
        }
    };
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::OneEach {
                role: Cell,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: vec![
            lower(Cell),
            lower(Waste),
            line(Cell, Discard, RankStep::Any, EmptyAccepts::Any),
        ],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Unlimited,
        }),
        course: Some(Course::ForcedCard),
        win: WinRule::AllCardsIn(Tableau),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, the_bogey, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Play from a hand of five, and keep a place for the card the Bogey gives you.",
        layout: "You get a hand of five open cards. Twelve columns are empty, and the other 47 cards are the stock.",
        objective: "Bring all 52 cards to the twelve columns.",
        stock: "Press the stock to turn the Bogey's card. When you have played it, your hand is filled up to five cards. An empty stock is made again from the discard pile, shuffled.",
        moves: &[
            "A card can go to an empty column, or on any higher card of its suit. Gaps between the ranks are allowed.",
            "A card of your hand can also go to the discard pile, or stay in your hand.",
            "The card on the waste is the Bogey's. It must go to a column before you do anything else. If it fits nowhere, the game is lost.",
            "Cards never leave the columns.",
        ],
        tip: "Discard low cards early and start the columns with high ones. Keep an empty column for as long as you can, since any card of the Bogey fits there.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["hand of five", "unlimited redeals", "twelve columns"],
    navigation: Navigation::Piles,
});
