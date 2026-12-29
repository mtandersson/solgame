use solgame_app::spec_game::SpecGame;
use solgame_core::engine::klondike::{KLONDIKE_DRAW1, KLONDIKE_DRAW3};
use solgame_core::engine::registry::Navigation;

/// A key and what it does.
type Shortcut = (&'static str, &'static str);

const FINISH_KEYS: Shortcut = ("F7 / F8", "Toggle safe autoplay / start or stop Finish");
const DEAL_ROW: Shortcut = ("D", "Deal a row from the stock");
const DRAW_THREE: Shortcut = (
    "D",
    "Turn three cards from the stock; recycle the waste if allowed",
);
const TURN_COLUMNS: Shortcut = ("D", "Bring every bottom card to the top of its pile");
const TURN_COLUMNS_DOWN: Shortcut = ("D", "Put every top card at the bottom of its pile");
const DRAW: Shortcut = ("D", "Draw from the stock; recycle the waste if allowed");
const SAFE_AUTO: Shortcut = ("F7", "Toggle safe autoplay");
const DRAW_ONCE: Shortcut = ("D", "Draw from the stock; no redeal");
/// Pointer destinations are configured independently of Q in Options.
const SPEC_FOUNDATION: Shortcut = (
    "Q",
    "Move the selected or focused card to a legal foundation",
);
const SHORTCUTS_HELP: Shortcut = ("?", "Open Help on the Shortcuts tab");
const PEEK: Shortcut = (
    "Ctrl+Right-click / V",
    "Inspect a partly covered face-up card · arrows browse · Esc closes",
);
const FITS: Shortcut = (
    "Hold on a pile",
    "Light up what fits, or where an inner card goes · yellow now, blue once free",
);
const HINT_SHORTCUT: Shortcut = ("H", "Show a hint; press again for the next move");
const FOUNDATION_SHORTCUT: Shortcut = (
    "Q / Right-click",
    "To foundation: selected or focused / under pointer",
);

/// The keys that work in every game, after how this one moves the focus.
pub fn common(game: SpecGame) -> Vec<Shortcut> {
    [focus(game), SHARED].concat()
}

fn focus(game: SpecGame) -> &'static [Shortcut] {
    if game.id() == solgame_core::engine::golf::GOLF_NON_WRAPPING {
        return GOLF_FOCUS;
    }
    match game.navigation() {
        Navigation::ExposedCards => PYRAMID_FOCUS,
        // Pair games on a grid or beside columns also move between rows.
        Navigation::Piles if pairs_in_rows(game) => PAIR_ROWS_FOCUS,
        Navigation::Piles => PILES_FOCUS,
    }
}

fn pairs_in_rows(game: SpecGame) -> bool {
    use solgame_core::engine::{Layout, ZoneRole};
    let spec = game.spec();
    spec.pair.is_some()
        && spec.zones.iter().any(|zone| {
            matches!(zone.role, ZoneRole::Pyramid | ZoneRole::Tableau)
                && !matches!(zone.layout, Layout::FanDown | Layout::FanRight)
        })
}

