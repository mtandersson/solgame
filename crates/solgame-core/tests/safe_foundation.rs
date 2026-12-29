//! Safe single foundation moves, checked against the whole catalog.
use solgame_core::engine::{
    assist::{foundation_action, hints, safe_foundation_action, safe_single_removal},
    registry, Action, Event, Game as _, RankStep, RuleGame, SuitRule, ZoneId, ZoneRole,
};
use solgame_core::Rank;

/// Small deterministic generator; the test needs variety, not quality.
struct Lines(u64);
impl Lines {
    fn pick(&mut self, len: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % len
    }
}

/// Legal actions, with cards coming back from the homes left out.
fn forward(game: &RuleGame) -> Vec<Action> {
    let mut actions = game.legal_actions();
    actions.retain(|a| !matches!(*a, Action::Move { from, .. } if is_home(game, from)));
    actions
}

/// Prefer moves that reach deep positions: homes first, most of the time.
fn step(game: &mut RuleGame, lines: &mut Lines) -> Option<Vec<Event>> {
    let actions = forward(game);
    if actions.is_empty() {
        return None;
    }
    let homes: Vec<_> = actions
        .iter()
        .copied()
        .filter(|a| {
            matches!(*a, Action::Move { to, .. }
                if game.spec().zones[to.index()].role == ZoneRole::Foundation)
        })
        .collect();
    let action = if !homes.is_empty() && lines.pick(4) > 0 {
        homes[lines.pick(homes.len())]
    } else {
        actions[lines.pick(actions.len())]
    };
    Some(game.apply(action).unwrap())
}

fn is_home(game: &RuleGame, zone: ZoneId) -> bool {
    game.spec().zones[zone.index()].role == ZoneRole::Foundation
}

/// Beyond the first two cards of a home, a card only goes when whatever could
/// lie on it could go home as well.
#[test]
fn a_safe_card_is_never_wanted_as_a_support_in_any_game() {
    let checked: usize = for_every_game(|entry| {
        let mut checked = 0;
        // Where any card may lie on any other, landing on one means nothing.
        let anywhere = entry.spec().rules.iter().any(|rule| {
            rule.to != ZoneRole::Foundation
                && rule.onto.rank == RankStep::Any
                && rule.onto.suit == SuitRule::Any
        });
        if anywhere {
            return checked;
        }
        for seed in 0..2 {
            let mut game = entry.start(seed).unwrap();
            let mut lines = Lines(seed + 1);
            for turn in 0..120 {
                let safe = safe_foundation_action(&game);
                if let Some(action) = safe {
                    let Action::Move { from, count: 1, to } = action else {
                        panic!("{action:?}")
                    };
                    let card = game.zone(from).last().unwrap().card;
                    let mut taken = game.clone();
                    taken.apply(action).unwrap();
                    assert_eq!(taken.zone(to).last().unwrap().card, card);
                    let later = game.zone(to).len() >= 2 && entry.id().as_str() != "footling";
                    if later {
                        checked += 1;
                        // Leave the card and play on: only a card that is free
                        // to go home itself may land on it.
                        let mut left = game.clone();
                        let mut other = Lines(turn);
                        for _ in 0..25 {
                            let before = left.clone();
                            let Some(events) = step(&mut left, &mut other) else {
                                break;
                            };
                            for event in events {
                                let Event::CardsMoved { from, to, .. } = event else {
                                    continue;
                                };
                                let role = left.spec().zones[to.index()].role;
                                assert!(
                                    !matches!(role, ZoneRole::Tableau | ZoneRole::Reserve)
                                        || before.zone(to).last().is_none_or(|t| t.card != card)
                                        // The card itself left, and a refill took its place.
                                        || left.zone(to).iter().all(|t| t.card != card)
                                        || left.spec().deal_row.is_some()
                                        || foundation_action(&before, from).is_some(),
                                    "{}: {card:?} was still useful",
                                    entry.id().as_str()
                                );
                            }
                        }
                    }
                }
                if step(&mut game, &mut lines).is_none() {
                    break;
                }
            }
        }
        checked
    })
    .into_iter()
    .sum();
    assert!(checked > 1000, "{checked}");
}

