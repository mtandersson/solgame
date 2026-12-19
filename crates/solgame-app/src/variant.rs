//! Presentation identity and capability metadata. Persistence codecs own their
//! wire IDs; this mapping does not use Rust enum discriminants.
pub use registry::Navigation;
use solgame_app::{resume::Profile, spider_game::SpiderProfile};
use solgame_core::{
    engine::{
        freecell::{BAKERS, EIGHT_OFF, FREECELL, SEAHAVEN},
        golf::GOLF_NON_WRAPPING,
        klondike::{
            EASTHAVEN, KLONDIKE_DRAW1, KLONDIKE_DRAW3, RUSSIAN, THOUGHTFUL, WHITEHEAD, YUKON,
        },
        pyramid::PYRAMID,
        registry::{self, Metadata},
        spider::{SPIDERETTE, SPIDER_1SUIT, SPIDER_2SUIT, SPIDER_4SUIT},
    },
    DrawProfile,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    DrawOne,
    DrawThree,
    FreeCell,
    SpiderOneSuit,
    Pyramid,
    Golf,
    SpiderTwoSuit,
    SpiderFourSuit,
    Thoughtful,
    Whitehead,
    Easthaven,
    Yukon,
    Russian,
    Bakers,
    EightOff,
    Seahaven,
    Spiderette,
    FortyThieves,
    CopperGate,
    DawnChorus,
    RiverJunction,
    SlateQuarry,
    SpiralCourt,
    KingsFerry,
    StoneOrchard,
    Crosscurrent,
    SunriseRidge,
    Rainfall,
    AmberLock,
    NorthWind,
    RedwoodTrail,
    CrownRelay,
    SilverSpire,
    ThreeKeys,
    LanternWalk,
    GlassArcade,
    Kingfisher,
    PocketParade,
    MirrorHall,
    SnowBridge,
    HarborLights,
    HighMeadow,
    TidalRing,
    PaintedSteps,
    MoonLadder,
    Switchback,
    SilkRoad,
}

pub const VARIANTS: [Variant; 47] = [
    Variant::DrawOne,
    Variant::DrawThree,
    Variant::FreeCell,
    Variant::SpiderOneSuit,
    Variant::Pyramid,
    Variant::Golf,
    Variant::SpiderTwoSuit,
    Variant::SpiderFourSuit,
    Variant::Thoughtful,
    Variant::Whitehead,
    Variant::Easthaven,
    Variant::Yukon,
    Variant::Russian,
    Variant::Bakers,
    Variant::EightOff,
    Variant::Seahaven,
    Variant::Spiderette,
    Variant::FortyThieves,
    Variant::CopperGate,
    Variant::DawnChorus,
    Variant::RiverJunction,
    Variant::SlateQuarry,
    Variant::SpiralCourt,
    Variant::KingsFerry,
    Variant::StoneOrchard,
    Variant::Crosscurrent,
    Variant::SunriseRidge,
    Variant::Rainfall,
    Variant::AmberLock,
    Variant::NorthWind,
    Variant::RedwoodTrail,
    Variant::CrownRelay,
    Variant::SilverSpire,
    Variant::ThreeKeys,
    Variant::LanternWalk,
    Variant::GlassArcade,
    Variant::Kingfisher,
    Variant::PocketParade,
    Variant::MirrorHall,
    Variant::SnowBridge,
    Variant::HarborLights,
    Variant::HighMeadow,
    Variant::TidalRing,
    Variant::PaintedSteps,
    Variant::MoonLadder,
    Variant::Switchback,
    Variant::SilkRoad,
];

