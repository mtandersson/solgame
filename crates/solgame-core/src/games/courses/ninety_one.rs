use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("ninety-one", "Ninety-One", None);

pub fn ninety_one() -> Arc<GameSpec> {
    let mut spec = GameSpec::named(IDENTITY);
    spec.zones = ZoneSpec::columns(13).collect();
    spec.zones
        .push(ZoneSpec::new("discard", Discard, Layout::Pile, (12, 0)));
    spec.deal = vec![DealStep::open(Tableau, vec![4; 13])];
    let any = Link::ANY.step(RankStep::Any);
    spec.rules = vec![MoveRule::single(Tableau, Tableau, any, EmptyAccepts::Any)];
    spec.course = Some(Course::Totals);
    spec.win = WinRule::AllCardsIn(Discard);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ninety_one, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Bring thirteen top cards to a total of 91, four times.",
        layout: "Thirteen open columns of four cards.",
        objective: "Remove all 52 cards, thirteen at a time.",
        stock: "All cards are dealt. There is no stock and no redeal.",
        moves: &[
            "The top card of a column may move to any other column, whatever lies there, or to an empty one.",
            "As soon as all thirteen columns hold cards and their top cards add up to 91, those cards leave the table. A Jack counts 11, a Queen 12 and a King 13.",
        ],
        tip: "Ace to King add up to exactly 91. So do many other sets: only the total counts.",
    },
    difficulty: Difficulty::Easy,
    tags: &["sum 91", "all cards open", "no stock"],
});