/// Games where Auto leaves the first or second card of a home to the player.
/// Keep the reasons the same as in docs/auto-coverage.md.
const WAITS: [(&str, &str); 101] = [
    (
        "choice",
        "a card decides the order of the suits on all homes",
    ),
    (
        "imaginary-thirteen",
        "a card fits homes that count in different steps",
    ),
    (
        "senior-wrangler",
        "a card fits homes that count in different steps",
    ),
    ("dutch-solitaire", "the homes go up and down"),
    ("double-measure", "equal cards compete for the only home"),
    (
        "bebop",
        "the last open card of a column scatters the hidden ones",
    ),
    (
        "union-square",
        "cards that go both ways may be wanted on a column",
    ),
    (
        "solid-square",
        "cards that go both ways may be wanted on a column",
    ),
    (
        "boomerang",
        "cards that go both ways may be wanted on a column",
    ),
    (
        "frames",
        "cards that go both ways may be wanted on a column",
    ),
    ("rouge-et-noir", "a card may be wanted for a whole run"),
    ("rouge-forty", "a card may be wanted for a whole run"),
    ("diavolo", "a card may be wanted for a whole run"),
    ("lady-cadogan", "a card may be wanted for a whole run"),
    ("forty-devils", "a card may be wanted for a whole run"),
    ("stalactites", "equal cards compete for homes of any suit"),
    (
        "stalactites-by-twos",
        "equal cards compete for homes of any suit",
    ),
    ("s-patience", "equal cards compete for homes of any suit"),
    (
        "rosamunds-bower",
        "equal cards compete for homes of any suit",
    ),
    ("moojub", "the player chooses which home comes next"),
    ("black-hole", "the only home goes up and down"),
    ("all-in-a-row", "the only home goes up and down"),
    ("all-in-a-row-ii", "the player ends each row"),
    ("binary-star", "the homes go up and down"),
    ("eliminator", "the homes go up and down"),
    ("take-away-8", "the homes go up and down"),
    ("beacon", "cards of one rank compete for the only home"),
    (
        "diamond-mine",
        "the player chooses the rank the home starts at",
    ),
    ("ants", "the homes go up and down"),
    ("robert", "the only home goes up and down"),
    (
        "calculation",
        "a card fits homes that count in different steps",
    ),
    (
        "betsy-ross",
        "a card fits homes that count in different steps",
    ),
    (
        "royal-rendezvous",
        "a card fits homes that count in different steps",
    ),
    (
        "chessboard",
        "the player chooses the rank the homes start at",
    ),
    ("morphy", "the player chooses the rank the homes start at"),
    (
        "double-fives",
        "the player chooses the rank the homes start at",
    ),
    ("dutchess", "the player chooses the rank the homes start at"),
    (
        "selective-freecell",
        "the player chooses the rank the homes start at",
    ),
    ("cone", "a gap must be filled before the next row"),
    ("river-junction", "a gap must be filled before the next row"),
    ("spiral-court", "a gap must be filled before the next row"),
    (
        "selective-castle",
        "the player chooses the rank the homes start at",
    ),
    (
        "castles-end",
        "the player chooses the rank the homes start at",
    ),
    ("osmosis", "an earlier home waits for less"),
    ("peek", "an earlier home waits for less"),
    ("open-peek", "an earlier home waits for less"),
    ("bridesmaids", "an earlier home waits for less"),
    ("osmium", "the player chooses the order of the ranks"),
    ("open-osmium", "the player chooses the order of the ranks"),
    ("genesis", "the player chooses the order of the ranks"),
    ("genesis-plus", "the player chooses the order of the ranks"),
    ("lasker", "the player chooses the rank the homes start at"),
    ("signora", "the player chooses the rank the homes start at"),
    ("terrace", "the player chooses the rank the homes start at"),
    (
        "queen-of-italy",
        "the player chooses the rank the homes start at",
    ),
    (
        "generals-patience",
        "the player chooses the rank the homes start at",
    ),
    ("madame", "the player chooses the rank the homes start at"),
    (
        "big-terrace",
        "the player chooses the rank the homes start at",
    ),
    (
        "admirals-patience",
        "the player chooses the rank the homes start at",
    ),
    (
        "empress-of-italy",
        "the player chooses the rank the homes start at",
    ),
    ("colonel", "the player chooses the rank the homes start at"),
    ("roman", "the player chooses the rank the homes start at"),
    (
        "double-signora",
        "the player chooses the rank the homes start at",
    ),
    (
        "nine-across",
        "the player chooses the rank the homes start at",
    ),
    ("ace-of-hearts", "the four Twos compete for the only home"),
    ("measure", "cards of one rank compete for the only home"),
    ("circle-nine", "cards of one rank compete for the only home"),
    ("napoleons-tomb", "cards of one rank compete for the middle"),
    ("dimensions", "a card fits several homes"),
    ("vague", "the player chooses the card that starts a suit"),
    ("anno-domini", "the player chooses which suit starts where"),
    ("one234", "a card fits homes that count in different steps"),
    (
        "appreciate",
        "a card fits homes that count in different steps",
    ),
    ("striptease", "the homes go up and down"),
    ("dolphin", "cards of one rank compete for the only home"),
    (
        "double-dolphin",
        "cards of one rank compete for the only home",
    ),
    ("flake", "the only home goes up and down"),
    ("flake-two-decks", "the only home goes up and down"),
    (
        "four-leaf-clovers",
        "cards of one rank compete for the only home",
    ),
    ("wasatch", "the only home goes up and down"),
    ("uintah", "the homes go up and down"),
    ("double-uintah", "the homes go up and down"),
    ("bobby", "the homes go up and down"),
    ("sticko", "the only home goes up and down"),
    ("carousel", "the Aces share a home, red and black in turn"),
    (
        "great-wheel",
        "the Aces share a home, red and black in turn",
    ),
    (
        "greater-wheel",
        "the Aces share a home, red and black in turn",
    ),
    ("virginia-reel", "a gap in the rows stops the stock"),
    ("three-up", "a gap in the rows stops the stock"),
    ("blue-jacket", "a gap in the rows stops the stock"),
    ("floradora", "a King may still hold a Queen"),
    ("big-bertha", "a King may still hold a Queen"),
    (
        "der-kleine-napoleon",
        "the first card decides whether the homes go up or down",
    ),
    (
        "braid",
        "the first card decides whether the homes go up or down",
    ),
    (
        "big-braid",
        "the first card decides whether the homes go up or down",
    ),
    (
        "long-braid",
        "the first card decides whether the homes go up or down",
    ),
    (
        "napoleon",
        "the first card decides whether the homes go up or down",
    ),
    (
        "the-little-corporal",
        "the first card decides whether the homes go up or down",
    ),
    (
        "bonaparte",
        "the first card decides whether the homes go up or down",
    ),
    ("dial", "the player chooses the colour that comes first"),
    ("german-clock", "the player chooses the order of the suits"),
];

