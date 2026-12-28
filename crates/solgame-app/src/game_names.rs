use solgame_app::spec_game::SpecGame;
use solgame_core::engine::registry::Family;
pub(crate) const fn family_name(f: Family) -> &'static str {
    match f {
        Family::BakersDozen => "Baker’s Dozen",
        Family::Calculation => "Calculation",
        Family::Canfield => "Canfield",
        Family::Castles => "Castles",
        Family::CellsAndStock => "Cells & stock",
        Family::Fans => "Fans",
        Family::FortyThieves => "Forty Thieves",
        Family::FreeCell => "FreeCell",
        Family::Golf => "Golf",
        Family::Klondike => "Klondike",
        Family::Row => "Accordion",
        Family::Gaps => "Gaps & Montana",
        Family::Hands => "Poker & cribbage",
        Family::Memory => "Memory",
        Family::Pairs => "Pairs",
        Family::Reserves => "Reserves",
        Family::ShortPiles => "Short piles",
        Family::Spider => "Spider",
        Family::Pyramid => "Pyramid",
        Family::Yukon => "Yukon",
        Family::Other => "Other",
    }
}
pub(super) fn families() -> Vec<Family> {
    let mut list = Vec::new();
    for &v in SpecGame::all().iter() {
        let f = v.metadata().family;
        if !list.contains(&f) {
            list.push(f)
        }
    }
    list.sort_by_key(|f| (*f == Family::Other, family_name(*f)));
    list
}
/// Names and searches compare without case, accents and apostrophes.
pub(super) fn plain(text: &str) -> String {
    text.to_lowercase()
        .replace(['’', '\''], "")
        .replace('é', "e")
}

/// How a game is found by the words of a `plain` query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Found {
    ByTitle,
    ByOtherName(&'static str),
}

pub(crate) fn find(title: &str, others: &'static [&'static str], query: &str) -> Option<Found> {
    let title = plain(title);
    let all_in = |name: &str| query.split_whitespace().all(|word| name.contains(word));
    if all_in(&title) {
        return Some(Found::ByTitle);
    }
    let other = others
        .iter()
        .find(|other| all_in(&format!("{title} {}", plain(other))));
    other.map(|other| Found::ByOtherName(other))
}

pub(super) fn match_indices(
    entries: impl Iterator<Item = (usize, SpecGame, bool)>,
    query: &str,
) -> Vec<usize> {
    entries
        .filter(|&(_, game, enabled)| {
            enabled && find(game.title(), game.metadata().other_names, query).is_some()
        })
        .map(|(id, ..)| id)
        .collect()
}

/// How well a game fits a `plain` query, best first: by its whole title, by
/// words of its title, or only by another name.
pub(super) fn closeness(game: SpecGame, query: &str) -> u8 {
    if plain(game.title()) == query.trim() {
        0
    } else if find(game.title(), &[], query).is_some() {
        1
    } else {
        2
    }
}

/// The games that fit what the player typed, best first.
#[cfg(all(feature = "tui", not(target_arch = "wasm32")))]
pub(crate) fn search(games: &[SpecGame], typed: &str) -> Vec<SpecGame> {
    let query = plain(typed);
    let all = games.iter().enumerate().map(|(i, &game)| (i, game, true));
    let mut found: Vec<SpecGame> = match_indices(all, &query)
        .into_iter()
        .map(|i| games[i])
        .collect();
    if !query.trim().is_empty() {
        found.sort_by_key(|&game| closeness(game, &query));
    }
    found
}

/// A game's title, with the other name that the search found it by.
pub(crate) fn found_title(game: SpecGame, query: &str) -> String {
    match find(game.title(), game.metadata().other_names, &plain(query)) {
        Some(Found::ByOtherName(other)) => format!("{} ({other})", game.title()),
        _ => game.title().into(),
    }
}
