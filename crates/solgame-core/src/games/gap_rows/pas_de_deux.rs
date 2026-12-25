use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pas-de-deux", "Pas de Deux", None);

pub fn pas_de_deux() -> Arc<GameSpec> {
    let mut spec = GameSpec::named(IDENTITY);
    spec.decks = 2;
    let suits = [Suit::Clubs, Suit::Spades, Suit::Hearts, Suit::Diamonds];
    for (y, suit) in suits.into_iter().enumerate() {
        for (x, rank) in Rank::ALL.into_iter().enumerate() {
            let name = format!("grid{}", 13 * y + x + 1);
            let mut zone = ZoneSpec::new(name, Tableau, Layout::Pile, (x as u8, y as u8));
            zone.capacity = Some(1);
            zone.empty_override = Some(EmptyAccepts::Card(Card { rank, suit }));
            spec.zones.push(zone);
        }
    }
    let waste = ZoneSpec::new("waste", Waste, Layout::Pile, (13, 1));
    spec.zones.extend([ZoneSpec::stock((13, 0)), waste]);
    spec.deal = vec![
        DealStep::PackByPack,
        DealStep::one_each(Tableau),
        DealStep::one_each(Waste),
        DealStep::REST,
    ];
    spec.stock = Some(StockPolicy::new(1, Redeals::Limited(1)));
    spec.course = Some(Course::Exchanges);
    spec.win = WinRule::InPlace;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, pas_de_deux, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Even),
        activation: Activation::SelectThenPlace,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Gaps,
    rules: RuleText {
        summary: "One deck lies on the table and the other one calls the cards that may move.",
        layout: "One deck lies open in four rows of thirteen. The other one is the stock, with its first card turned.",
        objective: "Bring the table in order: clubs in the first row, then spades, hearts and diamonds, each from Ace at the left to King at the right.",
        stock: "After each exchange the next card is turned. If you do not want to move the card that was called, turn the next one yourself. The waste can be turned over once.",
        moves: &[
            "Only the card that equals the top card of the waste may move.",
            "It changes places with any card in the same row or in the same column.",
        ],
        tip: "Every card is called twice, so two exchanges can bring it to its place: one along the row and one along the column.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "exchanges", "grid", "one redeal"],
});
