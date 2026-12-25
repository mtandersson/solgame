use super::table::{Finish, Table, ROWS};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};
use ZoneRole::{Foundation, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("the-jolly-roger", "The Jolly Roger", None);

pub fn the_jolly_roger() -> Arc<GameSpec> {
    let by_two = Link {
        rank: RankStep::DescendingByTwoAcesApart,
        ..Link::ANY
    };
    let suited = Link {
        suit: SuitRule::Same,
        ..by_two
    };
    let mut spec = Table {
        onto: by_two,
        run: suited,
        finish: Finish::Runs(suited),
        rows: Some(ROWS),
        ..Table::spider(2, vec![(3, 3); 13])
    }
    .spec(IDENTITY);
    if let Some(rule) = &mut spec.collect {
        rule.len = 6;
    }
    let first = spec
        .zones
        .iter()
        .position(|zone| zone.role == Foundation)
        .expect("the recipe has foundations");
    spec.zones.retain(|zone| zone.role != Foundation);
    let homes = (0..18).map(|i| {
        let (cards, start) = if i < 16 {
            (6, EmptyAccepts::AllBut(&[Rank::Ace]))
        } else {
            (4, EmptyAccepts::Rank(Rank::Ace))
        };
        let name = format!("foundation{}", i + 1);
        ZoneSpec::new(name, Foundation, Layout::Pile, (i, 0))
            .capacity(cards)
            .empty_override(start)
    });
    spec.zones.splice(first..first, homes);
    let homes = row(9, (4., 0.)).chain(row(9, (4., 1.)));
    lay_out(&mut spec, Foundation, homes);
    lay_out(&mut spec, Tableau, row(13, (0., 2.)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, the_jolly_roger, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider by twos: short runs of six, and Aces on their own.",
        layout: "Thirteen columns hold three open cards each. The other 65 cards are the stock.",
        objective: "Send sixteen runs of six cards in one suit home, King, Jack, Nine, Seven, Five, Three or Queen, Ten, Eight, Six, Four, Two, and the Aces in two sets of four in one colour.",
        stock: "Deal one open card onto each column, empty ones too. There are five rows and no redeal.",
        moves: &[
            "Build the columns down two ranks at a time, whatever the suit. An Ace goes only on another Ace, and nothing else goes on an Ace.",
            "Cards that go down by twos in one suit move together, and so do Aces of one colour.",
            "Any card or run can fill an empty column.",
            "A full run of six in one suit, and four Aces of one colour, go to a foundation by themselves.",
        ],
        tip: "Half of the ranks never meet the other half. Keep even and odd cards in columns of their own.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "by twos", "thirteen columns", "stock rows"],
    navigation: Navigation::Piles,
});
