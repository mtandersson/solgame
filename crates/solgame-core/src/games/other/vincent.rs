use super::bristol::bristol;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("vincent", "Vincent", None);

pub fn vincent() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let mut spec = Arc::unwrap_or_clone(bristol());
    spec.rename(IDENTITY);
    for rule in &mut spec.rules {
        rule.onto.suit = SuitRule::Same;
        if rule.to == Tableau {
            rule.run = rule.onto;
            rule.empty = EmptyAccepts::Rank(Rank::King);
            if rule.from == Tableau {
                rule.max_run = MaxRun::Unlimited;
            }
        }
    }
    let homes = spec.zones.iter_mut();
    let homes = homes.filter(|zone| zone.role == Foundation);
    for (home, suit) in homes.zip(Suit::ALL) {
        home.fixed_suit = Some(suit);
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, vincent, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Bristol in suit, with runs that move together.",
        layout: "Eight columns start with three open cards each. Kings sit at the bottom of their own column.",
        tip: "Runs in suit move for free. Empty a column only when a King can use it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three wastes", "same suit", "free runs", "no redeal"],
    navigation: Navigation::Piles,
});
