//! See docs/wikipedia-links.md for the rule comparison.
//! Further reading from https://en.wikipedia.org/wiki/List_of_solitaire_games.
//! Use built-in IDs so a player's own game with the same title never inherits
//! a link. Some articles cover several variants. Double Klondike on Wikipedia
//! is a two-player game, and Courtyard points to Deuces there.
const ARTICLES: &[(&str, &str)] = &[
    ("accordion", "Accordion_(card_game)"),
    ("aces-up", "Aces_Up"),
    ("acme", "Acme_(card_game)"),
    ("australian-patience", "Australian_Patience"),
    ("bakers", "Baker's_Game"),
    ("bakers-dozen", "Baker's_Dozen_(card_game)"),
    ("beleaguered-castle", "Beleaguered_Castle"),
    ("betsy-ross", "Betsy_Ross_(solitaire)"),
    ("black-hole", "Black_Hole_(card_game)"),
    ("bristol", "Bristol_(card_game)"),
    ("calculation", "Calculation_(card_game)"),
    ("canfield", "Canfield_(solitaire)"),
    ("chameleon", "Canfield_(solitaire)#Variations"),
    ("chessboard", "Chessboard_(solitaire)"),
    ("citadel", "Citadel_(solitaire)"),
    ("clock", "Clock_(card_game)"),
    ("congress", "Congress_(card_game)"),
    ("crescent", "Crescent_(solitaire)"),
    ("crescent-four", "Crescent_(solitaire)"),
    ("cruel", "Cruel_(solitaire)"),
    ("diplomat", "Diplomat_(card_game)"),
    ("doublets", "Doublets_(solitaire)"),
    ("eagle-wing", "Eagle_Wing"),
    ("easthaven", "Easthaven_(solitaire)"),
    ("eight-off", "Eight_Off"),
    ("elevens", "Elevens"),
    ("emperor", "Emperor_(card_game)"),
    ("five-piles", "Five_Piles_(solitaire)"),
    ("flower-garden", "Flower_Garden_(solitaire)"),
    ("fortress", "Fortress_(card_game)"),
    ("fortunes-favor", "Fortune's_Favor"),
    ("forty-thieves", "Napoleon_at_St_Helena"),
    ("four-seasons", "Four_Seasons_(card_game)"),
    ("fourteen-out", "Fourteen_Out"),
    ("freecell", "FreeCell"),
    ("gaps", "Gaps"),
    ("giza", "Giza_(solitaire)"),
    ("golf-non-wrapping", "Golf_(patience)"),
    ("indian", "Indian_(solitaire)"),
    ("interregnum", "Interregnum_(card_game)"),
    ("king-albert", "King_Albert_(card_game)"),
    ("klondike-draw1", "Klondike_(solitaire)"),
    ("klondike-draw3", "Klondike_(solitaire)"),
    ("la-belle-lucie", "La_Belle_Lucie"),
    ("limited", "Limited_(solitaire)"),
    ("maria", "Maria_(solitaire)"),
    ("monte-carlo", "Monte_Carlo_(card_game)"),
    ("mrs-mop", "Mrs._Mop"),
    ("napoleons-square", "Napoleon's_Square"),
    ("nestor", "Nestor_(solitaire)"),
    ("number-ten", "Number_Ten_(solitaire)"),
    ("odd-and-even", "Odd_and_Even"),
    ("parliament", "Congress_(solitaire)"),
    ("penguin", "Penguin_(solitaire)"),
    ("portuguese-solitaire", "Portuguese_Solitaire"),
    ("rank-and-file", "Rank_and_File_(solitaire)"),
    ("russian", "Yukon_(solitaire)"),
    ("scorpion", "Scorpion_(solitaire)"),
    ("seahaven-towers", "Seahaven_Towers"),
    ("shamrocks", "Shamrocks"),
    ("simple-simon", "Simple_Simon_(solitaire)"),
    ("sir-tommy", "Sir_Tommy"),
    ("sixty-thieves", "Sixty_Thieves_(solitaire)"),
    ("spider-1suit", "Spider_(solitaire)"),
    ("spider-2suit", "Spider_(solitaire)"),
    ("spider-4suit", "Spider_(solitaire)"),
    ("spiderette", "Spiderette"),
    ("stonewall", "Stonewall_(solitaire)"),
    ("streets", "Streets_(solitaire)"),
    ("streets-and-alleys", "Streets_and_Alleys"),
    ("thirteens", "Thirteens_(solitaire)"),
    ("three-blind-mice", "Three_Blind_Mice_(solitaire)"),
    ("thumb-and-pouch", "Thumb_and_Pouch"),
    ("trefoil", "Trefoil_(solitaire)"),
    ("tripeaks-non-wrapping", "Tri_Peaks_(game)"),
    ("wasp", "Wasp_(solitaire)"),
    ("westcliff", "Westcliff_(card_game)"),
    ("whitehead", "Whitehead_(solitaire)"),
    ("will-o-the-wisp", "Will_o'_the_Wisp_(solitaire)"),
    ("yukon", "Yukon_(solitaire)"),
];

pub fn article(id: &str) -> Option<&'static str> {
    ARTICLES
        .binary_search_by_key(&id, |&(key, _)| key)
        .ok()
        .map(|index| ARTICLES[index].1)
}

#[test]
fn links_cover_only_known_games_and_are_searchable() {
    for &(id, page) in ARTICLES {
        assert!(
            solgame_core::engine::registry::lookup_str(id).is_some(),
            "{id}"
        );
        assert_eq!(article(id), Some(page));
    }
    assert_eq!(article("klondike-draw3"), Some("Klondike_(solitaire)"));
    for id in [
        "castles-in-spain",
        "double-klondike",
        "batsford",
        "big-harp",
        "vertical",
        "alaska",
    ] {
        assert_eq!(article(id), None, "{id}");
    }
    assert_eq!(article("custom"), None);
}