/// Run `check` for every game, several at a time.
fn for_every_game<T: Send>(check: impl Fn(&registry::Entry) -> T + Sync) -> Vec<T> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut results = Vec::new();
        while let Some(entry) =
            registry::entries().get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
        {
            results.push(check(entry));
        }
        results
    };
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..std::thread::available_parallelism().map_or(1, usize::from))
            .map(|_| scope.spawn(work))
            .collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().expect("the reason is printed above"))
            .collect()
    })
}

/// Whether the card would go to a home that goes down, in a game where others go
/// up, while a card one rank lower is still out and columns build down: a King
/// may hold a Queen.
fn may_hold_the_next_rank_down(game: &RuleGame, action: Action) -> bool {
    let Action::Move { from, to, .. } = action else {
        return false;
    };
    let spec = game.spec();
    let goes_down = spec.zones[to.index()]
        .onto_override
        .is_some_and(|link| matches!(link.rank, RankStep::Descending | RankStep::DescendingWrap));
    let columns = spec.zones.iter().filter(|z| z.role == ZoneRole::Tableau);
    let own_links = columns.filter_map(|zone| zone.onto_override);
    let to_columns = spec
        .rules
        .iter()
        .filter(|rule| matches!(rule.to, ZoneRole::Tableau | ZoneRole::Waste));
    let builds_down = to_columns
        .map(|rule| rule.onto)
        .chain(own_links)
        .any(|link| {
            matches!(
                link.rank,
                RankStep::Descending
                    | RankStep::DescendingWrap
                    | RankStep::Adjacent
                    | RankStep::AdjacentWrap
            )
        });
    let rank = game.zone(from).last().unwrap().card.rank.value();
    let lower_is_out = (0..spec.zones.len())
        .map(|index| ZoneId(index as u16))
        .filter(|&zone| !is_home(game, zone))
        .flat_map(|zone| game.zone(zone))
        .any(|other| other.card.rank.value() + 1 == rank);
    let others_go_up = spec.zones.iter().any(|zone| {
        zone.onto_override
            .is_some_and(|link| matches!(link.rank, RankStep::Ascending | RankStep::AscendingWrap))
            || (zone.role == ZoneRole::Foundation && zone.onto_override.is_none())
    });
    goes_down && others_go_up && builds_down && lower_is_out
}