pub fn specific(game: SpecGame) -> &'static [Shortcut] {
    // The keys follow from the piles the game has, except that the
    // Klondike family also has F6 and F8.
    use solgame_core::engine::ZoneRole;
    let id = game.id();
    // The player's own rules of one of these games keep its keys, less F6.
    let base = id.split_once("--").map_or(id, |(base, _)| base);
    match base {
        KLONDIKE_DRAW1 | KLONDIKE_DRAW3 if base == id => {
            return &[
                ("D", "Draw or recycle the stock"),
                FOUNDATION_SHORTCUT,
                ("F6", "Switch Draw One / Draw Three for a new deal"),
                FINISH_KEYS,
            ]
        }
        KLONDIKE_DRAW1 | KLONDIKE_DRAW3 | "thoughtful" => {
            return &[
                ("D", "Draw or recycle the stock"),
                FOUNDATION_SHORTCUT,
                FINISH_KEYS,
            ]
        }
        "yukon" | "russian" => return &[FOUNDATION_SHORTCUT, FINISH_KEYS],
        "easthaven" => {
            return &[
                ("D", "Deal a stock row to the tableau; no redeal"),
                FOUNDATION_SHORTCUT,
                FINISH_KEYS,
            ]
        }
        "whitehead" => {
            return &[
                ("D", "Draw one card from the stock; no redeal"),
                FOUNDATION_SHORTCUT,
                FINISH_KEYS,
            ]
        }
        _ => {}
    }
    if game.metadata().desktop.safe_home {
        return &[FOUNDATION_SHORTCUT, SAFE_AUTO, HINT_SHORTCUT];
    }
    let spec = game.spec();
    let stock = spec.first_of(ZoneRole::Stock).is_some();
    let foundation = spec.first_of(ZoneRole::Foundation).is_some();
    let once = spec
        .stock
        .is_some_and(|stock| stock.redeals == solgame_core::engine::Redeals::Limited(0));
    let draw = if spec.deal_row.is_some() {
        DEAL_ROW
    } else if spec.stock.is_some_and(|stock| stock.draw == 3) {
        DRAW_THREE
    } else {
        DRAW
    };
    if spec.rotations.is_some() {
        if spec.turns_down() {
            return &[TURN_COLUMNS_DOWN, SPEC_FOUNDATION, HINT_SHORTCUT];
        }
        return &[TURN_COLUMNS, SPEC_FOUNDATION, HINT_SHORTCUT];
    }
    match (stock, foundation, draw) {
        (true, true, DEAL_ROW) => &[DEAL_ROW, SPEC_FOUNDATION, HINT_SHORTCUT],
        (true, true, DRAW_THREE) => &[DRAW_THREE, SPEC_FOUNDATION, HINT_SHORTCUT],
        (true, true, _) if once => &[DRAW_ONCE, SPEC_FOUNDATION, HINT_SHORTCUT],
        (true, true, _) => &[DRAW, SPEC_FOUNDATION, HINT_SHORTCUT],
        (true, false, DEAL_ROW) => &[DEAL_ROW, HINT_SHORTCUT],
        (true, false, DRAW_THREE) => &[DRAW_THREE, HINT_SHORTCUT],
        (true, false, _) if once => &[DRAW_ONCE, HINT_SHORTCUT],
        (true, false, _) => &[DRAW, HINT_SHORTCUT],
        (false, true, _) => &[SPEC_FOUNDATION, HINT_SHORTCUT],
        (false, false, _) => &[HINT_SHORTCUT],
    }
}

