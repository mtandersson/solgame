use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("kings-audience", "King's Audience", None);

pub fn kings_audience() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Tableau, Waste};
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("waste", Waste, Layout::Pile, (1, 0)),
    ];
    // The King and Queen of each suit, and then everything below them.
    zones.extend((0..8).map(|i| {
        let name = format!("foundation{}", i + 1);
        ZoneSpec::new(name, Foundation, Layout::Pile, (2 + i, 0))
            .fixed_suit(Suit::ALL[usize::from(i % 4)])
            .capacity(if i < 4 { 2 } else { 11 })
    }));
    zones.extend((0..16).map(|i| {
        let name = format!("tableau{}", i + 1);
        ZoneSpec::new(name, Tableau, Layout::Pile, (1 + i % 8, 1 + i / 8)).capacity(1)
    }));
    let down = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::OneEach {
                role: Tableau,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: [Tableau, Waste]
            .map(|from| MoveRule {
                from,
                to: Foundation,
                max_run: MaxRun::One,
                run: down,
                onto: down,
                empty: EmptyAccepts::None,
            })
            .to_vec(),
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        pair: Some(PairRule {
            matching: PairMatch::CourtInSuit,
            reach: PairReach::Any,
            single: SingleRemoval::Never,
            from: vec![Tableau, Waste],
            to: Foundation,
        }),
        refill: Some(RefillRule {
            count: 1,
            from: Waste,
            to: Tableau,
            fallback: Some(Stock),
        }),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, kings_audience, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        activation: Activation::SelectThenPlace,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Kings bring their Queens to the audience, and Jacks bring their Aces.",
        layout: "Sixteen open cards wait in the antechamber. The other 36 cards are the stock. Eight foundations are empty: four for a King with his Queen, and four for a Jack with everything below him.",
        objective: "Bring all 52 cards to the foundations. In each suit the King and Queen lie together, and the Jack, on the Ace, starts a pile that goes down to the Two.",
        stock: "Press the stock to turn one card. There is no redeal.",
        moves: &[
            "Select a King and a Queen, or a Jack and an Ace, of the same suit. They go home together. The top card of the waste can be one of them.",
            "The Ten to the Two go home one at a time, down in suit on the Jack.",
            "Nothing is built in the antechamber. Every place that becomes empty is filled at once from the waste, or from the stock if the waste is empty.",
        ],
        tip: "Both cards of a pair must be in sight at the same time. Before you turn a card, see which covered cards the waste already holds.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["court cards", "pairs", "antechamber", "no redeal"],
    navigation: Navigation::Piles,
})
.also_called(&["Queen's Audience"]);
