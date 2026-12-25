use super::trusty_twelve::trusty;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("up-and-up", "Up and Up", None);

pub fn up_and_up() -> Arc<GameSpec> {
    let up = Link::ANY.step(RankStep::AscendingWrap);
    let mut spec = trusty(IDENTITY, 10, up);
    let next = &mut spec.zones[10];
    *next = ZoneSpec::new("next", Reserve, Layout::Pile, (0, 0));
    spec.deal[1] = DealStep::OpenTails {
        role: Reserve,
        columns: vec![(42, 1)],
    };
    spec.flip_exposed = true;
    spec.rules
        .push(MoveRule::single(Reserve, Tableau, up, EmptyAccepts::None));
    spec.refill = Some(RefillRule::one(Reserve, Tableau));
    spec.win = WinRule::ZonesEmpty(Reserve);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, up_and_up, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Ten piles built up and round, with the next card always in sight.",
        layout: "Ten open cards start the piles. The other 42 cards form a pile with its top card open.",
        objective: "Bring all cards to the ten piles. There are no foundations.",
        stock: "There is no stock. The top card of the pile above the others is open and can be played.",
        moves: &[
            "Build the ten piles up by rank, whatever the suits. An Ace goes on a King.",
            "Only the top card of a pile can move, one at a time.",
            "An emptied pile is filled at once with the open card.",
        ],
        tip: "The open card may go on a pile, or wait to fill a gap. Fill a gap with it when it fits nowhere.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["automatic refills", "ten piles", "ace on king", "no foundation"],
});
