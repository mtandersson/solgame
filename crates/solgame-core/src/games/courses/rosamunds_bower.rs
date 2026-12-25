use super::builders::line;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rosamunds-bower", "Rosamund's Bower", None);

pub fn rosamunds_bower() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Pyramid, Reserve, Tableau, Waste};
    let pile = |name: &str, role, at| ZoneSpec::new(name, role, Layout::Pile, at);
    // The King and Rosamund leave last.
    let last = |name, at| ZoneSpec {
        leaves_after: Some(50),
        ..pile(name, Pyramid, at).capacity(1)
    };
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        pile("cell1", Cell, (1, 0)).capacity(1),
        pile("waste1", Waste, (0, 1)),
        pile("waste2", Waste, (1, 1)),
        pile("waste3", Waste, (2, 1)),
        pile("foundation1", Foundation, (1, 2)),
        last("king", (8, 0)),
        last("queen", (5, 1)),
        pile("reserve1", Reserve, (8, 1)),
    ];
    let round = [
        (4, 0),
        (5, 0),
        (6, 0),
        (6, 1),
        (6, 2),
        (5, 2),
        (4, 2),
        (4, 1),
    ];
    zones.extend(round.into_iter().zip(1..).map(|(at, i)| {
        let name = format!("tableau{i}");
        ZoneSpec::new(name, Tableau, Layout::Pile, at).capacity(1)
    }));
    let card = |role, rank, suit| DealStep::SpecificCard {
        role,
        card: Card { rank, suit },
        face_up: true,
    };
    let mut rules = vec![line(Cell, Waste, RankStep::Any, EmptyAccepts::Any)];
    rules.extend([Cell, Waste, Tableau, Pyramid].map(|from| {
        line(
            from,
            Foundation,
            RankStep::DescendingWrap,
            EmptyAccepts::None,
        )
    }));
    let spec = GameSpec {
        zones,
        deal: vec![
            card(Foundation, Rank::Jack, Suit::Spades),
            card(Pyramid, Rank::King, Suit::Spades),
            card(Pyramid, Rank::Queen, Suit::Hearts),
            DealStep::BatchEach {
                role: Reserve,
                count: 7,
                face_up: false,
            },
            DealStep::OneEach {
                role: Tableau,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules,
        deal_row: Some(DealRowRule {
            to: Cell,
            require_no_empty: false,
            width: DealRowWidth::FirstOnly,
            per_pile: 1,
            redeals: 3,
        }),
        refill: Some(RefillRule {
            count: 1,
            from: Reserve,
            to: Tableau,
            fallback: None,
        }),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, rosamunds_bower, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Lead every guard away before the King and Fair Rosamund can meet.",
        layout: "The Jack of spades starts the only foundation. The Queen of hearts lies in the middle with eight open cards around her. The King of spades stands aside, above a face-down pile of seven guards. The other 34 cards are the stock.",
        objective: "Build the foundation down from the Jack, whatever the suits, until it holds all 52 cards. The King comes after the Ace.",
        stock: "Press the stock to turn one card, once you have placed the one before it. When the stock is empty, the three piles become the new stock, with the first pile on top. You can do that three times.",
        moves: &[
            "The card you have turned, the top card of each of the three piles and the cards around the Queen can go to the foundation.",
            "The card you have turned can also go on any of the three piles. Cards cannot move from one pile to another.",
            "A guard takes the place of each card that leaves the circle, as long as there are any.",
            "The King of spades and the Queen of hearts can only leave as the last two cards.",
        ],
        tip: "Lay the cards on the piles in the order in which you will need them back: a card that is wanted soon should not get a later one on top.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["one foundation", "three piles", "three redeals", "story"],
    navigation: Navigation::Piles,
})
.also_called(&["Rosamund"]);
