use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("camelot", "Camelot", None);

/// The court cards that may not lie in this place.
fn not_here((column, row): (u8, u8)) -> &'static [Rank] {
    use Rank::{Jack, King, Queen};
    let edge = |at| at == 0 || at == 3;
    match (edge(column), edge(row)) {
        (true, true) => &[Jack, Queen],
        (false, true) => &[Jack, King],
        (true, false) => &[Queen, King],
        (false, false) => &[Jack, Queen, King],
    }
}

pub fn camelot() -> Arc<GameSpec> {
    use ZoneRole::{Discard, Stock, Tableau, Waste};
    let mut zones: Vec<_> = (0..16)
        .map(|i| {
            let at = (i % 4, i / 4);
            let mut place = ZoneSpec::new(format!("place{}", i + 1), Tableau, Layout::Pile, at);
            place.empty_override = Some(EmptyAccepts::AllBut(not_here(at)));
            place.capacity(1)
        })
        .collect();
    zones.push(ZoneSpec::stock((4, 0)));
    zones.push(ZoneSpec::new("waste", Waste, Layout::Pile, (4, 1)).capacity(1));
    zones.push(ZoneSpec::new("discard", Discard, Layout::Pile, (4, 2)));
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::OneEach {
                role: Waste,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: vec![MoveRule {
            from: Waste,
            to: Tableau,
            max_run: MaxRun::One,
            run: Link::ANY,
            onto: Link {
                rank: RankStep::Never,
                ..Link::ANY
            },
            empty: EmptyAccepts::Any,
        }],
        refill: Some(RefillRule {
            count: 1,
            from: Stock,
            to: Waste,
            fallback: None,
        }),
        pair: Some(PairRule {
            matching: PairMatch::Sum(10),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::Ten),
            from: vec![Tableau],
            to: Discard,
        }),
        removes_when_full: true,
        win: WinRule::CountIn {
            role: Discard,
            count: 40,
        },
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, camelot, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Even),
        activation: Activation::SelectThenPlace,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Fill a square, clear the tens out of it, and seat the court round the edge.",
        layout: "A square of four by four empty places. The next card lies open below the stock. The corners are marked for the Kings, the middle of the top and bottom rows for the Queens and the middle of the sides for the Jacks.",
        objective: "Remove the 40 cards from Ace to 10, so that only the court cards are left, each in its place.",
        stock: "The stock turns up the next card as soon as you have placed one.",
        moves: &[
            "Put the open card in an empty place. It stays there until it is removed.",
            "A King may only go to a corner, a Queen to the middle of the top or bottom row, and a Jack to the middle of the left or right side. All other cards may go anywhere.",
            "Once the square is full, remove a 10 alone, or two cards that add up to 10, such as 3 and 7 or two Fives.",
            "Remove as many as you like. After you place the next card, the square must be full again before you can remove more.",
            "If the open card has no place left, the game is over.",
        ],
        tip: "Fill the four places in the centre first and keep the edge free for the court. When the square is full, clear the edge before the centre.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum 10", "grid", "court cards"],
    navigation: Navigation::Piles,
});
