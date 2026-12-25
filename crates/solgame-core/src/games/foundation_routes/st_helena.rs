use super::builders::link;
use super::two_way::{finished, kind, onto_columns, piles_at, table, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("st-helena", "St. Helena", None);

pub fn st_helena() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    // The Kings lie above the Aces.
    let kinds = [
        kind(1, Rank::King, RankStep::Descending, 13),
        kind(1, Rank::Ace, RankStep::Ascending, 13),
    ];
    let mut spec = table(IDENTITY, 2, Supply::None, kinds);
    // Round the foundations, from the place above the first King.
    let above = (1..5).map(|x| (x, 0));
    let below = (1..5).rev().map(|x| (x, 3));
    let ring = above
        .chain([(5, 1), (5, 2)])
        .chain(below)
        .chain([(0, 2), (0, 1)]);
    piles_at(&mut spec, ring, 8);
    spec.zones.push(ZoneSpec::stock((7, 0)));
    let columns = spec.zones_of(Tableau);
    let homes = spec.zones_of(Foundation);
    for (at, home) in homes.into_iter().enumerate() {
        let far = if at < 4 {
            &columns[6..10]
        } else {
            &columns[..4]
        };
        let home = &mut spec.zones[home.index()];
        home.grid = (1 + at as u8 % 4, 1 + at as u8 / 4);
        home.closed_to = Some(ClosedTo {
            piles: far.to_vec(),
            until: ClosedUntil::Redeal,
        });
    }
    spec.rules.push(onto_columns(
        Tableau,
        link(RankStep::Adjacent, SuitRule::Any),
        EmptyAccepts::None,
    ));
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![8; 12],
        order: GatherOrder::RowsFromTop,
        cells: false,
        shuffled: false,
        with_stock: false,
        faces: GatherFaces::Open,
        first: None,
    });
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, st_helena, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Exiled piles around two rows of foundations, where each side serves its own row at first.",
        layout: "One King of each suit starts the upper row of foundations, and one Ace of each suit the lower row. Twelve piles of eight open cards lie around them.",
        objective: "Bring all cards to the foundations: the upper row down in suit from the King, the lower row up in suit from the Ace.",
        stock: "All cards are dealt. When you are stuck, press the empty stock to gather the piles, the last one first, and deal them round again without a shuffle. You can do that twice.",
        moves: &[
            "The top card of a pile can go to a foundation or to another pile, up or down by one rank whatever the suits. Ace and King are not neighbours, and an empty pile stays empty.",
            "Before the first redeal the four piles above the foundations only serve the upper row, and the four piles below only the lower row. The four piles at the sides serve both.",
        ],
        tip: "Before you redeal, bring neighbours in rank together. They stay close to each other when the piles are dealt again.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up or down", "two redeals", "all cards dealt"],
    navigation: Navigation::Piles,
})
.also_called(&["Napoleon's Favorite", "Washington's Favorite"]);