/// A King that starts a home going down is still a place for a Queen.
#[test]
fn a_king_stays_while_a_queen_could_be_laid_on_it() {
    for id in ["gilbert", "box-kite", "bisley"] {
        let entry = registry::lookup_str(id).unwrap();
        let (mut stayed, mut went) = (0, 0);
        for seed in 0..60 {
            let mut game = entry.start(seed).unwrap();
            let mut lines = Lines(seed + 1);
            for _ in 0..200 {
                let actions = forward(&game);
                let safe = safe_foundation_action(&game);
                for &action in &actions {
                    let Action::Move { from, to, .. } = action else {
                        continue;
                    };
                    if !is_home(&game, to) || is_home(&game, from) {
                        continue;
                    }
                    let holds = |other: &Action| {
                        matches!(*other, Action::Move { from: lower, to: onto, .. }
                            if onto == from && !is_home(&game, lower))
                    };
                    if may_hold_the_next_rank_down(&game, action) && actions.iter().any(holds) {
                        assert_ne!(safe, Some(action), "{id}, deal {seed}");
                        stayed += 1;
                    } else if safe == Some(action) {
                        went += 1;
                    }
                }
                if step(&mut game, &mut lines).is_none() {
                    break;
                }
            }
        }
        assert!(stayed > 0 && went > 0, "{id}: {stayed} stayed, {went} went");
    }
}

/// A new game that fails here either needs a wider general rule or, when there
/// is a real choice, a line in `WAITS`.
#[test]
fn no_game_leaves_the_first_two_cards_of_a_home_lying() {
    let waited: std::collections::BTreeSet<_> = for_every_game(|entry| {
        let id = entry.id().as_str();
        let mut waited = None;
        // The listed games get more deals, as some of them wait only rarely.
        let listed = WAITS.iter().any(|(waits, _)| *waits == id);
        for seed in 0..if listed { 12 } else { 4 } {
            let mut game = entry.start(seed).unwrap();
            let mut lines = Lines(seed + 1);
            for _ in 0..150 {
                while let Some(action) = safe_foundation_action(&game) {
                    game.apply(action).unwrap();
                }
                let actions = forward(&game);
                let left = actions.iter().find(|&&action| {
                    matches!(action, Action::Move { from, to, .. }
                        if is_home(&game, to) && !is_home(&game, from) && game.zone(to).len() < 2)
                        && !may_hold_the_next_rank_down(&game, action)
                });
                if let Some(action) = left {
                    assert!(listed, "{id}, deal {seed}: Auto leaves {action:?}");
                    waited = Some(id.to_owned());
                }
                if actions.is_empty() {
                    break;
                }
                game.apply(actions[lines.pick(actions.len())]).unwrap();
            }
        }
        waited
    })
    .into_iter()
    .flatten()
    .collect();
    let listed: std::collections::BTreeSet<_> =
        WAITS.iter().map(|(id, _)| (*id).to_owned()).collect();
    assert_eq!(
        waited, listed,
        "a game that no longer waits leaves the list"
    );
}

