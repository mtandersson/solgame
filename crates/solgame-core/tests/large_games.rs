//! Openings, legal moves, endings and replays of the three- and four-deck games.

use solgame_core::engine::{
    registry, save::SaveGame, Action, Game as _, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::Rank;

/// ID, decks, foundations, columns, cells, and cards left in the stock.
const GAMES: [(&str, u8, usize, usize, usize, usize); 29] = [
    ("triple-klondike", 3, 12, 13, 0, 65),
    ("quadruple-klondike", 4, 16, 16, 0, 72),
    ("quadruple-trigon", 4, 16, 16, 0, 72),
    ("triple-easthaven", 3, 12, 12, 0, 120),
    ("triple-yukon", 3, 12, 13, 0, 0),
    ("quadruple-yukon", 4, 16, 16, 0, 0),
    ("triple-russian", 3, 12, 13, 0, 0),
    ("sixty-thieves", 3, 12, 12, 0, 96),
    ("eighty-thieves", 4, 16, 10, 0, 128),
    ("double-limited", 4, 16, 16, 0, 160),
    ("marie-rose", 3, 12, 12, 0, 96),
    ("malmaison", 4, 16, 10, 0, 128),
    ("triple-interchange", 3, 12, 9, 0, 75),
    ("quadruple-interchange", 4, 16, 11, 0, 87),
    ("triple-freecell", 3, 12, 13, 10, 0),
    ("freecell-three-deck", 3, 12, 12, 12, 0),
    ("freecell-four-deck", 4, 16, 14, 14, 0),
    ("spider-three-deck", 3, 12, 12, 0, 102),
    ("big-spider", 3, 12, 13, 0, 78),
    ("huge-spider", 4, 16, 20, 0, 100),
    ("triple-scorpion", 3, 12, 13, 0, 0),
    ("triple-canfield", 3, 12, 7, 0, 122),
    ("quadruple-canfield", 4, 16, 8, 0, 160),
    ("three-demons", 3, 12, 9, 0, 98),
    ("racing-aces", 3, 16, 6, 0, 111),
    ("double-aces-and-kings", 4, 16, 8, 0, 148),
    ("leap-year", 4, 16, 8, 0, 184),
    ("castle-mount", 3, 12, 12, 0, 0),
    ("triple-fourteens", 3, 0, 24, 0, 0),
];

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn held(game: &RuleGame, role: ZoneRole) -> usize {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&zone| game.zone(zone).len()).sum()
}

#[test]
fn openings_use_every_card_of_every_deck() {
    for (id, decks, homes, columns, cells, stock) in GAMES {
        let game = start(id, 7);
        let spec = game.spec();
        assert_eq!(spec.decks, decks, "{id}");
        assert_eq!(spec.zones_of(ZoneRole::Foundation).len(), homes, "{id}");
        assert_eq!(spec.zones_of(ZoneRole::Tableau).len(), columns, "{id}");
        assert_eq!(spec.zones_of(ZoneRole::Cell).len(), cells, "{id}");
        assert_eq!(held(&game, ZoneRole::Stock), stock, "{id}");
        let mut copies = std::collections::HashMap::new();
        for zone in 0..spec.zones.len() {
            for state in game.zone(ZoneId(zone as u16)) {
                let face = (state.card.suit as u8, state.card.rank.value());
                *copies.entry(face).or_insert(0) += 1;
            }
        }
        assert_eq!(copies.len(), 52, "{id}");
        assert!(copies.values().all(|&count| count == decks), "{id}");
        // Every home can be filled, or the game could never be won.
        let room: usize = spec
            .zones_of(ZoneRole::Foundation)
            .iter()
            .map(|zone| usize::from(spec.zones[zone.index()].capacity.unwrap()))
            .sum();
        assert!(homes == 0 || room == 52 * usize::from(decks), "{id}");
    }
}

#[test]
fn long_games_undo_replay_and_survive_a_save() {
    for (id, ..) in GAMES {
        let opening = start(id, 11);
        let mut game = opening.clone();
        let mut played: Vec<Action> = Vec::new();
        // A fixed but varied line, long enough to go through the stock.
        for turn in 0..300_usize {
            let actions = game.legal_actions();
            if actions.is_empty() || game.is_won() {
                break;
            }
            let action = actions[(turn * 7 + 3) % actions.len()];
            game.apply(action).unwrap();
            played.push(action);
        }
        assert!(played.len() > 10, "{id}: only {} moves", played.len());

        let mut again = opening.clone();
        for &action in &played {
            again.apply(action).unwrap();
        }
        assert_eq!(again.view(), game.view(), "{id}: replay");

        let mut save = SaveGame::new(game.deal_id());
        save.actions = played;
        let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
        assert_eq!(saved.replay().unwrap().view(), game.view(), "{id}: save");

        while game.undo() {}
        assert_eq!(game.view(), opening.view(), "{id}: undo");
    }
}

