use crate::games::klondike::table::{homes_first, homes_from, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("ladies-battle", "Ladies Battle", None);

pub fn ladies_battle() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau};
    let columns = vec![
        DealStep::RankToUnsuitedPiles {
            role: Reserve,
            rank: Rank::Jack,
        },
        DealStep::OneEach {
            role: Tableau,
            face_up: true,
        },
    ];
    let table = Table {
        opening: homes_first(Rank::Queen, 1, columns),
        onto: Link {
            rank: RankStep::DescendingWrap,
            ..Link::DOWN_ALTERNATING
        },
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        base: Rank::Queen,
        refill: true,
        ..Table::new(1, 6, Feed::Rows)
    };
    let mut spec = table.spec(IDENTITY);
    homes_from(&mut spec, EmptyAccepts::Rank(Rank::Queen));
    spec.zones.extend((0..4).map(|i| {
        let name = format!("reserve{}", i + 1);
        ZoneSpec::new(name, Reserve, Layout::Pile, (i, 0)).capacity(1)
    }));
    let home = spec.rules.iter().find(|rule| rule.to == Foundation);
    let home = *home.unwrap();
    spec.rules.push(MoveRule {
        from: Reserve,
        ..home
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ladies_battle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "The Queens start the foundations, and the Jacks wait beside them to finish.",
        layout: "The four Queens start the foundations, and the four Jacks lie beside them. Six columns get one open card each. The other 38 cards are the stock.",
        objective: "Build each foundation up in suit from the Queen to the Jack, with the Ace after the King.",
        stock: "Press the stock to deal one open card to each column. The last row can be short. There is no redeal.",
        moves: &[
            "The top card of a column can go to a foundation. A Jack beside them can only go there, as the last card of its suit.",
            "Build the columns down in alternating colours, one card at a time. A King can go on an Ace.",
            "A card from the stock fills an empty column at once. When the stock is empty, any card can go there.",
        ],
        tip: "Every new row buries six cards, so make all the moves you can before you deal. Try to empty columns, because that brings single cards from the stock.",
    },
    difficulty: Difficulty::Hard,
    tags: &["queens first", "jacks last", "six columns"],
    navigation: Navigation::Piles,
});
