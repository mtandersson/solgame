use super::fortress::fortress;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("fortress-of-mercy", "Fortress of Mercy", None);

pub fn fortress_of_mercy() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(fortress());
    spec.rename(IDENTITY);
    spec.raise_buried = true;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fortress_of_mercy, CatalogDetails {
    desktop: DesktopProfile::columns(Strip::TenNumbered),
    family: Family::Castles,
    rules: RuleText {
        summary: "Fortress with one act of mercy.",
        layout: "The first two columns start with six cards each and the other eight start with five. Every card is face up.",
        tip: "Save the mercy for the Ace or Two that nothing else can reach.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["castle", "open tableau", "suited neighbors", "one buried card"],
});
