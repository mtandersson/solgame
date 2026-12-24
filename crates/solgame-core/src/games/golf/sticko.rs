use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sticko", "Sticko", None);

pub fn sticko() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Stock};
    let mut spec = GameSpec::named(IDENTITY);
    spec.left_out = SHORT_DECK.into();
    spec.zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("foundation1", Foundation, Layout::Pile, (2, 0)).capacity(32),
    ];
    spec.zones.extend((0..16).map(|i| {
        ZoneSpec::new(
            format!("hand{}", i + 1),
            Reserve,
            Layout::Pile,
            (i % 8, 1 + i / 8),
        )
        .capacity(1)
    }));
    spec.deal = vec![
        DealStep::OneEach {
            role: Reserve,
            face_up: true,
        },
        DealStep::OneEach {
            role: Foundation,
            face_up: true,
        },
        DealStep::REST,
    ];
    spec.rules = vec![MoveRule {
        from: Reserve,
        to: Foundation,
        max_run: MaxRun::One,
        run: Link::ANY,
        onto: Link {
            rank: RankStep::UpInSuitOrDownInColour,
            ..Link::ANY
        },
        empty: EmptyAccepts::None,
    }];
    spec.refill = Some(RefillRule {
        count: 1,
        from: Stock,
        to: Reserve,
        fallback: None,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sticko, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        activation: Activation::PlayOnClick,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Play 32 cards in one chain from a hand of sixteen.",
        layout: "The deck has only the ranks from Seven to Ace. Sixteen open cards are your hand, one card starts the foundation, and the other 15 are the stock.",
        objective: "Bring all 32 cards onto one foundation.",
        moves: &[
            "A card fits if it is one rank higher in the same suit.",
            "It also fits if it is one rank lower in the other suit of the same colour.",
            "Or it has the same rank and the other colour. King and Ace are neighbours, and so are Ace and Seven.",
        ],
        tip: "Only four cards ever fit on another one. Play first the cards that have few others left to follow.",
        stock: "The next card of the stock takes the place of each card you play. When the stock is empty, places stay empty.",
    },
    difficulty: Difficulty::Hard,
    tags: &["32 cards", "one foundation", "hand of sixteen"],
    navigation: Navigation::Piles,
});
