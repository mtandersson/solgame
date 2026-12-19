use crate::art::{centered, plate, rgb, words};
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    DrawOne,
    DrawThree,
    FreeCell,
    SpiderOneSuit,
}

impl Variant {
    fn title(self) -> &'static str {
        match self {
            Self::DrawOne => "Klondike · Draw 1",
            Self::DrawThree => "Klondike · Draw 3",
            Self::FreeCell => "FreeCell",
            Self::SpiderOneSuit => "Spider · One Suit",
        }
    }

    fn details(self) -> &'static str {
        match self {
            Self::DrawOne => "Turn over the stock one card at a time.",
            Self::DrawThree => "Turn over three stock cards at a time and play the top one.",
            Self::FreeCell => "All cards are visible. Use four temporary cells to open up moves.",
            Self::SpiderOneSuit => "Build same-suit runs from king to ace to clear them.",
        }
    }
}

const VARIANTS: [Variant; 4] = [
    Variant::DrawOne,
    Variant::DrawThree,
    Variant::FreeCell,
    Variant::SpiderOneSuit,
];
pub const BUTTON: Rect = Rect::new(192., 5., 118., 19.);
const START: Rect = Rect::new(514., 553., 250., 42.);
const BACK: Rect = Rect::new(236., 553., 153., 42.);

fn row(index: usize) -> Rect {
    Rect::new(236., 226. + index as f32 * 73., 528., 63.)
}

pub struct Catalog {
    current: Variant,
    selected: usize,
    armed: bool,
}

impl Catalog {
    pub fn new(current: Variant) -> Self {
        Self {
            current,
            selected: VARIANTS.iter().position(|v| *v == current).unwrap_or(0),
            armed: false,
        }
    }

    fn select(&mut self, index: usize) {
        self.selected = index;
        self.armed = false;
    }

    fn step(&mut self, forward: bool) {
        self.select(
            (self.selected + if forward { 1 } else { VARIANTS.len() - 1 }) % VARIANTS.len(),
        );
    }

    fn start(&mut self) -> Option<Variant> {
        if self.armed {
            Some(VARIANTS[self.selected])
        } else {
            self.armed = true;
            None
        }
    }

    pub fn input(&mut self, mouse: Vec2) -> CatalogAction {
        use KeyCode::*;
        if is_key_pressed(Escape) || is_key_pressed(F10) {
            return CatalogAction::Close;
        }
        if is_key_pressed(Down) || is_key_pressed(Tab) {
            self.step(
                !(is_key_pressed(Tab) && (is_key_down(LeftShift) || is_key_down(RightShift))),
            );
            return CatalogAction::KeepOpen;
        }
        if is_key_pressed(Up) {
            self.step(false);
            return CatalogAction::KeepOpen;
        }
        let click = is_mouse_button_pressed(MouseButton::Left);
        if click && BACK.contains(mouse) {
            return CatalogAction::Close;
        }
        if click {
            if let Some(index) = (0..VARIANTS.len()).find(|&index| row(index).contains(mouse)) {
                self.select(index);
                return CatalogAction::KeepOpen;
            }
        }
        if is_key_pressed(Enter) || (click && START.contains(mouse)) {
            if let Some(variant) = self.start() {
                return CatalogAction::Replace(variant);
            }
        }
        CatalogAction::KeepOpen
    }

    pub fn draw(&self) {
        draw_rectangle(0., 0., 1000., 685., Color::new(0.03, 0.06, 0.05, 0.78));
        plate(Rect::new(200., 126., 600., 515.), 14., rgb(0x15382f));
        words("Choose a game", 236., 176., 36., rgb(0xfff9e9));
        words(
            &format!("Current attempt: {}", self.current.title()),
            236.,
            205.,
            21.,
            rgb(0xbed0ba),
        );

        for (index, variant) in VARIANTS.into_iter().enumerate() {
            let r = row(index);
            plate(
                r,
                7.,
                rgb(if index == self.selected {
                    0x426c5c
                } else {
                    0x224b3f
                }),
            );
            words(variant.title(), r.x + 14., r.y + 26., 24., rgb(0xfff9e9));
            words(variant.details(), r.x + 14., r.y + 49., 17., rgb(0xfff9e9));
        }

        plate(BACK, 6., rgb(0x224b3f));
        centered(
            "Keep playing",
            BACK.x + BACK.w / 2.,
            BACK.y + 28.,
            21.,
            rgb(0xfff9e9),
        );
        plate(START, 6., rgb(if self.armed { 0x876634 } else { 0x426c5c }));
        centered(
            if self.armed {
                "Replace current attempt"
            } else {
                "Start new deal"
            },
            START.x + START.w / 2.,
            START.y + 28.,
            21.,
            rgb(0xfff9e9),
        );
        words(
            if self.armed {
                "This replaces your current attempt. Enter confirms; Esc cancels."
            } else {
                "Up / Down or Tab: choose    Enter: start    Esc: keep playing"
            },
            236.,
            620.,
            18.,
            rgb(0xf0cd91),
        );
    }
}

pub enum CatalogAction {
    Close,
    KeepOpen,
    Replace(Variant),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn current_attempt_selected_and_replacement_requires_confirmation() {
        let mut catalog = Catalog::new(Variant::DrawThree);
        assert!(catalog.start().is_none());
        assert_eq!(catalog.start(), Some(Variant::DrawThree));
        catalog.step(true);
        assert!(catalog.start().is_none());
        assert_eq!(catalog.start(), Some(Variant::FreeCell));
        catalog.step(true);
        assert!(catalog.start().is_none());
        assert_eq!(catalog.start(), Some(Variant::SpiderOneSuit));
        catalog.step(true);
        assert!(catalog.start().is_none());
        assert_eq!(catalog.start(), Some(Variant::DrawOne));
        assert_eq!(catalog.current, Variant::DrawThree);
    }
}