impl Variant {
    const fn registry_key(self) -> &'static str {
        match self {
            Self::DrawOne => KLONDIKE_DRAW1,
            Self::DrawThree => KLONDIKE_DRAW3,
            Self::FreeCell => FREECELL,
            Self::SpiderOneSuit => SPIDER_1SUIT,
            Self::Pyramid => PYRAMID,
            Self::Golf => GOLF_NON_WRAPPING,
            Self::SpiderTwoSuit => SPIDER_2SUIT,
            Self::SpiderFourSuit => SPIDER_4SUIT,
            Self::Thoughtful => THOUGHTFUL,
            Self::Whitehead => WHITEHEAD,
            Self::Easthaven => EASTHAVEN,
            Self::Yukon => YUKON,
            Self::Russian => RUSSIAN,
            Self::Bakers => BAKERS,
            Self::EightOff => EIGHT_OFF,
            Self::Seahaven => SEAHAVEN,
            Self::Spiderette => SPIDERETTE,
            Self::FortyThieves => solgame_core::engine::forty_thieves::FORTY_THIEVES,
            Self::CopperGate => solgame_core::engine::forty_thieves::COPPER_GATE,
            Self::DawnChorus => solgame_core::engine::forty_thieves::DAWN_CHORUS,
            Self::RiverJunction => solgame_core::engine::forty_thieves::RIVER_JUNCTION,
            Self::SlateQuarry => solgame_core::engine::forty_thieves::SLATE_QUARRY,
            Self::SpiralCourt => solgame_core::engine::forty_thieves::SPIRAL_COURT,
            Self::KingsFerry => solgame_core::engine::forty_thieves::KINGS_FERRY,
            Self::StoneOrchard => solgame_core::engine::forty_thieves::STONE_ORCHARD,
            Self::Crosscurrent => solgame_core::engine::forty_thieves::CROSSCURRENT,
            Self::SunriseRidge => solgame_core::engine::forty_thieves::SUNRISE_RIDGE,
            Self::Rainfall => solgame_core::engine::forty_thieves::RAINFALL,
            Self::AmberLock => solgame_core::engine::forty_thieves::AMBER_LOCK,
            Self::NorthWind => solgame_core::engine::forty_thieves::NORTH_WIND,
            Self::RedwoodTrail => solgame_core::engine::forty_thieves::REDWOOD_TRAIL,
            Self::CrownRelay => solgame_core::engine::forty_thieves::CROWN_RELAY,
            Self::SilverSpire => solgame_core::engine::forty_thieves::SILVER_SPIRE,
            Self::ThreeKeys => solgame_core::engine::forty_thieves::THREE_KEYS,
            Self::LanternWalk => solgame_core::engine::forty_thieves::LANTERN_WALK,
            Self::GlassArcade => solgame_core::engine::forty_thieves::GLASS_ARCADE,
            Self::Kingfisher => solgame_core::engine::forty_thieves::KINGFISHER,
            Self::PocketParade => solgame_core::engine::forty_thieves::POCKET_PARADE,
            Self::MirrorHall => solgame_core::engine::forty_thieves::MIRROR_HALL,
            Self::SnowBridge => solgame_core::engine::forty_thieves::SNOW_BRIDGE,
            Self::HarborLights => solgame_core::engine::forty_thieves::HARBOR_LIGHTS,
            Self::HighMeadow => solgame_core::engine::forty_thieves::HIGH_MEADOW,
            Self::TidalRing => solgame_core::engine::forty_thieves::TIDAL_RING,
            Self::PaintedSteps => solgame_core::engine::forty_thieves::PAINTED_STEPS,
            Self::MoonLadder => solgame_core::engine::forty_thieves::MOON_LADDER,
            Self::Switchback => solgame_core::engine::forty_thieves::SWITCHBACK,
            Self::SilkRoad => solgame_core::engine::forty_thieves::SILK_ROAD,
        }
    }

    pub fn spec(self) -> &'static solgame_core::engine::GameSpec {
        registry::lookup_str(self.registry_key())
            .expect("every native variant has a built-in registry entry")
            .spec()
    }

    pub fn metadata(self) -> &'static Metadata {
        registry::lookup_str(self.registry_key())
            .expect("every native variant has a built-in registry entry")
            .metadata()
    }

    pub fn title(self) -> &'static str {
        self.metadata().name
    }

    pub fn details(self) -> &'static str {
        self.metadata().rules.summary
    }

    pub const fn favorite_key(self) -> &'static str {
        match self {
            Self::DrawOne => "klondike-one",
            Self::DrawThree => "klondike-three",
            Self::FreeCell => "freecell",
            Self::SpiderOneSuit => "spider-one",
            Self::SpiderTwoSuit => "spider-two",
            Self::SpiderFourSuit => "spider-four",
            Self::Thoughtful => "thoughtful",
            Self::Whitehead => "whitehead",
            Self::Easthaven => "easthaven",
            Self::Yukon => "yukon",
            Self::Russian => "russian",
            Self::Bakers => "bakers",
            Self::EightOff => "eight-off",
            Self::Seahaven => "seahaven-towers",
            Self::Spiderette => "spiderette",
            Self::FortyThieves => "forty-thieves",
            Self::CopperGate => "copper-gate",
            Self::DawnChorus => "dawn-chorus",
            Self::RiverJunction => "river-junction",
            Self::SlateQuarry => "slate-quarry",
            Self::SpiralCourt => "spiral-court",
            Self::KingsFerry => "kings-ferry",
            Self::StoneOrchard => "stone-orchard",
            Self::Crosscurrent => "crosscurrent",
            Self::SunriseRidge => "sunrise-ridge",
            Self::Rainfall => "rainfall",
            Self::AmberLock => "amber-lock",
            Self::NorthWind => "north-wind",
            Self::RedwoodTrail => "redwood-trail",
            Self::CrownRelay => "crown-relay",
            Self::SilverSpire => "silver-spire",
            Self::ThreeKeys => "three-keys",
            Self::LanternWalk => "lantern-walk",
            Self::GlassArcade => "glass-arcade",
            Self::Kingfisher => "kingfisher",
            Self::PocketParade => "pocket-parade",
            Self::MirrorHall => "mirror-hall",
            Self::SnowBridge => "snow-bridge",
            Self::HarborLights => "harbor-lights",
            Self::HighMeadow => "high-meadow",
            Self::TidalRing => "tidal-ring",
            Self::PaintedSteps => "painted-steps",
            Self::MoonLadder => "moon-ladder",
            Self::Switchback => "switchback",
            Self::SilkRoad => "silk-road",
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
            Self::SpiderTwoSuit => Some(Profile::SpiderTwo),
            Self::SpiderFourSuit => Some(Profile::SpiderFour),
            Self::Thoughtful => Some(Profile::Thoughtful),
            Self::Whitehead => Some(Profile::Whitehead),
            Self::Easthaven => Some(Profile::Easthaven),
            Self::Yukon => Some(Profile::Yukon),
            Self::Russian => Some(Profile::Russian),
            Self::Bakers => Some(Profile::Bakers),
            Self::EightOff => Some(Profile::EightOff),
            Self::Seahaven => Some(Profile::Seahaven),
            Self::Spiderette => Some(Profile::Spiderette),
            Self::FortyThieves => Some(Profile::FortyThieves),
            Self::CopperGate => Some(Profile::CopperGate),
            Self::DawnChorus => Some(Profile::DawnChorus),
            Self::RiverJunction => Some(Profile::RiverJunction),
            Self::SlateQuarry => Some(Profile::SlateQuarry),
            Self::SpiralCourt => Some(Profile::SpiralCourt),
            Self::KingsFerry => Some(Profile::KingsFerry),
            Self::StoneOrchard => Some(Profile::StoneOrchard),
            Self::Crosscurrent => Some(Profile::Crosscurrent),
            Self::SunriseRidge => Some(Profile::SunriseRidge),
            Self::Rainfall => Some(Profile::Rainfall),
            Self::AmberLock => Some(Profile::AmberLock),
            Self::NorthWind => Some(Profile::NorthWind),
            Self::RedwoodTrail => Some(Profile::RedwoodTrail),
            Self::CrownRelay => Some(Profile::CrownRelay),
            Self::SilverSpire => Some(Profile::SilverSpire),
            Self::ThreeKeys => Some(Profile::ThreeKeys),
            Self::LanternWalk => Some(Profile::LanternWalk),
            Self::GlassArcade => Some(Profile::GlassArcade),
            Self::Kingfisher => Some(Profile::Kingfisher),
            Self::PocketParade => Some(Profile::PocketParade),
            Self::MirrorHall => Some(Profile::MirrorHall),
            Self::SnowBridge => Some(Profile::SnowBridge),
            Self::HarborLights => Some(Profile::HarborLights),
            Self::HighMeadow => Some(Profile::HighMeadow),
            Self::TidalRing => Some(Profile::TidalRing),
            Self::PaintedSteps => Some(Profile::PaintedSteps),
            Self::MoonLadder => Some(Profile::MoonLadder),
            Self::Switchback => Some(Profile::Switchback),
            Self::SilkRoad => Some(Profile::SilkRoad),
            Self::Pyramid => Some(Profile::PyramidSinglePass),
            Self::Golf => Some(Profile::GolfNonWrapping),
        }
    }

    pub const fn history_variant(self) -> solgame_app::history::Variant {
        use solgame_app::history::Variant as Native;
        match self {
            Self::DrawOne => Native::KlondikeDrawOne,
            Self::DrawThree => Native::KlondikeDrawThree,
            Self::FreeCell => Native::FreeCell,
            Self::SpiderOneSuit => Native::SpiderOne,
            Self::Pyramid => Native::PyramidSinglePass,
            Self::Golf => Native::GolfNonWrapping,
            Self::SpiderTwoSuit => Native::SpiderTwo,
            Self::SpiderFourSuit => Native::SpiderFour,
            Self::Thoughtful => Native::Thoughtful,
            Self::Whitehead => Native::Whitehead,
            Self::Easthaven => Native::Easthaven,
            Self::Yukon => Native::Yukon,
            Self::Russian => Native::Russian,
            Self::Bakers => Native::Bakers,
            Self::EightOff => Native::EightOff,
            Self::Seahaven => Native::Seahaven,
            Self::Spiderette => Native::Spiderette,
            Self::FortyThieves => Native::FortyThieves,
            Self::CopperGate => Native::CopperGate,
            Self::DawnChorus => Native::DawnChorus,
            Self::RiverJunction => Native::RiverJunction,
            Self::SlateQuarry => Native::SlateQuarry,
            Self::SpiralCourt => Native::SpiralCourt,
            Self::KingsFerry => Native::KingsFerry,
            Self::StoneOrchard => Native::StoneOrchard,
            Self::Crosscurrent => Native::Crosscurrent,
            Self::SunriseRidge => Native::SunriseRidge,
            Self::Rainfall => Native::Rainfall,
            Self::AmberLock => Native::AmberLock,
            Self::NorthWind => Native::NorthWind,
            Self::RedwoodTrail => Native::RedwoodTrail,
            Self::CrownRelay => Native::CrownRelay,
            Self::SilverSpire => Native::SilverSpire,
            Self::ThreeKeys => Native::ThreeKeys,
            Self::LanternWalk => Native::LanternWalk,
            Self::GlassArcade => Native::GlassArcade,
            Self::Kingfisher => Native::Kingfisher,
            Self::PocketParade => Native::PocketParade,
            Self::MirrorHall => Native::MirrorHall,
            Self::SnowBridge => Native::SnowBridge,
            Self::HarborLights => Native::HarborLights,
            Self::HighMeadow => Native::HighMeadow,
            Self::TidalRing => Native::TidalRing,
            Self::PaintedSteps => Native::PaintedSteps,
            Self::MoonLadder => Native::MoonLadder,
            Self::Switchback => Native::Switchback,
            Self::SilkRoad => Native::SilkRoad,
        }
    }

    pub const fn from_klondike_game(game: &solgame_app::klondike_game::KlondikeGame) -> Self {
        use solgame_core::KlondikeLayout;
        match game.layout() {
            KlondikeLayout::Yukon => Self::Yukon,
            KlondikeLayout::Russian => Self::Russian,
            KlondikeLayout::Easthaven => Self::Easthaven,
            KlondikeLayout::Whitehead => Self::Whitehead,
            KlondikeLayout::Thoughtful => Self::Thoughtful,
            KlondikeLayout::Classic => Self::from_klondike(game.draw_profile()),
        }
    }

    pub const fn from_klondike(profile: DrawProfile) -> Self {
        match profile {
            DrawProfile::One => Self::DrawOne,
            DrawProfile::Three => Self::DrawThree,
        }
    }

    pub const fn from_freecell(profile: solgame_core::freecell::Profile) -> Self {
        match profile {
            solgame_core::freecell::Profile::Classic => Self::FreeCell,
            solgame_core::freecell::Profile::Bakers => Self::Bakers,
            solgame_core::freecell::Profile::EightOff => Self::EightOff,
            solgame_core::freecell::Profile::Seahaven => Self::Seahaven,
        }
    }

    pub const fn from_spider(profile: SpiderProfile) -> Self {
        match profile {
            SpiderProfile::OneSuit => Self::SpiderOneSuit,
            SpiderProfile::TwoSuit => Self::SpiderTwoSuit,
            SpiderProfile::FourSuit => Self::SpiderFourSuit,
            SpiderProfile::Spiderette => Self::Spiderette,
        }
    }

    pub fn navigation(self) -> Navigation {
        self.metadata().navigation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_catalog_retains_its_order_and_explicit_registry_mapping() {
        let expected = [
            ("klondike-draw1", "Klondike · Draw 1", Navigation::Piles),
            ("klondike-draw3", "Klondike · Draw 3", Navigation::Piles),
            ("freecell", "FreeCell", Navigation::Piles),
            ("spider-1suit", "Spider · One Suit", Navigation::Piles),
            ("pyramid-single-pass", "Pyramid", Navigation::ExposedCards),
            ("golf-non-wrapping", "Golf", Navigation::ExposedCards),
            ("spider-2suit", "Spider · Two Suits", Navigation::Piles),
            ("spider-4suit", "Spider · Four Suits", Navigation::Piles),
            ("thoughtful", "Thoughtful", Navigation::Piles),
            ("whitehead", "Whitehead", Navigation::Piles),
            ("easthaven", "Easthaven", Navigation::Piles),
            ("yukon", "Yukon", Navigation::Piles),
            ("russian", "Russian Solitaire", Navigation::Piles),
            ("bakers", "Baker’s Game", Navigation::Piles),
            ("eight-off", "Eight Off", Navigation::Piles),
            ("seahaven-towers", "Seahaven Towers", Navigation::Piles),
            ("spiderette", "Spiderette", Navigation::Piles),
            ("forty-thieves", "Forty Thieves", Navigation::Piles),
            ("copper-gate", "Copper Gate", Navigation::Piles),
            ("dawn-chorus", "Dawn Chorus", Navigation::Piles),
            ("river-junction", "River Junction", Navigation::Piles),
            ("slate-quarry", "Slate Quarry", Navigation::Piles),
            ("spiral-court", "Spiral Court", Navigation::Piles),
            ("kings-ferry", "Kings Ferry", Navigation::Piles),
            ("stone-orchard", "Stone Orchard", Navigation::Piles),
            ("crosscurrent", "Crosscurrent", Navigation::Piles),
            ("sunrise-ridge", "Sunrise Ridge", Navigation::Piles),
            ("rainfall", "Rainfall", Navigation::Piles),
            ("amber-lock", "Amber Lock", Navigation::Piles),
            ("north-wind", "North Wind", Navigation::Piles),
            ("redwood-trail", "Redwood Trail", Navigation::Piles),
            ("crown-relay", "Crown Relay", Navigation::Piles),
            ("silver-spire", "Silver Spire", Navigation::Piles),
            ("three-keys", "Three Keys", Navigation::Piles),
            ("lantern-walk", "Lantern Walk", Navigation::Piles),
            ("glass-arcade", "Glass Arcade", Navigation::Piles),
            ("kingfisher", "Kingfisher", Navigation::Piles),
            ("pocket-parade", "Pocket Parade", Navigation::Piles),
            ("mirror-hall", "Mirror Hall", Navigation::Piles),
            ("snow-bridge", "Snow Bridge", Navigation::Piles),
            ("harbor-lights", "Harbor Lights", Navigation::Piles),
            ("high-meadow", "High Meadow", Navigation::Piles),
            ("tidal-ring", "Tidal Ring", Navigation::Piles),
            ("painted-steps", "Painted Steps", Navigation::Piles),
            ("moon-ladder", "Moon Ladder", Navigation::Piles),
            ("switchback", "Switchback", Navigation::Piles),
            ("silk-road", "Silk Road", Navigation::Piles),
        ];
        assert_eq!(
            VARIANTS.map(|v| (v.registry_key(), v.title(), v.navigation())),
            expected
        );
    }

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
                "spider-two",
                "spider-four",
                "thoughtful",
                "whitehead",
                "easthaven",
                "yukon",
                "russian",
                "bakers",
                "eight-off",
                "seahaven-towers",
                "spiderette",
                "forty-thieves",
                "copper-gate",
                "dawn-chorus",
                "river-junction",
                "slate-quarry",
                "spiral-court",
                "kings-ferry",
                "stone-orchard",
                "crosscurrent",
                "sunrise-ridge",
                "rainfall",
                "amber-lock",
                "north-wind",
                "redwood-trail",
                "crown-relay",
                "silver-spire",
                "three-keys",
                "lantern-walk",
                "glass-arcade",
                "kingfisher",
                "pocket-parade",
                "mirror-hall",
                "snow-bridge",
                "harbor-lights",
                "high-meadow",
                "tidal-ring",
                "painted-steps",
                "moon-ladder",
                "switchback",
                "silk-road",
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
                Some(Profile::SpiderTwo),
                Some(Profile::SpiderFour),
                Some(Profile::Thoughtful),
                Some(Profile::Whitehead),
                Some(Profile::Easthaven),
                Some(Profile::Yukon),
                Some(Profile::Russian),
                Some(Profile::Bakers),
                Some(Profile::EightOff),
                Some(Profile::Seahaven),
                Some(Profile::Spiderette),
                Some(Profile::FortyThieves),
                Some(Profile::CopperGate),
                Some(Profile::DawnChorus),
                Some(Profile::RiverJunction),
                Some(Profile::SlateQuarry),
                Some(Profile::SpiralCourt),
                Some(Profile::KingsFerry),
                Some(Profile::StoneOrchard),
                Some(Profile::Crosscurrent),
                Some(Profile::SunriseRidge),
                Some(Profile::Rainfall),
                Some(Profile::AmberLock),
                Some(Profile::NorthWind),
                Some(Profile::RedwoodTrail),
                Some(Profile::CrownRelay),
                Some(Profile::SilverSpire),
                Some(Profile::ThreeKeys),
                Some(Profile::LanternWalk),
                Some(Profile::GlassArcade),
                Some(Profile::Kingfisher),
                Some(Profile::PocketParade),
                Some(Profile::MirrorHall),
                Some(Profile::SnowBridge),
                Some(Profile::HarborLights),
                Some(Profile::HighMeadow),
                Some(Profile::TidalRing),
                Some(Profile::PaintedSteps),
                Some(Profile::MoonLadder),
                Some(Profile::Switchback),
                Some(Profile::SilkRoad),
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
