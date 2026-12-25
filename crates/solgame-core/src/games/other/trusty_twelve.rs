use crate::games::prelude::*;
const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("trusty-twelve", "Trusty Twelve", None);
pub const TRUSTY_TWELVE: &str = IDENTITY.key;

pub fn trusty_twelve() -> Arc<GameSpec> {
    trusty(IDENTITY, 12, Link::ANY.step(RankStep::Descending)).finish()
}

/// Piles of one card that are built with single cards. The stock only fills the gaps.
pub(super) fn trusty(identity: BuiltinIdentity, piles: u8, link: Link) -> GameSpec {
    let mut zones = ZoneSpec::columns(piles).collect::<Vec<_>>();
    zones.push(ZoneSpec::stock((0, 0)));
    GameSpec {
        zones,
        deal: vec![DealStep::one_each(Tableau), DealStep::REST],
        rules: vec![MoveRule::single(Tableau, Tableau, link, EmptyAccepts::None)],
        refill: Some(RefillRule::one(Stock, Tableau)),
        win: WinRule::ZonesEmpty(Stock),
        ..GameSpec::named(identity)
    }
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, trusty_twelve, CatalogDetails {
    desktop: DesktopProfile::columns(Strip::TwelveStock),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Build down among twelve piles until the last stock card is on the table.",
        layout: "A single open card starts each pile. The other forty are face down in stock.",
        stock: "The stock cannot be drawn manually. It automatically replaces the card in a pile that has just emptied.",
        tip: "When a move empties a pile, it brings the next stock card into play. Prefer building longer descending sequences.",
        objective: "Win as soon as the last stock card is placed onto the tableau. There are no foundations.",
        moves: &[
            "Move only the exposed top card of a pile.",
            "Place it on a card one rank higher, regardless of suit.",
            "Vacancies fill as part of the same move, so Undo also returns that replacement to stock.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["automatic refills", "twelve piles", "single cards", "no foundation"],
});