#[test]
fn a_two_goes_home_in_four_decks_as_soon_as_one_ace_has() {
    let mut early = 0;
    safe_positions("quadruple-klondike", |game, action| {
        let Action::Move { from, to, .. } = action else {
            panic!("{action:?}")
        };
        if game.zone(to).len() == 1 {
            let suit = game.zone(from).last().unwrap().card.suit;
            let homes = game.spec().zones_of(ZoneRole::Foundation);
            let aces = homes
                .iter()
                .filter(|&&zone| game.zone(zone).first().is_some_and(|c| c.card.suit == suit))
                .count();
            early += u32::from(aces < 4);
        }
    });
    assert!(early > 0);
}

/// Where fans build up and down with two decks, both copies of the next card
/// may need the one that is going home.
#[test]
fn a_card_stays_while_a_neighbour_from_the_other_deck_needs_it() {
    for id in ["intelligence", "harbor-lights"] {
        let found = safe_positions(id, |game, action| {
            let Action::Move { from, to, .. } = action else {
                panic!("{action:?}")
            };
            let height = game.zone(to).len();
            if height < 2 {
                return;
            }
            let card = game.zone(from).last().unwrap().card;
            let homes = game.spec().zones_of(ZoneRole::Foundation);
            let height_of = |zone: &ZoneId| match game.zone(*zone).last() {
                Some(top) if top.card.suit == card.suit => game.zone(*zone).len(),
                _ => 0,
            };
            // Both cards below are home, so both copies of this one can follow.
            let ready = homes.iter().filter(|zone| height_of(zone) >= height);
            assert_eq!(ready.count(), 2, "{id}: {card:?} went too early");
        });
        assert!(found > 0, "{id}");
    }
}

#[test]
fn kings_leave_a_pyramid_at_once() {
    for id in ["pyramid-single-pass", "giza"] {
        let mut kings = 0;
        for seed in 0..20 {
            let mut game = registry::lookup_str(id).unwrap().start(seed).unwrap();
            while let Some(action) = safe_single_removal(&game) {
                game.apply(action).unwrap();
                kings += 1;
            }
        }
        assert!(kings > 5, "{id}: {kings}");
    }
}

/// Every position on random lines where the rule found a safe card.
fn safe_positions(id: &str, mut check: impl FnMut(&RuleGame, Action)) -> usize {
    let entry = registry::entries()
        .iter()
        .find(|entry| entry.id().as_str() == id)
        .unwrap();
    let mut found = 0;
    for seed in 0..20 {
        let mut game = entry.start(seed).unwrap();
        let mut lines = Lines(seed + 1);
        for _ in 0..150 {
            if let Some(action) = safe_foundation_action(&game) {
                found += 1;
                check(&game, action);
            }
            if step(&mut game, &mut lines).is_none() {
                break;
            }
        }
    }
    found
}

#[test]
fn silk_road_sends_every_exposed_ace_home() {
    let entry = registry::entries()
        .iter()
        .find(|entry| entry.id().as_str() == "silk-road")
        .unwrap();
    let mut aces = 0;
    for seed in 0..40 {
        let mut game = entry.start(seed).unwrap();
        while let Some(action) = safe_foundation_action(&game) {
            aces += 1;
            game.apply(action).unwrap();
        }
        let spec = game.spec();
        assert!(spec
            .zones_of(ZoneRole::Tableau)
            .into_iter()
            .filter_map(|zone| game.zone(zone).last())
            .all(|top| top.card.rank != solgame_core::Rank::Ace));
    }
    assert!(aces > 20, "{aces}");
}

