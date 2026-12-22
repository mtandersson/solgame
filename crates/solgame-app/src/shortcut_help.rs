use crate::variant::{Navigation, Variant};
use solgame_app::resume::Profile;

const DEAL_ROW: (&str, &str) = ("D", "Deal a row from the stock");
const DRAW_THREE: (&str, &str) = (
    "D",
    "Turn three cards from the stock; recycle the waste if allowed",
);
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
        let Self::Spec(game) = self else {
            return false;
        };
        let spec = game.entry().spec();
        spec.pair.is_some()
            && spec.zones.iter().any(|zone| {
                matches!(zone.role, ZoneRole::Pyramid | ZoneRole::Tableau)
                    && !matches!(zone.layout, Layout::FanDown | Layout::FanRight)
            })
    }

    pub fn specific(self) -> &'static [(&'static str, &'static str)] {
        match self.checkpoint_profile() {
            // Spec games: the keys follow from the piles the game has.
            Some(Profile::Spec(game)) => {
                use solgame_core::engine::ZoneRole;
                if game.entry().metadata().desktop.safe_home {
                    return &[FOUNDATION_SHORTCUT, SAFE_AUTO, HINT_SHORTCUT];
                }
                let spec = game.entry().spec();
                let stock = spec.first_of(ZoneRole::Stock).is_some();
                let foundation = spec.first_of(ZoneRole::Foundation).is_some();
                let once = spec.stock.is_some_and(|stock| {
                    stock.redeals == solgame_core::engine::Redeals::Limited(0)
                });
                let draw = if spec.deal_row.is_some() {
                    DEAL_ROW
                } else if spec.stock.is_some_and(|stock| stock.draw == 3) {
                    DRAW_THREE
                } else {
                    DRAW
                };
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
            Some(Profile::Klondike(_)) => &[
                ("D", "Draw or recycle the stock"),
                FOUNDATION_SHORTCUT,
                ("F6", "Switch Draw One / Draw Three for a new deal"),
                ("F7 / F8", "Toggle safe autoplay / start or stop Finish"),
            ],
            Some(Profile::Thoughtful) => &[
                ("D", "Draw or recycle the stock"),
                FOUNDATION_SHORTCUT,
                ("F7 / F8", "Toggle safe autoplay / start or stop Finish"),
            ],
            Some(Profile::Yukon | Profile::Russian) => &[
                FOUNDATION_SHORTCUT,
                ("F7 / F8", "Toggle safe autoplay / start or stop Finish"),
            ],
            Some(Profile::Easthaven) => &[
                ("D", "Deal a stock row to the tableau; no redeal"),
                FOUNDATION_SHORTCUT,
                ("F7 / F8", "Toggle safe autoplay / start or stop Finish"),
            ],
            Some(Profile::Whitehead) => &[
                ("D", "Draw one card from the stock; no redeal"),
                FOUNDATION_SHORTCUT,
                ("F7 / F8", "Toggle safe autoplay / start or stop Finish"),
            ],
            // These resolve to spec games; the profiles remain for old saves.
            Some(Profile::PyramidSinglePass | Profile::GolfNonWrapping) => &[DRAW_ONCE],
            Some(
                Profile::SpiderOne
                | Profile::SpiderTwo
                | Profile::SpiderFour
                | Profile::Spiderette
                | Profile::FreeCell
                | Profile::Bakers
                | Profile::EightOff
                | Profile::Seahaven,
            )
            | None => &[("Enter on stock", "Deal a row when allowed")],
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
        "F5",
        "Open statistics and past deals (F result, G this game)",
    ),
    SHORTCUTS_HELP,
    ("F9 / F10", "Open the game catalog"),
    #[cfg(not(target_arch = "wasm32"))]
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
        "F5",
        "Open statistics and past deals (F result, G this game)",
    ),
    SHORTCUTS_HELP,
    ("F9 / F10", "Open the game catalog"),
    #[cfg(not(target_arch = "wasm32"))]
    ("F11 / F12", "Save the current deal / resume the saved deal"),
    ("Esc", "Cancel a confirmation or overlay"),
];
pub const COMMON: &[(&str, &str)] = &[
    ("Tab / Shift+Tab / ← →", "Move focus between piles"),
    ("↑ / ↓", "Move focus within a pile"),
    ("Enter / Space", "Select or move a card or sequence"),
    ("H", "Show the next legal move hint"),
    PEEK,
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
        "F5",
        "Open statistics and past deals (F result, G this game)",
    ),
    SHORTCUTS_HELP,
    ("F9 / F10", "Change game / browse the game catalog"),
    #[cfg(not(target_arch = "wasm32"))]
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
        "F5",
        "Open statistics and past deals (F result, G this game)",
    ),
    SHORTCUTS_HELP,
    ("F9 / F10", "Change game / browse the game catalog"),
    #[cfg(not(target_arch = "wasm32"))]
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
            Variant::DrawOne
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
        assert_eq!(Variant::DrawOne.specific(), Variant::DrawThree.specific());
        for &variant in crate::variant::VARIANTS.iter() {
            let common = variant.common_shortcuts();
            assert!(common.iter().any(|(key, _)| *key == "F11 / F12"));
            assert!(common.contains(&SHORTCUTS_HELP));
            assert!(common.iter().any(|(key, _)| *key == "F5"));
            // Nineteen rows at the renderer's 22 px spacing end at y537,
            // safely above the Help body bottom at y582.
            assert!(common.len() + variant.specific().len() <= 19);
            assert!(common.iter().any(|(key, _)| *key == "H"));
            assert_eq!(
                variant.specific().contains(&FOUNDATION_SHORTCUT),
                matches!(variant, |Variant::DrawOne| Variant::DrawThree
                    | Variant::Thoughtful
                    | Variant::Whitehead
                    | Variant::Easthaven
                    | Variant::Yukon
                    | Variant::Russian)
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
