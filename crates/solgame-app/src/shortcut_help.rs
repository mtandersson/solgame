#[derive(Clone, Copy)]
pub enum Variant {
    Klondike,
    FreeCell,
    Spider,
    Pyramid,
}

impl Variant {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Klondike => "Klondike",
            Self::FreeCell => "FreeCell",
            Self::Spider => "Spider · One suit",
            Self::Pyramid => "Pyramid",
        }
    }

    pub const fn specific(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Klondike => &[
                ("D", "Draw or recycle the stock"),
                ("Q", "Move the selected or focused card to a foundation"),
                ("F6", "Switch Draw One / Draw Three for a new deal"),
                ("F7 / F8", "Toggle safe autoplay / start or stop Finish"),
            ],
            Self::FreeCell => &[],
            Self::Pyramid => &[("D", "Draw one card from the stock; no redeal")],
            Self::Spider => &[("Enter on stock", "Deal a row when allowed")],
        }
    }
}

pub const PYRAMID_COMMON: &[(&str, &str)] = &[
    (
        "Tab / Shift+Tab / ← →",
        "Focus the next or previous exposed card or stock",
    ),
    (
        "Enter / Space",
        "Select an exposed card, remove a king, or draw",
    ),
    ("U / Ctrl+Z", "Undo the last move"),
    ("R / N", "Replay this deal / start a new deal"),
    (
        "A / F2 / F3 / F4",
        "Appearance panel / change table, faces, or backs",
    ),
    ("F9 / F10", "Open the game catalog"),
    ("Esc", "Cancel a selection, confirmation, or overlay"),
];
pub const COMMON: &[(&str, &str)] = &[
    ("Tab / Shift+Tab / ← →", "Move focus between piles"),
    ("↑ / ↓", "Move focus within a pile"),
    ("Enter / Space", "Select or move a card or sequence"),
    ("U / Ctrl+Z", "Undo the last move"),
    ("R / N", "Replay this deal / start a new deal"),
    (
        "A / F2 / F3 / F4",
        "Appearance panel / change table, faces, or backs",
    ),
    ("F5", "Open local win history"),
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
            Variant::Klondike
                .specific()
                .iter()
                .map(|row| row.0)
                .collect::<Vec<_>>(),
            ["D", "Q", "F6", "F7 / F8"]
        );
        assert!(Variant::FreeCell.specific().is_empty());
        assert_eq!(Variant::Spider.specific()[0].0, "Enter on stock");
        assert!(!COMMON
            .iter()
            .any(|(key, _)| ["D", "Q", "F6", "F7 / F8"].contains(key)));
        assert!(COMMON.len() + Variant::Klondike.specific().len() <= 14);
    }
}
