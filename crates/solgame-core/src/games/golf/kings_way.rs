use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("kings-way", "King's Way", None);

pub fn kings_way() -> Arc<GameSpec> {
    let mut spec = GameSpec::named(IDENTITY);
    spec.decks = 2;
    spec.zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("waste", Waste, Layout::Pile, (1, 0)),
        ZoneSpec::new("reserve", Reserve, Layout::Pile, (7, 0)),
    ];
    spec.zones.extend(ZoneSpec::columns(8));
    let row = |count, face_up| DealStep::BatchEach {
        role: Tableau,
        count,
        face_up,
    };
    spec.deal = vec![
        DealStep::RanksToPiles {
            role: Tableau,
            ranks: vec![Rank::King; 8],
        },
        row(1, false),
        row(4, true),
        DealStep::one_each(Waste),
        DealStep::REST,
    ];
    spec.flip_exposed = true;
    spec.heads = Some(Rank::King);
    let mut beside = Link::ANY.step(RankStep::Adjacent);
    beside.colour = ColourRule::Alternating;
    let equal = Link::ANY.step(RankStep::Equal);
    spec.rules = vec![
        MoveRule::single(Tableau, Waste, beside, EmptyAccepts::None),
        MoveRule::single(Waste, Reserve, equal, EmptyAccepts::Rank(Rank::Ace)),
    ];
    spec.stock = Some(StockPolicy::new(1, Redeals::Limited(1)));
    spec.course = Some(Course::BuysBack);
    spec.win = WinRule::ZonesEmpty(Tableau);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, kings_way, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 400 }),
    family: Family::Golf,
    rules: RuleText {
        summary: "Uncover the eight Kings. Aces that you save buy more cards at the end.",
        layout: "Each of eight columns has a King with five cards on it, the first of them hidden. One open card lies beside the stock of 55, and the reserve is empty.",
        objective: "Clear away all cards that lie on the Kings.",
        stock: "Turn one card at a time to the waste. When the stock runs out, as many cards from the bottom of the waste as there are Aces on the reserve make a new stock. This happens only once.",
        moves: &[
            "Play the last card of a column on the waste if it is one rank higher or lower than the top card there and of the other colour. King and Ace are not neighbours.",
            "An Ace on the waste can go to the reserve, where it stays. The card below it is then the top card again.",
            "The Kings stay where they are.",
        ],
        tip: "An Ace on the waste often ends a run anyway. Move it to the reserve and go on from the card below.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "adjacent ranks", "alternating colours", "saved Aces"],
});
