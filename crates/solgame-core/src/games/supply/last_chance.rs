use super::builders::{builds, piles, suited, up, ANY};
use super::waste_heaps::heaps;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("last-chance", "Last Chance", None);

pub fn last_chance() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau, Waste};
    let home = suited(RankStep::Ascending);
    let mut spec = heaps(IDENTITY, 1, 7, home);
    let before = [ZoneRole::Stock, Waste].map(|role| spec.first_of(role).expect("supply"));
    // The hidden card turns up once nothing is left of the stock.
    spec.zones.extend(
        piles(Reserve, "reserve", [(7, 1)], Some(1)).map(|zone| zone.blocked_by(before.into())),
    );
    spec.flip_exposed = true;
    spec.deal.splice(
        0..0,
        [
            up(Tableau),
            DealStep::OneEach {
                role: Reserve,
                face_up: false,
            },
        ],
    );
    let never = Link {
        rank: RankStep::Never,
        ..ANY
    };
    spec.rules
        .extend(builds([Tableau], Tableau, never, EmptyAccepts::Any));
    spec.rules.extend(builds(
        [Reserve],
        Foundation,
        home,
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, last_chance, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Seven heaps, and one hidden card that turns up when the stock is gone.",
        layout: "Seven heaps start with one open card each. One card lies face down in the reserve, one open card lies beside the stock of 43, and four foundations start empty.",
        moves: &[
            "Put the open card beside the stock on any heap, or on its foundation.",
            "The last card of a heap goes to its foundation or to an empty heap.",
            "The hidden card turns up once the stock and the card beside it are gone. It can only go to its foundation.",
        ],
        tip: "Count which card you have not seen. All higher cards of its suit wait for it, so do not bury anything under them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["seven heaps", "same suit", "hidden card"],
    navigation: Navigation::Piles,
});
