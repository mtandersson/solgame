use crate::variant::{Navigation, Variant};
use solgame_core::engine::klondike::{KLONDIKE_DRAW1, KLONDIKE_DRAW3};

const FINISH_KEYS: (&str, &str) = ("F7 / F8", "Toggle safe autoplay / start or stop Finish");
const DEAL_ROW: (&str, &str) = ("D", "Deal a row from the stock");
const DRAW_THREE: (&str, &str) = (
    "D",
    "Turn three cards from the stock; recycle the waste if allowed",
);
const TURN_COLUMNS: (&str, &str) = ("D", "Bring every bottom card to the top of its pile");
const TURN_COLUMNS_DOWN: (&str, &str) = ("D", "Put every top card at the bottom of its pile");
const DRAW: (&str, &str) = ("D", "Draw from the stock; recycle the waste if allowed");
const SAFE_AUTO: (&str, &str) = ("F7", "Toggle safe autoplay");
const DRAW_ONCE: (&str, &str) = ("D", "Draw from the stock; no redeal");
/// Pointer destinations are configured independently of Q in Options.
const SPEC_FOUNDATION: (&str, &str) = (
    "Q",
    "Move the selected or focused card to a legal foundation",
);
const SHORTCUTS_HELP: (&str, &str) = ("?", "Open Help on the Shortcuts tab");
const PEEK: (&str, &str) = (
    "Ctrl+Right-click / V",
    "Inspect a partly covered face-up card · arrows browse · Esc closes",
);
const FITS: (&str, &str) = (
    "Hold on a pile",
    "Light up open cards that fit · yellow now, blue once free",
);
const HINT_SHORTCUT: (&str, &str) = ("H", "Show a hint; press again for the next move");
const FOUNDATION_SHORTCUT: (&str, &str) = (
    "Q / Right-click",
    "To foundation: selected or focused / under pointer",
);

impl Variant {
    pub fn common_shortcuts(self) -> &'static [(&'static str, &'static str)] {
        if matches!(self, Self::Spec(game) if game.id() == solgame_core::engine::golf::GOLF_NON_WRAPPING)
        {
            return GOLF_COMMON;
        }
        match self.navigation() {
            Navigation::ExposedCards => PYRAMID_COMMON,
            // Pair games on a grid or beside columns also move between rows.
            Navigation::Piles if self.pairs_in_rows() => PAIR_ROWS_COMMON,
            Navigation::Piles => COMMON,
        }
    }

    fn pairs_in_rows(self) -> bool {
        use solgame_core::engine::{Layout, ZoneRole};
        let Self::Spec(game) = self;
        let spec = game.entry().spec();
        spec.pair.is_some()
            && spec.zones.iter().any(|zone| {
                matches!(zone.role, ZoneRole::Pyramid | ZoneRole::Tableau)
                    && !matches!(zone.layout, Layout::FanDown | Layout::FanRight)
            })
    }

    pub fn specific(self) -> &'static [(&'static str, &'static str)] {
        // The keys follow from the piles the game has, except that the
        // Klondike family also has F6 and F8.
        let Self::Spec(game) = self;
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
        if game.entry().metadata().desktop.safe_home {
            return &[FOUNDATION_SHORTCUT, SAFE_AUTO, HINT_SHORTCUT];
        }
        let spec = game.entry().spec();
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
}

