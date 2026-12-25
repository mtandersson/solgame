//! Which games let a card come back from a foundation, and what they say about it.

use std::collections::BTreeSet;

use solgame_core::engine::{assist, registry, Action, Game as _, RuleGame, ZoneRole};

fn takes_back(entry: &registry::Entry) -> bool {
    entry
        .spec()
        .rules
        .iter()
        .any(|rule| (rule.from, rule.to) == (ZoneRole::Foundation, ZoneRole::Tableau))
}

/// The Klondike relatives where the sources agree that cards stay up, or where
/// nobody describes taking them back.
const STAY: [&str; 47] = [
    "double-kingsley",
    "choice",
    "churchill",
    "pitt-the-younger",
    "die-koenigsbergerin",
    "agnes-two",
    "senate",
    "bad-seven",
    "rouge-et-noir",
    "rouge-forty",
    "diavolo",
    "lady-cadogan",
    "forty-devils",
    "guardian",
    "interlock",
    "agnes-bernauer",
    "bureau",
    "swiss",
    "westcliff",
    "ladies-battle",
    "lanes",
    "agnes-sorel",
    "spike",
    "suit-triangle",
    "millie",
    "little-milligan",
    "little-giant",
    "milligan-cell",
    "gilbert",
    "kingsley",
    "westhaven",
    "thirty-six",
    "six-by-six",
    "doorway",
    "dumfries",
    "galloway",
    "robin",
    "can-can",
    "jane",
    "taking-silk",
    "wildcards",
    "willow",
    "locked-cards",
    "topsy-turvy-queens",
    "kings-secrets",
    "thirty",
    "artic-garden",
];

#[test]
fn klondike_and_its_relatives_let_cards_come_back() {
    let stay: BTreeSet<_> = registry::entries()
        .iter()
        .filter(|entry| entry.metadata().family == registry::Family::Klondike && !takes_back(entry))
        .map(|entry| entry.id().as_str().to_owned())
        .collect();
    assert_eq!(stay, STAY.map(str::to_owned).into());
}

/// The rules a player reads must not promise or deny what the table does.
#[test]
fn the_rule_text_says_whether_cards_come_back() {
    for entry in registry::entries() {
        let rules = entry.metadata().rules;
        let text = [rules.tip, &rules.moves.concat()].concat().to_lowercase();
        let allows = [
            "foundation back if it fits",
            "foundation’s top card back",
            "foundation top can return",
            "foundation tops can return",
            "foundation can go back",
            "including from a foundation",
        ]
        .iter()
        .any(|words| text.contains(words));
        let forbids = [
            "cards stay on the foundations",
            "cards at home stay",
            "home cards stay",
            "foundation cards stay",
            "do not return from foundations",
        ]
        .iter()
        .any(|words| text.contains(words));
        let from_home = entry
            .spec()
            .rules
            .iter()
            .any(|rule| rule.from == ZoneRole::Foundation);
        let id = entry.id().as_str();
        assert!(!(forbids && from_home), "{id} says cards stay");
        assert!(!allows || takes_back(entry), "{id} says cards come back");
        assert!(
            allows || !takes_back(entry) || SLOTS.contains(&id),
            "{id} does not say that cards come back"
        );
    }
}

/// Their temporary slots take cards from other foundations, which the text says.
const SLOTS: [&str; 4] = [
    "aces-and-kings",
    "racing-aces",
    "double-aces-and-kings",
    "acey-and-kingsley",
];

/// Play cards home where possible, otherwise anything, until one can come back.
fn first_return(id: &str) -> (RuleGame, Action) {
    let entry = registry::lookup_str(id).unwrap();
    for seed in 1..200 {
        let mut game = entry.start(seed).unwrap();
        let mut pick = seed;
        for _ in 0..200 {
            let role = |zone: solgame_core::engine::ZoneId| game.spec().zones[zone.index()].role;
            let actions = game.legal_actions();
            let back = actions.iter().find(|&&action| {
                matches!(action, Action::Move { from, to, .. }
                    if role(from) == ZoneRole::Foundation && !game.zone(to).is_empty())
            });
            if let Some(&back) = back {
                return (game, back);
            }
            let home = [ZoneRole::Tableau, ZoneRole::Waste]
                .into_iter()
                .flat_map(|role| game.spec().zones_of(role))
                .find_map(|zone| assist::foundation_action(&game, zone));
            pick = (pick * 7919 + 13) % 1_000_003;
            let Some(action) =
                home.or_else(|| actions.get(pick as usize % actions.len().max(1)).copied())
            else {
                break;
            };
            game.apply(action).unwrap();
        }
    }
    panic!("no card could come back in {id}");
}

#[test]
fn a_card_that_came_back_can_go_home_again() {
    for id in [
        "double-klondike",
        "triple-klondike",
        "quadruple-klondike",
        "trigon",
        "whitehead",
        "double-easthaven",
        "steve",
    ] {
        let (mut game, back) = first_return(id);
        let Action::Move { from, count, to } = back else {
            unreachable!()
        };
        assert_eq!(count, 1, "{id}");
        let card = game.zone(from).last().unwrap().card;
        let homes = game.zone(from).len();
        game.apply(back).unwrap();
        assert_eq!(game.zone(to).last().unwrap().card, card, "{id}");
        assert_eq!(game.zone(from).len(), homes - 1, "{id}");
        game.apply(Action::Move {
            from: to,
            count: 1,
            to: from,
        })
        .unwrap();
        assert_eq!(game.zone(from).last().unwrap().card, card, "{id}");
    }
}
