use super::builders::link;
use super::two_way::{dealt_again, finished, onto_columns, piles_at, table, up_and_down, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("les-quatre-coins", "Les Quatre Coins", None);

pub fn les_quatre_coins() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let kinds = up_and_down().map(|kind| kind.empty());
    let mut spec = table(IDENTITY, 2, Supply::Rows, kinds);
    // Four piles on each side, between two corners.
    let left = [(1, 0), (2, 0), (2, 1), (2, 2), (2, 3), (1, 3)];
    let right = [(6, 0), (5, 0), (5, 1), (5, 2), (5, 3), (6, 3)];
    piles_at(&mut spec, left.into_iter().chain(right), 1);
    dealt_again(&mut spec, 2);
    let gather = spec.gather.as_mut().expect("just set");
    gather.order = GatherOrder::RowsFromRight;
    let columns = spec.zones_of(Tableau);
    let beside: Vec<ZoneId> = [&columns[1..5], &columns[7..11]].concat();
    let homes = spec.zones_of(Foundation);
    for (at, home) in homes.into_iter().enumerate() {
        let home = &mut spec.zones[home.index()];
        home.grid = (3 + at as u8 / 4, at as u8 % 4);
        let others = beside.iter().filter(|&&pile| pile != beside[at]);
        home.closed_to = Some(ClosedTo {
            piles: others.copied().collect(),
            until: ClosedUntil::NoStock,
        });
    }
    spec.rules.push(onto_columns(
        Tableau,
        link(RankStep::Adjacent, SuitRule::Any),
        EmptyAccepts::None,
    ));
    spec.builds_last = true;
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, les_quatre_coins, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Four corners serve every foundation, but the piles between them only their neighbour.",
        layout: "Twelve piles hold one open card each: four on the left, four on the right, and one in each corner. Between them is room for eight foundations. The other 92 cards are the stock.",
        objective: "Bring all cards to the foundations: those on the left up in suit from the Ace, those on the right down in suit from the King.",
        stock: "Press the stock to deal one open card to each of the twelve piles. When it is empty, the piles become the new stock without a shuffle. You can do that twice.",
        moves: &[
            "Any Ace or King can start its foundation.",
            "After that the top card of a corner can go to every foundation, but a pile beside the foundations only to the one next to it, for as long as the stock holds cards.",
            "Once the stock is empty, every pile can play to every foundation. Single cards can then also move from pile to pile, up or down by one rank whatever the suits. Ace and King are not neighbours, and an empty pile stays empty.",
        ],
        tip: "Sort the piles as much as you can once the stock is empty. The redeal keeps the order, so good neighbours come back together.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "corners", "two redeals"],
    navigation: Navigation::Piles,
})
.also_called(&["Four Corners", "Cornerstones", "Corner Patience"]);