pub const PYRAMID_COMMON: &[(&str, &str)] = &[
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
    ("H", "Show the next legal move hint"),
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
    ("F9 / F10", "Open the game catalog"),
    ("F11 / F12", "Save the current deal / resume the saved deal"),
    ("Esc", "Cancel a selection, confirmation, or overlay"),
];
const GOLF_COMMON: &[(&str, &str)] = &[
    ("Tab / Shift+Tab / ← →", "Focus the stock or a column"),
    (
        "Enter / Space",
        "Play the focused end card or draw from stock",
    ),
    ("H", "Show the next legal move hint"),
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
        "Appearance panel / change table, faces, or backs",
    ),
    (
        "F5 / L",
        "Open statistics / past deals (F result, G this game)",
    ),
    SHORTCUTS_HELP,
    ("F9 / F10", "Open the game catalog"),
    ("F11 / F12", "Save the current deal / resume the saved deal"),
    ("Esc", "Cancel a confirmation or overlay"),
];
pub const COMMON: &[(&str, &str)] = &[
    ("Tab / Shift+Tab / ← →", "Move focus between piles"),
    ("↑ / ↓", "Move focus within a pile"),
    ("Enter / Space", "Select or move a card or sequence"),
    ("H", "Show the next legal move hint"),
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

pub const PAIR_ROWS_COMMON: &[(&str, &str)] = &[
    (
        "Tab / Shift+Tab / ← →",
        "Move focus between cards that can be played",
    ),
    (
        "↑ / ↓",
        "Move to the row above or below; in a column, within it",
    ),
    ("Enter / Space", "Select or remove cards, or use the stock"),
    ("H", "Show the next legal move hint"),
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
        let help = |id| Variant::from_favorite_key(id).unwrap().common_shortcuts();
        for id in ["giza", "monte-carlo"] {
            assert_eq!(help(id), PAIR_ROWS_COMMON, "{id}");
        }
        assert_eq!(help("fourteen-out"), COMMON);
    }
    #[test]
    fn single_pass_games_do_not_offer_to_recycle() {
        let specific = |id| Variant::from_favorite_key(id).unwrap().specific();
        assert!(specific("pyramid").contains(&DRAW_ONCE));
        assert!(!specific("pyramid").contains(&DRAW));
    }
    #[test]
    fn variant_specific_actions_are_not_advertised_on_other_games() {
        assert_eq!(
            Variant::DRAW_ONE
                .specific()
                .iter()
                .map(|row| row.0)
                .collect::<Vec<_>>(),
            ["D", FOUNDATION_SHORTCUT.0, "F6", "F7 / F8"]
        );
        assert_eq!(
            crate::spider_spec("freecell")
                .specific()
                .iter()
                .map(|row| row.0)
                .collect::<Vec<_>>(),
            [FOUNDATION_SHORTCUT.0, "F7", "H"],
        );
        assert_eq!(crate::spider_spec("spider-1suit").specific()[0].0, "D");
        assert!(!COMMON
            .iter()
            .any(|(key, _)| ["D", "Q", "F6", "F7 / F8"].contains(key)));
        assert_eq!(Variant::DRAW_ONE.specific(), Variant::DRAW_THREE.specific());
        for &variant in crate::variant::VARIANTS.iter() {
            let common = variant.common_shortcuts();
            assert!(common.iter().any(|(key, _)| *key == "F11 / F12"));
            assert!(common.contains(&SHORTCUTS_HELP));
            assert!(common.iter().any(|(key, _)| *key == "F5 / L"));
            // Twenty rows at the renderer's 22 px spacing end at y559,
            // safely above the Help body bottom at y582.
            assert!(common.len() + variant.specific().len() <= 20);
            assert!(common.iter().any(|(key, _)| *key == "H"));
            assert_eq!(
                variant.specific().contains(&FOUNDATION_SHORTCUT),
                ["thoughtful", "whitehead", "easthaven", "yukon", "russian",]
                    .iter()
                    .any(|id| variant == crate::spider_spec(id))
                    || [Variant::DRAW_ONE, Variant::DRAW_THREE].contains(&variant)
                    || ["freecell", "bakers", "eight-off", "seahaven-towers"]
                        .iter()
                        .any(|id| variant == crate::spider_spec(id))
            );
        }
        assert!(Variant::from_favorite_key("pyramid")
            .unwrap()
            .common_shortcuts()
            .iter()
            .any(|(key, _)| *key == "↑ / ↓"));
    }
}
