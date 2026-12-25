use super::builders::{one_at_a_time, with_side_piles};
use crate::games::klondike::table::{play_from_reserves, Table, SAME_SUIT};
use crate::games::prelude::*;
use ZoneRole::Reserve;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("interment", "Interment", None);

pub fn interment() -> Arc<GameSpec> {
    let table = Table {
        onto: SAME_SUIT,
        run: SAME_SUIT,
        refill: true,
        ..one_at_a_time(1)
    };
    let mut spec = with_side_piles(table, IDENTITY, 104);
    let tomb = ZoneId(spec.zones.len() as u16);
    spec.zones.extend((0..6).map(|i| {
        let name = format!("reserve{}", i + 1);
        ZoneSpec::new(name, Reserve, Layout::Pile, (22, 4 * i))
    }));
    for open in &mut spec.zones[tomb.index() + 1..] {
        open.refilled_by = vec![tomb];
    }
    let columns = [vec![(13, 0)], vec![(1, 1); 5]].concat();
    let role = Reserve;
    spec.deal.insert(0, DealStep::OpenTails { role, columns });
    play_from_reserves(&mut spec);
    spec.flip_exposed = false;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, interment, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Five open cards guard a buried pile of thirteen, and the stock must go on three side piles.",
        layout: "A hidden pile of thirteen cards lies above five open cards. Eight columns hold one open card each. Three side piles beside them are empty. The other 78 cards are the stock.",
        stock: "Turn up one card. It has to be played or put on a side pile before the next one can be turned up. There is no redeal.",
        moves: &[
            "Build the columns down in suit, one card at a time.",
            "An empty column takes the card on the waste at once, or the next card of the stock. When both have run out, any card can fill it from the waste or a side pile.",
            "The five open cards can go to the columns and the foundations. A card from the hidden pile takes the place of each one that leaves.",
            "Any card from the waste can go on a side pile. Only the top card of a side pile can be played, and it never goes to another one.",
        ],
        tip: "Clear a side pile whenever you can: it is the only place for the cards that fit nowhere.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "three side piles", "same suit", "buried cards"],
    navigation: Navigation::Piles,
});
