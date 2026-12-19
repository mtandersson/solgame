//! Presentation identity and capability metadata. Persistence codecs own their
//! wire IDs; this mapping does not use Rust enum discriminants.
use solgame_app::resume::Profile;
use solgame_core::DrawProfile;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    DrawOne,
    DrawThree,
    FreeCell,
    SpiderOneSuit,
    Pyramid,
    Golf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Navigation {
    Piles,
    ExposedCards,
}

pub const VARIANTS: [Variant; 6] = [
    Variant::DrawOne,
    Variant::DrawThree,
    Variant::FreeCell,
    Variant::SpiderOneSuit,
    Variant::Pyramid,
    Variant::Golf,
];

impl Variant {
    pub const fn title(self) -> &'static str {
        match self {
            Self::DrawOne => "Klondike · Draw 1",
            Self::DrawThree => "Klondike · Draw 3",
            Self::FreeCell => "FreeCell",
            Self::SpiderOneSuit => "Spider · One Suit",
            Self::Pyramid => "Pyramid",
            Self::Golf => "Golf",
        }
    }

    pub const fn details(self) -> &'static str {
        match self {
            Self::DrawOne => "Turn over the stock one card at a time.",
            Self::DrawThree => "Turn over three stock cards at a time and play the top one.",
            Self::FreeCell => "All cards are visible. Use four temporary cells to open up moves.",
            Self::SpiderOneSuit => "Build same-suit runs from king to ace to clear them.",
            Self::Pyramid => "Pair exposed cards to make 13. Remove kings alone.",
            Self::Golf => "Clear the columns by moving a card one rank from the waste.",
        }
    }

    pub const fn favorite_key(self) -> &'static str {
        match self {
            Self::DrawOne => "klondike-one",
            Self::DrawThree => "klondike-three",
            Self::FreeCell => "freecell",
            Self::SpiderOneSuit => "spider-one",
            Self::Pyramid => "pyramid",
            Self::Golf => "golf",
        }
    }

    pub const fn checkpoint_profile(self) -> Option<Profile> {
        match self {
            Self::DrawOne => Some(Profile::Klondike(DrawProfile::One)),
            Self::DrawThree => Some(Profile::Klondike(DrawProfile::Three)),
            Self::FreeCell => Some(Profile::FreeCell),
            Self::SpiderOneSuit => Some(Profile::SpiderOne),
            Self::Pyramid => Some(Profile::PyramidSinglePass),
            Self::Golf => Some(Profile::GolfNonWrapping),
        }
    }

    pub const fn from_klondike(profile: DrawProfile) -> Self {
        match profile {
            DrawProfile::One => Self::DrawOne,
            DrawProfile::Three => Self::DrawThree,
        }
    }

    pub const fn navigation(self) -> Navigation {
        match self {
            Self::Pyramid | Self::Golf => Navigation::ExposedCards,
            Self::DrawOne | Self::DrawThree | Self::FreeCell | Self::SpiderOneSuit => {
                Navigation::Piles
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_order_and_persistence_keys_stay_stable() {
        assert_eq!(
            VARIANTS.map(Variant::favorite_key),
            [
                "klondike-one",
                "klondike-three",
                "freecell",
                "spider-one",
                "pyramid",
                "golf",
            ]
        );
        assert_eq!(
            VARIANTS.map(Variant::checkpoint_profile),
            [
                Some(Profile::Klondike(DrawProfile::One)),
                Some(Profile::Klondike(DrawProfile::Three)),
                Some(Profile::FreeCell),
                Some(Profile::SpiderOne),
                Some(Profile::PyramidSinglePass),
                Some(Profile::GolfNonWrapping),
            ]
        );
        for draw in [DrawProfile::One, DrawProfile::Three] {
            assert_eq!(
                Variant::from_klondike(draw).checkpoint_profile(),
                Some(Profile::Klondike(draw))
            );
        }
    }
}
