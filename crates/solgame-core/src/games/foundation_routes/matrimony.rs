use super::two_way::{finished, kind, piles_at, table, Kind, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("matrimony", "Matrimony", None);

pub fn matrimony() -> Arc<GameSpec> {
    use ZoneRole::Foundation;
    let couple = |suits: &[Suit]| {
        [
            (Rank::Jack, RankStep::DescendingWrap),
            (Rank::Queen, RankStep::AscendingWrap),
        ]
        .map(|(first, step)| {
            let mut kind = kind(1, first, step, 13);
            kind.suits = suits.to_vec();
            kind
        })
    };
    // Only the first couple is dealt.
    let others = couple(&[Suit::Clubs, Suit::Hearts, Suit::Spades]).map(Kind::empty);
    let kinds = couple(&[Suit::Diamonds]).into_iter().chain(others);
    let mut spec = table(IDENTITY, 2, Supply::Rows, kinds);
    let homes = spec.zones.iter_mut().filter(|zone| zone.role == Foundation);
    for home in homes {
        let suit = home.fixed_suit.expect("in suit") as u8;
        let up = home.empty_override == Some(EmptyAccepts::Rank(Rank::Queen));
        home.grid = (2 + suit, u8::from(up));
    }
    piles_at(&mut spec, (0..16).map(|i| (i % 8, 2 + i / 8)), 1);
    spec.gather = Some(GatherRule {
        redeals: 16,
        heights: vec![1; 16],
        order: GatherOrder::OneColumn,
        cells: false,
        shuffled: false,
        with_stock: false,
        faces: GatherFaces::Open,
        first: None,
    });
    spec.deal.push(DealStep::REST);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, matrimony, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "The Jack and the Queen of diamonds open the ball, and at the end each pile is dealt out once.",
        layout: "The Jack and the Queen of diamonds start two of the eight foundations. Sixteen piles hold one open card each. The other 86 cards are the stock.",
        objective: "Bring all cards to the foundations. The upper row goes down in suit from the Jack to the Queen, the lower row up in suit from the Queen to the Jack. King and Ace are neighbours.",
        stock: "Press the stock to deal one open card to each of the sixteen piles. When it is empty, each press takes up one pile, the last one first, and deals its cards out one by one, starting at its own place. Every pile is dealt out once.",
        moves: &[
            "The top card of each pile can go to a foundation.",
            "There is no building on the piles.",
        ],
        tip: "Before you deal out a pile, play everything that fits. Look at the piles that come next, since the dealt cards will cover them.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "no building", "sixteen piles"],
    navigation: Navigation::Piles,
});