/// Every rule that differs from the smaller game it was made from.
#[test]
fn rules_that_differ_from_the_smaller_games() {
    use solgame_core::engine::{EmptyAccepts, MaxRun, MoveRule, Redeals, RuleGame};
    let columns = |game: &RuleGame| {
        let rules = &game.spec().rules;
        *rules
            .iter()
            .find(|r| r.from == ZoneRole::Tableau && r.to == ZoneRole::Tableau)
            .unwrap()
    };
    for id in [
        "triple-klondike",
        "quadruple-klondike",
        "triple-canfield",
        "three-demons",
    ] {
        let stock = start(id, 1).spec().stock.unwrap();
        assert_eq!((stock.draw, stock.redeals), (3, Redeals::Unlimited), "{id}");
    }
    for id in ["triple-easthaven", "triple-interchange", "castle-mount"] {
        assert_eq!(columns(&start(id, 1)).empty, EmptyAccepts::Any, "{id}");
    }
    for id in ["marie-rose", "malmaison"] {
        assert_eq!(columns(&start(id, 1)).max_run, MaxRun::Unlimited, "{id}");
    }
    let mount = columns(&start("castle-mount", 1)).max_run;
    assert_eq!(mount, MaxRun::UnlimitedWithEmptyBuffers);
    for id in ["sixty-thieves", "eighty-thieves", "double-limited"] {
        let rule = columns(&start(id, 1));
        assert_eq!(rule.max_run, MaxRun::OneWithEmptyBuffers, "{id}");
    }
    let demons = start("three-demons", 1);
    let into_columns = |r: &&MoveRule| r.to == ZoneRole::Tableau;
    for rule in demons.spec().rules.iter().filter(into_columns) {
        assert_eq!(rule.empty, EmptyAccepts::BelowFoundationBase);
    }
    let base = demons.zone(demons.spec().zones_of(ZoneRole::Foundation)[0])[0];
    let vacant = demons.vacancy(demons.spec().zones_of(ZoneRole::Tableau)[0]);
    let below = vacant.unwrap().rank.unwrap().value();
    assert_eq!(below % 13 + 1, base.card.rank.value());
    let game = start("leap-year", 1);
    for home in game.spec().zones_of(ZoneRole::Foundation) {
        assert_eq!(game.zone(home)[0].card.rank, Rank::Ace);
    }
}

#[test]
fn the_last_stock_row_of_spider_three_deck_is_a_short_one() {
    let mut game = start("spider-three-deck", 5);
    for left in [90, 78, 66, 54, 42, 30, 18, 6, 0] {
        game.apply(Action::DealRow).unwrap();
        // A run may complete by chance, but the stock only shrinks by its rows.
        assert_eq!(held(&game, ZoneRole::Stock), left);
    }
    assert!(game.apply(Action::DealRow).is_err());
}

/// How much a simple player likes a move; nothing below one is worth playing.
fn appeal(game: &RuleGame, action: Action) -> u8 {
    use ZoneRole::{Foundation, Reserve, Tableau, Waste};
    let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
    let Action::Move { from, to, count } = action else {
        return 1;
    };
    match (role(from), role(to)) {
        (Foundation, _) => 0,
        (_, Foundation) => 9,
        (Reserve, _) => 8,
        (Waste, _) => 5,
        (Tableau, Tableau) => {
            let below = game.zone(from).len() - usize::from(count);
            match below.checked_sub(1).map(|top| game.zone(from)[top].face_up) {
                Some(false) => 7,
                None if !game.zone(to).is_empty() => 6,
                _ => 0,
            }
        }
        _ => 0,
    }
}

/// Three and four decks can be played to the end, also from a save.
#[test]
fn whole_games_can_be_won_and_restored() {
    for id in ["triple-klondike", "quadruple-canfield"] {
        let mut game = start(id, 0);
        let mut save = SaveGame::new(game.deal_id());
        while !game.is_won() {
            assert!(save.actions.len() < 1000, "{id} is not getting anywhere");
            let actions = game.legal_actions();
            let best = actions
                .into_iter()
                .max_by_key(|&action| appeal(&game, action))
                .unwrap();
            game.apply(best).unwrap();
            save.actions.push(best);
        }
        let all = 52 * usize::from(game.spec().decks);
        assert_eq!(held(&game, ZoneRole::Foundation), all, "{id}");
        // A finished deal is not resumed, so save just before the last move.
        let last = save.actions.pop().unwrap();
        let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
        let mut restored = saved.replay().unwrap();
        restored.apply(last).unwrap();
        assert!(restored.is_won(), "{id}");
    }
}