const PYRAMID_FOCUS: &[Shortcut] = &[
    (
        "Tab / Shift+Tab / ← →",
        "Focus the next or previous exposed card or stock",
    ),
    (
        "↑ / ↓",
        "Focus the nearest exposed card in the row above or below",
    ),
    (
        "Enter / Space",
        "Select an exposed card, remove a king, or draw",
    ),
];
const GOLF_FOCUS: &[Shortcut] = &[
    ("Tab / Shift+Tab / ← →", "Focus the stock or a column"),
    (
        "Enter / Space",
        "Play the focused end card or draw from stock",
    ),
];
const PILES_FOCUS: &[Shortcut] = &[
    ("Tab / Shift+Tab / ← →", "Move focus between piles"),
    ("↑ / ↓", "Move focus within a pile"),
    ("Enter / Space", "Select or move a card or sequence"),
];
const PAIR_ROWS_FOCUS: &[Shortcut] = &[
    (
        "Tab / Shift+Tab / ← →",
        "Move focus between cards that can be played",
    ),
    (
        "↑ / ↓",
        "Move to the row above or below; in a column, within it",
    ),
    ("Enter / Space", "Select or remove cards, or use the stock"),
];
const SHARED: &[Shortcut] = &[
    (
        "H / M",
        "Show the next hint / show or hide all hints at once",
    ),
    PEEK,
    FITS,
    ("U / Ctrl+Z", "Undo the last move"),
    ("Ctrl+Y / Ctrl+Shift+Z", "Redo the last undone move"),
    (
        "R / N / P / O",
        "Replay deal / new deal / pause or resume / card overview",
    ),
    (
        "Ctrl+G / Ctrl+C / Ctrl+O",
        "Select a deal / copy its number / copy the game state",
    ),
    (
        "A / F2 / F3 / F4",
        "Appearance panel / change table, faces, or backs (M: reduced motion)",
    ),
    (
        "F5 / L",
        "Open statistics / past deals (F result, G this game)",
    ),
    SHORTCUTS_HELP,
    ("F9 / F10", "Change game / browse the game catalog"),
    ("F11 / F12", "Save the current deal / resume the saved deal"),
    ("Esc", "Cancel a selection, confirmation, or overlay"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pair_games_describe_row_movement_only_where_there_are_rows() {
        let help = |id| focus(SpecGame::from_key(id).unwrap());
        for id in ["giza", "monte-carlo"] {
            assert_eq!(help(id), PAIR_ROWS_FOCUS, "{id}");
        }
        assert_eq!(help("fourteen-out"), PILES_FOCUS);
    }
    #[test]
    fn single_pass_games_do_not_offer_to_recycle() {
        let keys = |id| specific(SpecGame::from_key(id).unwrap());
        assert!(keys("pyramid").contains(&DRAW_ONCE));
        assert!(!keys("pyramid").contains(&DRAW));
    }
    #[test]
    fn variant_specific_actions_are_not_advertised_on_other_games() {
        assert_eq!(
            specific(SpecGame::DRAW_ONE)
                .iter()
                .map(|row| row.0)
                .collect::<Vec<_>>(),
            ["D", FOUNDATION_SHORTCUT.0, "F6", "F7 / F8"]
        );
        assert_eq!(
            specific(crate::spider_spec("freecell"))
                .iter()
                .map(|row| row.0)
                .collect::<Vec<_>>(),
            [FOUNDATION_SHORTCUT.0, "F7", "H"],
        );
        assert_eq!(specific(crate::spider_spec("spider-1suit"))[0].0, "D");
        assert!(![PILES_FOCUS, SHARED]
            .concat()
            .iter()
            .any(|(key, _)| ["D", "Q", "F6", "F7 / F8"].contains(key)));
        assert_eq!(specific(SpecGame::DRAW_ONE), specific(SpecGame::DRAW_THREE));
        for &variant in SpecGame::all().iter() {
            let shown = common(variant);
            assert!(shown.iter().any(|(key, _)| *key == "F11 / F12"));
            assert!(shown.contains(&SHORTCUTS_HELP));
            assert!(shown.iter().any(|(key, _)| *key == "F5 / L"));
            // Twenty rows at the renderer's 22 px spacing end at y559,
            // safely above the Help body bottom at y582.
            assert!(shown.len() + specific(variant).len() <= 20);
            assert!(shown.iter().any(|(key, _)| *key == "H / M"));
            assert_eq!(
                specific(variant).contains(&FOUNDATION_SHORTCUT),
                ["thoughtful", "whitehead", "easthaven", "yukon", "russian",]
                    .iter()
                    .any(|id| variant == crate::spider_spec(id))
                    || [SpecGame::DRAW_ONE, SpecGame::DRAW_THREE].contains(&variant)
                    || ["freecell", "bakers", "eight-off", "seahaven-towers"]
                        .iter()
                        .any(|id| variant == crate::spider_spec(id))
            );
        }
        assert!(common(SpecGame::from_key("pyramid").unwrap())
            .iter()
            .any(|(key, _)| *key == "↑ / ↓"));
    }
}
