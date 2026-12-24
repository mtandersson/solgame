use super::builders::{layers, COVERED, DESKTOP, DROP};
use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("love-a-duck", "Love a Duck", None);

pub fn love_a_duck() -> Arc<GameSpec> {
    let table = Table {
        opening: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: [vec![1; 19], vec![3; 11]].concat(),
            face_up_tail: 3,
        }],
        run: Link::ANY,
        ..Table::new(1, 30, Feed::Nothing)
    };
    layers(IDENTITY, &[9, 10, 11], table).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, love_a_duck, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Yukon,
    rules: RuleText {
        summary: "Yukon with all cards open, on a wall that has to be taken down.",
        layout: "All cards lie open. Three rows of nine, ten and eleven cards cover each other, and each card of the front row has two more cards on it.",
        stock: "All cards are dealt. There is no stock and no redeal.",
        moves: &[
            "Build the foundations up in suit from Ace to King.",
            "Build the columns down in alternating colours. Any open card can be moved together with all cards on it, whatever their order.",
            COVERED,
            DROP,
            "A King, with all cards on it, can go to an empty place in the back row. The other places stay empty.",
        ],
        tip: "You can see every card, so plan backwards from the Aces and Twos in the back rows. Every column that you empty in front opens the wall.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["yukon style", "overlapping", "drop down", "all cards open"],
    navigation: Navigation::Piles,
});
