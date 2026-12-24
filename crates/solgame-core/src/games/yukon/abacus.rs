use super::builders::{deal_rows, fill_gaps_with_any, renamed};
use crate::engine::klondike;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("abacus", "Abacus", None);

/// Where each suit starts and how far it steps.
const SUITS: [(Suit, Rank, RankAdvance); 4] = [
    (Suit::Clubs, Rank::Ace, RankAdvance::One),
    (Suit::Spades, Rank::Two, RankAdvance::Two),
    (Suit::Hearts, Rank::Three, RankAdvance::Three),
    (Suit::Diamonds, Rank::Four, RankAdvance::Four),
];

pub fn abacus() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::russian(), IDENTITY);
    deal_rows(&mut spec, DealStep::OpenStaircase(ZoneRole::Tableau));
    fill_gaps_with_any(&mut spec);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.onto.rank = RankStep::DescendingBySuit;
        } else {
            rule.empty = EmptyAccepts::None;
        }
    }
    let homes = spec.zones.iter_mut();
    let homes = homes.filter(|zone| zone.role == ZoneRole::Foundation);
    for (home, (suit, _, step)) in homes.zip(SUITS) {
        home.fixed_suit = Some(suit);
        home.onto_override = Some(Link {
            rank: RankStep::Advance(step),
            ..Link::UP_IN_SUIT
        });
    }
    let first_cards = SUITS.map(|(suit, rank, _)| DealStep::SpecificCard {
        role: ZoneRole::Foundation,
        card: Card { suit, rank },
        face_up: true,
    });
    spec.deal.splice(0..0, first_cards);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, abacus, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Every suit counts in steps of its own.",
        layout: "The Ace of clubs, Two of spades, Three of hearts and Four of diamonds start the foundations. The seven columns hold one to seven open cards, and the other 20 cards are the stock.",
        objective: "Build the four foundations up in suit, each in steps of its own: clubs by one rank, spades by two, hearts by three and diamonds by four. Count on from the Ace after the King. Every foundation ends with its King.",
        tip: "Clubs behave as usual. For the other suits, count one step down from the card you want to move: hearts go King, Ten, Seven, Four, Ace, Jack.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["yukon family", "counting", "stock rows"],
    navigation: Navigation::Piles,
});
