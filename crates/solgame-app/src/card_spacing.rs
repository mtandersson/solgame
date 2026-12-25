//! Player-chosen card spacing (#499): how tightly fanned stacks overlap.
//! One factor feeds the shared board layout and the free layouts of spec
//! games, so drawing, hit testing, drag, focus and hints all see the same
//! rectangles. Long stacks still squeeze to fit the board, so Compact only
//! matters where there is room to spare and Roomy never pushes cards off it.
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spacing {
    Compact,
    #[default]
    Standard,
    Roomy,
}

impl Spacing {
    pub const ALL: [Spacing; 3] = [Spacing::Compact, Spacing::Standard, Spacing::Roomy];

    /// Multiplier on the distance between overlapped cards.
    pub fn factor(self) -> f32 {
        match self {
            Spacing::Compact => 0.8,
            Spacing::Standard => 1.,
            Spacing::Roomy => 1.3,
        }
    }

    pub fn next(self) -> Spacing {
        let at = Self::ALL.iter().position(|&s| s == self).unwrap_or(1);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }

    pub fn label(self) -> &'static str {
        match self {
            Spacing::Compact => "Card spacing: Compact",
            Spacing::Standard => "Card spacing: Standard",
            Spacing::Roomy => "Card spacing: Roomy",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Spacing::Compact => "compact",
            Spacing::Standard => "standard",
            Spacing::Roomy => "roomy",
        }
    }

    pub fn from_key(key: &str) -> Option<Spacing> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }
}

thread_local! {static SPACING: Cell<Spacing> = const { Cell::new(Spacing::Standard) };}

pub fn current() -> Spacing {
    SPACING.get()
}

/// `1.0` at Standard.
pub fn factor() -> f32 {
    current().factor()
}

/// Each thread has its own spacing; the window only uses its main thread.
pub fn set(spacing: Spacing) {
    SPACING.set(spacing);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacings_cycle_and_grow_in_order() {
        let mut seen = vec![Spacing::Compact];
        let mut spacing = Spacing::Compact.next();
        while spacing != Spacing::Compact {
            seen.push(spacing);
            spacing = spacing.next();
        }
        assert_eq!(seen, Spacing::ALL);
        let factors: Vec<f32> = Spacing::ALL.iter().map(|s| s.factor()).collect();
        assert!(factors.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(Spacing::default().factor(), 1.);
    }

    #[test]
    fn keys_round_trip() {
        for spacing in Spacing::ALL {
            assert_eq!(Spacing::from_key(spacing.key()), Some(spacing));
        }
        assert_eq!(Spacing::from_key("tight"), None);
    }

    fn column_gap(spacing: Spacing) -> f32 {
        set(spacing);
        let board = crate::board::BoardLayout::FREECELL;
        let game = solgame_core::engine::registry::lookup_str("freecell")
            .unwrap()
            .start(1)
            .unwrap();
        let rects = board.column(&game, 0);
        rects[1].y - rects[0].y
    }

    #[test]
    fn the_shared_board_fans_tighter_or_looser_with_the_setting() {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                set(Spacing::Standard);
            }
        }
        let _reset = Reset;
        let (compact, standard, roomy) = (
            column_gap(Spacing::Compact),
            column_gap(Spacing::Standard),
            column_gap(Spacing::Roomy),
        );
        assert!(compact < standard && standard < roomy);
        assert_eq!(standard, 25.);
    }

    #[test]
    fn roomy_never_squeezes_a_stack_tighter_than_standard() {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                set(Spacing::Standard);
            }
        }
        let _reset = Reset;
        let board = crate::board::BoardLayout::KLONDIKE;
        let game = solgame_core::engine::registry::lookup_str("klondike-draw1")
            .unwrap()
            .start(3)
            .unwrap();
        let hidden_gap = |spacing: Spacing| {
            set(spacing);
            let rects = board.column(&game, 6);
            rects[1].y - rects[0].y
        };
        assert!(hidden_gap(Spacing::Roomy) >= hidden_gap(Spacing::Standard));
        assert!(hidden_gap(Spacing::Compact) <= hidden_gap(Spacing::Standard));
    }
}
