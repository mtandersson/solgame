use crate::variant::{Navigation, Variant};
use solgame_app::resume::Profile;

const FOUNDATION_SHORTCUT: (&str, &str) = (
    "Q / Right-click",
    "To foundation: selected or focused / under pointer",
);

impl Variant {
    pub fn common_shortcuts(self) -> &'static [(&'static str, &'static str)] {
        if matches!(self, Self::Golf) {
            return GOLF_COMMON;
        }
        match self.navigation() {
            Navigation::Piles => COMMON,
            Navigation::ExposedCards => PYRAMID_COMMON,
        }
    }

    pub const fn specific(self) -> &'static [(&'static str, &'static str)] {
        match self.checkpoint_profile() {
            Some(
                Profile::FortyThieves
                | Profile::SilkRoad
                | Profile::Switchback
                | Profile::MoonLadder
                | Profile::PaintedSteps
                | Profile::TidalRing
                | Profile::HighMeadow
                | Profile::HarborLights
                | Profile::SnowBridge
                | Profile::MirrorHall
                | Profile::PocketParade
                | Profile::Kingfisher
                | Profile::GlassArcade
                | Profile::LanternWalk
                | Profile::ThreeKeys
                | Profile::SilverSpire
                | Profile::CrownRelay
                | Profile::RedwoodTrail
                | Profile::NorthWind
                | Profile::AmberLock
                | Profile::Rainfall
                | Profile::SunriseRidge
                | Profile::Crosscurrent
                | Profile::StoneOrchard
                | Profile::KingsFerry
                | Profile::SpiralCourt
                | Profile::SlateQuarry
                | Profile::RiverJunction
                | Profile::DawnChorus
                | Profile::AutumnLoop
                | Profile::SpringWell
                | Profile::RoyalFountain
                | Profile::Archipelago
                | Profile::EchoChamber
                | Profile::GardenMaze
                | Profile::HiddenBrook
                | Profile::SunVault
                | Profile::TwinFalls
                | Profile::TurningMill
                | Profile::EveningStar
                | Profile::CopperGate,
            ) => &[
                ("D", "Draw or deal a row from the stock"),
                (
                    "Q",
                    "Move the selected or focused card to a legal foundation",
                ),
                ("H", "Show a hint; press again for the next move"),
            ],
            Some(Profile::Canfield) => &[
                (
                    "D",
                    "Turn three cards from the stock; redeals are unlimited",
                ),
                FOUNDATION_SHORTCUT,
            ],
            Some(Profile::TriPeaks) => &[("D", "Draw one card from the stock; no redeal")],
            Some(Profile::Accordion | Profile::Clock) => &[],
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
            Some(Profile::FreeCell | Profile::Bakers | Profile::EightOff | Profile::Seahaven) => &[
                FOUNDATION_SHORTCUT,
                ("F7", "Toggle safe autoplay; other input stops it"),
            ],
            Some(Profile::PyramidSinglePass) => &[("D", "Draw one card from the stock; no redeal")],
            Some(
                Profile::SpiderOne | Profile::SpiderTwo | Profile::SpiderFour | Profile::Spiderette,
            ) => &[("Enter on stock", "Deal a row when allowed")],
            Some(Profile::GolfNonWrapping) => &[("D", "Draw one card from the stock; no redeal")],
            None => &[("Enter on stock", "Deal a row when allowed")],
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
    ("U / Ctrl+Z", "Undo the last move"),
    ("Ctrl+Y / Ctrl+Shift+Z", "Redo the last undone move"),
    ("R / N", "Replay this deal / start a new deal"),
    ("Ctrl+G / Ctrl+C", "Select a numbered deal / copy this deal"),
    (
        "A / F2 / F3 / F4",
        "Appearance panel / change table, faces, or backs (M: reduced motion)",
    ),
    ("F5", "Open statistics and recent wins"),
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
    ("U / Ctrl+Z", "Undo the last move"),
    ("Ctrl+Y / Ctrl+Shift+Z", "Redo the last undone move"),
    ("R / N", "Replay this deal / start a new deal"),
    ("Ctrl+G / Ctrl+C", "Select a numbered deal / copy this deal"),
    (
        "A / F2 / F3 / F4",
        "Appearance panel / change table, faces, or backs",
    ),
    ("F5", "Open statistics and recent wins"),
    ("F9 / F10", "Open the game catalog"),
    ("F11 / F12", "Save the current deal / resume the saved deal"),
    ("Esc", "Cancel a confirmation or overlay"),
];
pub const COMMON: &[(&str, &str)] = &[
    ("Tab / Shift+Tab / ← →", "Move focus between piles"),
    ("↑ / ↓", "Move focus within a pile"),
    ("Enter / Space", "Select or move a card or sequence"),
    ("H", "Show the next legal move hint"),
    ("U / Ctrl+Z", "Undo the last move"),
    ("Ctrl+Y / Ctrl+Shift+Z", "Redo the last undone move"),
    ("R / N", "Replay this deal / start a new deal"),
    ("Ctrl+G / Ctrl+C", "Select a numbered deal / copy this deal"),
    (
        "A / F2 / F3 / F4",
        "Appearance panel / change table, faces, or backs (M: reduced motion)",
    ),
    ("F5", "Open statistics and recent wins"),
    ("F9 / F10", "Change game / browse the game catalog"),
    ("F11 / F12", "Save the current deal / resume the saved deal"),
    ("Esc", "Cancel a selection, confirmation, or overlay"),
];

#[cfg(test)]
mod tests {
    use super::*;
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
            Variant::FreeCell
                .specific()
                .iter()
                .map(|row| row.0)
                .collect::<Vec<_>>(),
            [FOUNDATION_SHORTCUT.0, "F7"],
        );
        assert_eq!(Variant::SpiderOneSuit.specific()[0].0, "Enter on stock");
        assert!(!COMMON
            .iter()
            .any(|(key, _)| ["D", "Q", "F6", "F7 / F8"].contains(key)));
        assert_eq!(Variant::DrawOne.specific(), Variant::DrawThree.specific());
        for variant in crate::variant::VARIANTS {
            let common = variant.common_shortcuts();
            assert!(common.iter().any(|(key, _)| *key == "F11 / F12"));
            assert!(common.iter().any(|(key, _)| *key == "F5"));
            assert!(common.len() + variant.specific().len() <= 17);
            assert!(common.iter().any(|(key, _)| *key == "H"));
            assert_eq!(
                variant.specific().contains(&FOUNDATION_SHORTCUT),
                matches!(
                    variant,
                    Variant::Canfield
                        | Variant::DrawOne
                        | Variant::DrawThree
                        | Variant::Thoughtful
                        | Variant::Whitehead
                        | Variant::Easthaven
                        | Variant::Yukon
                        | Variant::Russian
                        | Variant::FreeCell
                        | Variant::Bakers
                        | Variant::EightOff
                        | Variant::Seahaven
                )
            );
        }
        assert!(Variant::Pyramid
            .common_shortcuts()
            .iter()
            .any(|(key, _)| *key == "↑ / ↓"));
    }
}