#[test]
fn no_card_leaves_while_a_gap_blocks_the_next_row() {
    let found = safe_positions("sunrise-ridge", |game, _| {
        let spec = game.spec();
        let empty = |role| {
            spec.zones_of(role)
                .into_iter()
                .any(|zone| game.zone(zone).is_empty())
        };
        assert!(empty(ZoneRole::Stock) || !empty(ZoneRole::Tableau));
    });
    assert!(found > 0);
}

#[test]
fn a_later_card_does_not_empty_a_column_that_the_stock_would_refill() {
    let found = safe_positions("royal-fountain", |game, action| {
        let Action::Move { from, to, .. } = action else {
            panic!("{action:?}")
        };
        let spec = game.spec();
        let stock = spec.first_of(ZoneRole::Stock).unwrap();
        assert!(
            game.zone(to).len() < 2
                || spec.zones[from.index()].role != ZoneRole::Tableau
                || game.zone(from).len() > 1
                || game.zone(stock).is_empty()
        );
    });
    assert!(found > 0);
}

#[test]
fn safe_cards_go_home_at_once_in_games_that_redeal_the_piles() {
    // The opening of this deal has the two and three of diamonds in reach.
    let mut game = registry::lookup_str("cruel")
        .unwrap()
        .start(1_798_008_634)
        .unwrap();
    let mut sent = Vec::new();
    while let Some(action) = safe_foundation_action(&game) {
        let Action::Move { from, .. } = action else {
            panic!("{action:?}")
        };
        sent.push(game.zone(from).last().unwrap().card);
        game.apply(action).unwrap();
    }
    let diamonds = [solgame_core::Rank::Two, solgame_core::Rank::Three].map(|rank| {
        let suit = solgame_core::Suit::Diamonds;
        solgame_core::Card { suit, rank }
    });
    assert!(sent.starts_with(&diamonds), "{sent:?}");
    for id in [
        "trefoil",
        "la-belle-lucie",
        "super-flower-garden",
        "three-shuffles-and-a-draw",
    ] {
        let mut early = 0;
        safe_positions(id, |game, _| early += u32::from(game.redeals_used() == 0));
        assert!(early > 0, "{id}");
    }
}

/// Two positions a player reported: an open two whose ace is home in one of
/// three decks, and later an open ace.
#[test]
fn reported_aces_and_twos_on_the_waste_go_home() {
    use solgame_core::engine::save::SaveGame;
    let reported: [(&[u8], Rank); 2] = [
        (
            include_bytes!("fixtures/auto/triple-klondike-two-on-waste.save"),
            Rank::Two,
        ),
        (
            include_bytes!("fixtures/auto/triple-klondike-ace-on-waste.save"),
            Rank::Ace,
        ),
    ];
    for (save, rank) in reported {
        let game = SaveGame::decode(save).unwrap().replay().unwrap();
        let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
        assert_eq!(game.zone(waste).last().unwrap().card.rank, rank);
        let action = safe_foundation_action(&game).expect("a safe card is open");
        assert!(matches!(action, Action::Move { from, .. } if from == waste));
    }
}

