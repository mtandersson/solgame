use super::builders::link;
use super::two_way::{finished, kind, onto_columns, piles_at, table, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("regal-family", "Regal Family", None);

pub fn regal_family() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let down = |count| {
        let mut kind = kind(count, Rank::Ten, RankStep::DescendingWrap, 13).empty();
        kind.suits = [Suit::Clubs, Suit::Hearts, Suit::Spades].repeat(count);
        kind
    };
    let diamonds = |first, step| {
        let mut kind = kind(1, first, step, 13).empty();
        kind.suits = vec![Suit::Diamonds];
        kind
    };
    let kinds = [
        down(2),
        diamonds(Rank::Ace, RankStep::Ascending),
        diamonds(Rank::Jack, RankStep::DescendingWrap),
    ];
    let mut spec = table(IDENTITY, 2, Supply::Rows, kinds);
    let above = (1..9).map(|x| (x, 0));
    let below = (1..9).rev().map(|x| (x, 3));
    let ring = above
        .chain([(8, 1), (8, 2)])
        .chain(below)
        .chain([(1, 2), (1, 1)]);
    piles_at(&mut spec, ring, 1);
    let places = [
        (3, 1),
        (4, 1),
        (5, 1),
        (3, 2),
        (4, 2),
        (5, 2),
        (6, 1),
        (6, 2),
    ];
    let homes = spec.zones_of(Foundation);
    for (home, place) in homes.into_iter().zip(places) {
        spec.zones[home.index()].grid = place;
    }
    spec.rules.push(onto_columns(
        Tableau,
        link(RankStep::Adjacent, SuitRule::Same),
        EmptyAccepts::None,
    ));
    spec.builds_last = true;
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, regal_family, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Twenty piles in a ring, and foundations that end with the court cards on top.",
        layout: "Twenty piles in a ring hold one open card each. The eight foundations inside it start empty, and the other 84 cards are the stock.",
        objective: "Bring all cards to the foundations. Two for each of clubs, hearts and spades go down in suit from the Ten, with the King after the Ace, and end with the Jack. One for diamonds goes up from the Ace to the King, the other down from the Jack to the Queen.",
        stock: "Press the stock to deal one open card to each of the twenty piles. The last deal has only four cards. There is no redeal.",
        moves: &[
            "The top card of each pile can go to a foundation.",
            "Once the stock is empty, single cards can also move from pile to pile, up or down in suit by one rank. Ace and King are not neighbours, and an empty pile stays empty.",
        ],
        tip: "Do not empty piles in a hurry at the end. A pile without cards is lost, and you need places to turn round a row of cards that lies the wrong way.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "ring", "no redeal"],
    navigation: Navigation::Piles,
});
