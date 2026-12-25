use super::same_rank::same_rank;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("roaming-proils", "Roaming Proils", None);

pub fn roaming_proils() -> Arc<GameSpec> {
    proils(IDENTITY, 1)
}

/// The last `open` of the three cards in each fan lie face up.
pub(super) fn proils(identity: BuiltinIdentity, open: u8) -> Arc<GameSpec> {
    let deal = vec![
        DealStep::Heights {
            role: Tableau,
            heights: vec![3; 17],
            face_up_tail: open,
        },
        DealStep::one_each(Reserve),
    ];
    let mut spec = same_rank(identity, 17, 2, None, EmptyAccepts::None, deal);
    spec.longest_run = Some(3);
    spec.flip_exposed = true;
    spec.zones
        .push(ZoneSpec::new("reserve", Reserve, Layout::Pile, (0, 0)).capacity(1));
    let leaves = spec.rules.clone().into_iter().map(|rule| MoveRule {
        from: Reserve,
        ..rule
    });
    spec.rules.extend(leaves);
    spec.rules.push(MoveRule::single(
        Tableau,
        Reserve,
        Link::ANY.step(RankStep::Never),
        EmptyAccepts::Rank(Rank::King),
    ));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, roaming_proils, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Fans,
    rules: RuleText {
        summary: "Gather up to three cards of a rank on fans with hidden cards.",
        layout: "Seventeen fans have three cards each with only the top one open. The last card lies open in the reserve.",
        moves: &[
            "Put the top card of a fan or the reserve card on a card of the same rank. A fan takes no fourth card of a rank in a row.",
            "Empty fans stay empty. Once the reserve is empty, it takes only a King.",
            "The top card of a fan always lies open.",
            "Build the foundations up in suit from Ace to King. Cards stay there.",
        ],
        tip: "Two cards of a rank on top of each other open a hidden card. Leave the reserve only when a King can take the place.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["fans", "same rank", "hidden cards"],
});