/// Where the next card of the stock turns up by itself, a card that fits a home
/// does not have to be laid on a heap first.
#[test]
fn later_cards_go_home_straight_from_a_waste_that_fills_itself() {
    for id in ["fly", "frog", "lady-betty", "numerica-two-decks"] {
        let mut later = 0;
        safe_positions(id, |game, action| {
            let Action::Move { from, to, .. } = action else {
                panic!("{action:?}")
            };
            let spec = game.spec();
            let stock = spec.first_of(ZoneRole::Stock).unwrap();
            if spec.zones[from.index()].role == ZoneRole::Waste
                && game.zone(to).len() >= 2
                && !game.zone(stock).is_empty()
            {
                let next = game.zone(stock).last().unwrap().card;
                let mut taken = game.clone();
                taken.apply(action).unwrap();
                assert_eq!(taken.zone(from).last().unwrap().card, next, "{id}");
                later += 1;
            }
        });
        assert!(later > 0, "{id}");
    }
    // In Fly nothing that fits a home is left on the waste, but an equal card that
    // blocks the reserve or a heap goes first.
    for seed in 0..20 {
        let mut game = registry::lookup_str("fly").unwrap().start(seed).unwrap();
        let mut lines = Lines(seed + 1);
        let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
        loop {
            while let Some(action) = safe_foundation_action(&game) {
                if matches!(action, Action::Move { from, .. } if from == waste) {
                    let spec = game.spec();
                    let mut others = spec.zones_of(ZoneRole::Reserve);
                    others.extend(spec.zones_of(ZoneRole::Tableau));
                    let fits = |zone| foundation_action(&game, zone).is_some();
                    assert!(!others.into_iter().any(fits), "deal {seed}");
                }
                game.apply(action).unwrap();
            }
            assert_eq!(foundation_action(&game, waste), None, "deal {seed}");
            if step(&mut game, &mut lines).is_none() {
                break;
            }
        }
    }
}

/// Where homes go up and down, a Two goes on the bare Ace and not on the Three.
#[test]
fn a_two_goes_on_a_bare_ace_before_a_three() {
    for id in ["patriarchs", "picture-patience", "windmill", "box-kite"] {
        let mut chosen = 0;
        for seed in 0..100 {
            let mut game = registry::lookup_str(id).unwrap().start(seed).unwrap();
            let mut lines = Lines(seed + 1);
            for _ in 0..500 {
                let mut actions = forward(&game);
                // Twos wait for a Three, so that the choice comes up.
                let two_on = |a: &Action, below: Rank, single: bool| {
                    matches!(*a, Action::Move { from, to, .. } if is_home(&game, to)
                        && game.zone(from).last().unwrap().card.rank == Rank::Two
                        && game.zone(to).last().is_some_and(|top| top.card.rank == below)
                        && (!single || game.zone(to).len() == 1))
                };
                for &play in actions.iter().filter(|a| two_on(a, Rank::Ace, true)) {
                    let Action::Move { from, to, .. } = play else {
                        unreachable!()
                    };
                    let other = actions.iter().any(|a| {
                        two_on(a, Rank::Three, false)
                            && matches!(*a, Action::Move { from: f, .. } if f == from)
                    });
                    if other {
                        chosen += 1;
                        for auto in [
                            foundation_action(&game, from),
                            safe_foundation_action(&game),
                        ] {
                            if let Some(Action::Move { from: f, to: t, .. }) = auto {
                                assert!(
                                    f != from || game.zone(t).len() == 1,
                                    "{id}: {to:?}, {t:?}"
                                );
                            }
                        }
                    }
                }
                actions.retain(|a| !two_on(a, Rank::Ace, false));
                let homes: Vec<_> = actions
                    .iter()
                    .filter(|a| matches!(**a, Action::Move { to, .. } if is_home(&game, to)))
                    .collect();
                let next = match (homes.is_empty(), actions.is_empty()) {
                    (false, _) => *homes[lines.pick(homes.len())],
                    (true, false) => actions[lines.pick(actions.len())],
                    (true, true) => break,
                };
                game.apply(next).unwrap();
            }
        }
        assert!(chosen > 0, "{id}");
    }
}

