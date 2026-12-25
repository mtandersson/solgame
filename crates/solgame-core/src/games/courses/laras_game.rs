use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;
use ZoneRole::{Foundation, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("laras-game", "Lara's Game", None);

pub fn laras_game() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: vec![DealStep::PacksByRank { role: Tableau }],
        ..Table::new(2, 13, Feed::Rows)
    }
    .spec(IDENTITY);
    spec.deal_row = spec.deal_row.map(|row| DealRowRule {
        width: DealRowWidth::UnderItsRank,
        ..row
    });
    spec.rules.retain(|rule| rule.to == Foundation);
    let homes = spec.zones.iter_mut().filter(|zone| zone.role == Foundation);
    for (i, home) in homes.enumerate() {
        home.fixed_suit = Some(Suit::ALL[i % 4]);
        if i >= 4 {
            home.empty_override = Some(EmptyAccepts::Rank(Rank::King));
            home.onto_override = Some(Link {
                rank: RankStep::Descending,
                ..Link::ANY
            });
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, laras_game, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Thirteen packs, one for each rank. Each turned card opens the pack of its rank.",
        layout: "All cards are dealt in turn to thirteen open packs, from Ace to King. A card that hits the pack of its rank, a Jack, a Queen and a King each send one more card to the stock. An Ace and each full round send two.",
        objective: "Build four foundations up in suit from Ace to King and four down in suit from King to Ace.",
        stock: "Turn one card and put it under the pack of its rank. That pack stays open until you turn the next card. There is no redeal.",
        moves: &[
            "The last card of every pack can go to a foundation.",
            "In the pack that was opened last, every card can go to a foundation.",
            "Nothing is put on the packs.",
        ],
        tip: "Before you turn the next card, look through the open pack once more. It closes again.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "both ways", "no redeal"],
    navigation: Navigation::Piles,
});
