use super::simple_simon::simple_simon;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("simple-simon-ii", "Simple Simon II", None);

pub fn simple_simon_ii() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(simple_simon());
    spec.rename(IDENTITY);
    let collect = spec.collect.as_mut().expect("whole runs go home");
    let links = spec
        .rules
        .iter_mut()
        .flat_map(|rule| [&mut rule.run, &mut rule.onto]);
    for link in links.chain([&mut collect.link]) {
        link.rank = RankStep::DescendingWrap;
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, simple_simon_ii, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Spider,
    rules: RuleText {
        summary: "Simple Simon in which a King goes on an Ace.",
        layout: "The whole deck lies open in ten columns: three of eight cards, and then one card fewer in each column down to a single card.",
        objective: "Bring together all thirteen cards of a suit in order, from any rank down and round from Ace to King. Each finished run leaves the columns by itself.",
        stock: "There is no stock. All cards are on the table.",
        moves: &[
            "Build the columns down, whatever the suits. A King goes on an Ace.",
            "Cards of one suit in sequence move together. Any card or run can fill an empty column.",
        ],
        tip: "A run may start at any rank. Find the suit whose cards already lie closest to one circle.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["open information", "round the corner", "complete runs"],
});