/// The quick move and Auto choose the home with most cards still to come.
#[test]
fn a_long_home_gets_the_card_it_waits_for() {
    for id in ["boudoir", "windmill"] {
        let mut chosen = 0;
        for seed in 0..60 {
            let mut game = registry::lookup_str(id).unwrap().start(seed).unwrap();
            let mut lines = Lines(seed + 1);
            for _ in 0..500 {
                let actions = forward(&game);
                let home = |a: &Action| matches!(*a, Action::Move { to, .. } if is_home(&game, to));
                for &play in actions.iter().filter(|a| home(a)) {
                    let Action::Move { from, to, .. } = play else {
                        unreachable!()
                    };
                    let card = game.zone(from).last().unwrap().card;
                    // The long home: Boudoir's Ten waiting for a Jack, or the
                    // great foundation showing a Queen.
                    let long = match id {
                        "boudoir" => card.rank == Rank::Jack && game.zone(to).len() == 10,
                        _ => card.rank == Rank::King && game.zone(to).len() % 13 == 12,
                    };
                    let others = actions.iter().filter(|a| {
                        home(a) && matches!(**a, Action::Move { from: f, .. } if f == from)
                    });
                    if long && others.count() > 1 {
                        chosen += 1;
                        assert_eq!(foundation_action(&game, from), Some(play), "{id}");
                        if let Some(Action::Move { from: f, to: t, .. }) =
                            safe_foundation_action(&game)
                        {
                            assert!(f != from || t == to, "{id}, deal {seed}");
                        }
                    }
                }
                // The places for a single Jack stay empty, so that the choice comes up.
                let single = |a: &Action| {
                    matches!(*a, Action::Move { to, .. }
                        if game.spec().zones[to.index()].capacity == Some(1) && is_home(&game, to))
                };
                let kept: Vec<_> = actions.iter().filter(|a| !single(a)).collect();
                let homes: Vec<_> = kept.iter().filter(|a| home(a)).collect();
                let next = match (homes.is_empty(), kept.is_empty()) {
                    (false, _) => **homes[lines.pick(homes.len())],
                    (true, false) => *kept[lines.pick(kept.len())],
                    (true, true) => break,
                };
                game.apply(next).unwrap();
            }
        }
        assert!(chosen > 0, "{id}");
    }
}

/// Hint points at the home that the quick move would choose.
#[test]
fn a_hint_and_the_quick_move_choose_the_same_home() {
    let choices: usize = for_every_game(|entry| {
        let mut choices = 0;
        for seed in 0..2 {
            let mut game = entry.start(seed).unwrap();
            let mut lines = Lines(seed + 1);
            for _ in 0..100 {
                let mut seen = Vec::new();
                for hint in hints(&game) {
                    let Action::Move { from, count: 1, to } = hint else {
                        continue;
                    };
                    if !is_home(&game, to) {
                        continue;
                    }
                    if seen.contains(&from) {
                        choices += 1;
                        continue;
                    }
                    seen.push(from);
                    let quick = foundation_action(&game, from);
                    let joker = game.zone(from).last().unwrap().card.is_joker();
                    assert!(joker || quick == Some(hint), "{}", entry.id().as_str());
                }
                if step(&mut game, &mut lines).is_none() {
                    break;
                }
            }
        }
        choices
    })
    .into_iter()
    .sum();
    assert!(choices > 100, "{choices}");
}

/// In Camelot every gap must be filled before more cards can leave.
#[test]
fn tens_stay_until_the_player_takes_them() {
    let mut removable = 0;
    for seed in 0..40 {
        let mut game = registry::lookup_str("camelot")
            .unwrap()
            .start(seed)
            .unwrap();
        loop {
            assert_eq!(safe_single_removal(&game), None);
            let actions = game.legal_actions();
            let place = |action: &&Action| matches!(action, Action::Move { .. });
            removable += actions
                .iter()
                .filter(|a| matches!(a, Action::Remove(_)))
                .count();
            let Some(&action) = actions.iter().find(place) else {
                break;
            };
            game.apply(action).unwrap();
        }
    }
    assert!(removable > 0);
}

/// In Neighbour the cards close up after a King, which can part a pair.
#[test]
fn kings_stay_where_the_cards_would_close_up() {
    let entry = registry::lookup_str("neighbour").unwrap();
    let mut removable = 0;
    for seed in 0..20 {
        let game = entry.start(seed).unwrap();
        removable += usize::from(
            game.legal_actions()
                .iter()
                .any(|action| matches!(action, Action::Remove(_))),
        );
        assert_eq!(safe_single_removal(&game), None);
    }
    assert!(removable > 0);
}
