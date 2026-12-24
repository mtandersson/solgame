use super::linus::linus;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fascination-fan", "Fascination Fan", None);

pub fn fascination_fan() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(linus());
    spec.rename(IDENTITY);
    for step in &mut spec.deal {
        if let DealStep::Heights { face_up_tail, .. } = step {
            *face_up_tail = 1;
        }
    }
    let gather = spec.gather.as_mut().expect("Linus redeals");
    gather.redeals = 6;
    gather.faces = GatherFaces::LastOpen;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fascination_fan, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Linus with hidden cards and six redeals.",
        layout: "Seventeen fans have three cards and the last fan has one. Only the last card of each fan is open.",
        stock: "You may redeal (D) six times, at any time. The cards in the fans are shuffled together and laid out again three to a fan, with only the last card of each open.",
        tip: "An empty fan is lost until the next redeal. With six of them you can afford to play fast.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "hidden cards", "six redeals"],
    navigation: Navigation::Piles,
});
