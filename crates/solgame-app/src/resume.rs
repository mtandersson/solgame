//! Versioned local checkpoint. The ordered actions represent the current
//! timeline: the caller pops the final action on undo, rather than storing an
//! Undo opcode. Replay rebuilds engine history, so undo still works on resume.

use crate::history::{Attempt, AttemptId, Deal, Variant, Win};
use crate::spider_game::{SpiderGame, SpiderProfile};
use solgame_core::engine::{
    self, registry,
    save::{self, SaveGame},
    Game as _, RuleGame, ZoneRole,
};
use solgame_core::{
    freecell, golf, pyramid, spider, Destination, DrawProfile, Game, Move, Source, Suit,
};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const MAGIC: &[u8] = b"SOLGAME-RESUME-2\n";
const KEY_LEN: usize = 58;
const HEADER_LEN: usize = KEY_LEN + 20;
pub const MAX_ACTIONS: usize = 2048;
const MAX_FILE: usize = MAGIC.len() + HEADER_LEN + 4 * MAX_ACTIONS;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Profile {
    Klondike(DrawProfile),
    Thoughtful,
    Whitehead,
    Easthaven,
    Yukon,
    Russian,
    FreeCell,
    Bakers,
    EightOff,
    Seahaven,
    Spiderette,
    FortyThieves,
    CopperGate,
    EveningStar,
    TurningMill,
    Canfield,
    Accordion,
    Clock,
    TriPeaks,
    TwinFalls,
    SunVault,
    HiddenBrook,
    GardenMaze,
    EchoChamber,
    Archipelago,
    RoyalFountain,
    SpringWell,
    AutumnLoop,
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
    SpiderOne,
    SpiderTwo,
    SpiderFour,
    PyramidSinglePass,
    GolfNonWrapping,
}

impl Profile {
    pub const fn from_spider(profile: SpiderProfile) -> Self {
        match profile {
            SpiderProfile::OneSuit => Self::SpiderOne,
            SpiderProfile::TwoSuit => Self::SpiderTwo,
            SpiderProfile::FourSuit => Self::SpiderFour,
            SpiderProfile::Spiderette => Self::Spiderette,
        }
    }

    fn code(self) -> u8 {
        match self {
            Self::Klondike(DrawProfile::One) => 0,
            Self::Klondike(DrawProfile::Three) => 1,
            Self::FreeCell => 2,
            Self::SpiderOne => 3,
            Self::PyramidSinglePass => 4,
            Self::GolfNonWrapping => 5,
            Self::SpiderTwo => 6,
            Self::SpiderFour => 7,
            Self::Thoughtful => 8,
            Self::Whitehead => 9,
            Self::Easthaven => 10,
            Self::Yukon => 11,
            Self::Russian => 12,
            Self::Bakers => 13,
            Self::EightOff => 14,
            Self::Seahaven => 15,
            Self::Spiderette => 16,
            Self::FortyThieves => 17,
            Self::CopperGate => 18,
            Self::EveningStar => 57,
            Self::TurningMill => 56,
            Self::Canfield => 100,
            Self::Accordion => 101,
            Self::Clock => 102,
            Self::TriPeaks => 103,
            Self::TwinFalls => 55,
            Self::SunVault => 54,
            Self::HiddenBrook => 53,
            Self::GardenMaze => 52,
            Self::EchoChamber => 51,
            Self::Archipelago => 50,
            Self::RoyalFountain => 49,
            Self::SpringWell => 48,
            Self::AutumnLoop => 47,
            Self::DawnChorus => 46,
            Self::RiverJunction => 45,
            Self::SlateQuarry => 44,
            Self::SpiralCourt => 43,
            Self::KingsFerry => 42,
            Self::StoneOrchard => 41,
            Self::Crosscurrent => 40,
            Self::SunriseRidge => 39,
            Self::Rainfall => 38,
            Self::AmberLock => 37,
            Self::NorthWind => 36,
            Self::RedwoodTrail => 35,
            Self::CrownRelay => 34,
            Self::SilverSpire => 33,
            Self::ThreeKeys => 32,
            Self::LanternWalk => 31,
            Self::GlassArcade => 30,
            Self::Kingfisher => 29,
            Self::PocketParade => 28,
            Self::MirrorHall => 27,
            Self::SnowBridge => 26,
            Self::HarborLights => 25,
            Self::HighMeadow => 24,
            Self::TidalRing => 23,
            Self::PaintedSteps => 22,
            Self::MoonLadder => 21,
            Self::Switchback => 20,
            Self::SilkRoad => 19,
        }
    }

    fn from_code(code: u8) -> io::Result<Self> {
        match code {
            0 => Ok(Self::Klondike(DrawProfile::One)),
            1 => Ok(Self::Klondike(DrawProfile::Three)),
            2 => Ok(Self::FreeCell),
            3 => Ok(Self::SpiderOne),
            4 => Ok(Self::PyramidSinglePass),
            5 => Ok(Self::GolfNonWrapping),
            6 => Ok(Self::SpiderTwo),
            7 => Ok(Self::SpiderFour),
            8 => Ok(Self::Thoughtful),
            9 => Ok(Self::Whitehead),
            10 => Ok(Self::Easthaven),
            11 => Ok(Self::Yukon),
            12 => Ok(Self::Russian),
            13 => Ok(Self::Bakers),
            14 => Ok(Self::EightOff),
            15 => Ok(Self::Seahaven),
            16 => Ok(Self::Spiderette),
            17 => Ok(Self::FortyThieves),
            18 => Ok(Self::CopperGate),
            57 => Ok(Self::EveningStar),
            56 => Ok(Self::TurningMill),
            100 => Ok(Self::Canfield),
            101 => Ok(Self::Accordion),
            102 => Ok(Self::Clock),
            103 => Ok(Self::TriPeaks),
            55 => Ok(Self::TwinFalls),
            54 => Ok(Self::SunVault),
            53 => Ok(Self::HiddenBrook),
            52 => Ok(Self::GardenMaze),
            51 => Ok(Self::EchoChamber),
            50 => Ok(Self::Archipelago),
            49 => Ok(Self::RoyalFountain),
            48 => Ok(Self::SpringWell),
            47 => Ok(Self::AutumnLoop),
            46 => Ok(Self::DawnChorus),
            45 => Ok(Self::RiverJunction),
            44 => Ok(Self::SlateQuarry),
            43 => Ok(Self::SpiralCourt),
            42 => Ok(Self::KingsFerry),
            41 => Ok(Self::StoneOrchard),
            40 => Ok(Self::Crosscurrent),
            39 => Ok(Self::SunriseRidge),
            38 => Ok(Self::Rainfall),
            37 => Ok(Self::AmberLock),
            36 => Ok(Self::NorthWind),
            35 => Ok(Self::RedwoodTrail),
            34 => Ok(Self::CrownRelay),
            33 => Ok(Self::SilverSpire),
            32 => Ok(Self::ThreeKeys),
            31 => Ok(Self::LanternWalk),
            30 => Ok(Self::GlassArcade),
            29 => Ok(Self::Kingfisher),
            28 => Ok(Self::PocketParade),
            27 => Ok(Self::MirrorHall),
            26 => Ok(Self::SnowBridge),
            25 => Ok(Self::HarborLights),
            24 => Ok(Self::HighMeadow),
            23 => Ok(Self::TidalRing),
            22 => Ok(Self::PaintedSteps),
            21 => Ok(Self::MoonLadder),
            20 => Ok(Self::Switchback),
            19 => Ok(Self::SilkRoad),
            _ => Err(invalid("Unsupported resume profile")),
        }
    }

    pub const fn shuffle_version(self) -> u8 {
        match self {
            Self::Klondike(_)
            | Self::Thoughtful
            | Self::Whitehead
            | Self::Easthaven
            | Self::Yukon
            | Self::Russian => Game::SHUFFLE_VERSION,
            Self::FreeCell | Self::Bakers | Self::EightOff | Self::Seahaven => {
                freecell::Game::SHUFFLE_VERSION
            }
            Self::SpiderOne | Self::SpiderTwo => spider::Game::SHUFFLE_VERSION,
            Self::SpiderFour => solgame_core::engine::spider::SPIDER_4SUIT_SHUFFLE_REVISION,
            Self::Spiderette => solgame_core::engine::spider::SPIDERETTE_SHUFFLE_REVISION,
            Self::FortyThieves => 1,
            Self::CopperGate => 1,
            Self::EveningStar => 1,
            Self::TurningMill => 1,
            Self::Canfield => 1,
            Self::Accordion => 1,
            Self::Clock => 1,
            Self::TriPeaks => 1,
            Self::TwinFalls => 1,
            Self::SunVault => 1,
            Self::HiddenBrook => 1,
            Self::GardenMaze => 1,
            Self::EchoChamber => 1,
            Self::Archipelago => 1,
            Self::RoyalFountain => 1,
            Self::SpringWell => 1,
            Self::AutumnLoop => 1,
            Self::DawnChorus => 1,
            Self::RiverJunction => 1,
            Self::SlateQuarry => 1,
            Self::SpiralCourt => 1,
            Self::KingsFerry => 1,
            Self::StoneOrchard => 1,
            Self::Crosscurrent => 1,
            Self::SunriseRidge => 1,
            Self::Rainfall => 1,
            Self::AmberLock => 1,
            Self::NorthWind => 1,
            Self::RedwoodTrail => 1,
            Self::CrownRelay => 1,
            Self::SilverSpire => 1,
            Self::ThreeKeys => 1,
            Self::LanternWalk => 1,
            Self::GlassArcade => 1,
            Self::Kingfisher => 1,
            Self::PocketParade => 1,
            Self::MirrorHall => 1,
            Self::SnowBridge => 1,
            Self::HarborLights => 1,
            Self::HighMeadow => 1,
            Self::TidalRing => 1,
            Self::PaintedSteps => 1,
            Self::MoonLadder => 1,
            Self::Switchback => 1,
            Self::SilkRoad => 1,
            Self::PyramidSinglePass => pyramid::Game::SHUFFLE_VERSION,
            Self::GolfNonWrapping => golf::Game::SHUFFLE_VERSION,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Klondike(Move),
    FreeCell(freecell::Move),
    Spider(spider::Action),
    Pyramid(pyramid::Action),
    Golf(golf::Action),
}

#[derive(Debug)]
pub enum Resumed {
    Klondike(Game),
    FreeCell(freecell::Game),
    Spider(SpiderGame),
    Pyramid(pyramid::Game),
    Golf(golf::Game),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Checkpoint {
    pub attempt: AttemptId,
    pub profile: Profile,
    pub shuffle_version: u8,
    pub seed: u64,
    pub elapsed_ms: u64,
    pub actions: Vec<Action>,
}

#[derive(Clone, Copy)]
pub enum HistoryProfile {
    FreeCell,
    Bakers,
    EightOff,
    Seahaven,
    Spiderette,
    SpiderOne,
    SpiderTwo,
    SpiderFour,
    PyramidSinglePass,
    GolfNonWrapping,
}

impl From<HistoryProfile> for Profile {
    fn from(profile: HistoryProfile) -> Self {
        match profile {
            HistoryProfile::FreeCell => Self::FreeCell,
            HistoryProfile::Bakers => Self::Bakers,
            HistoryProfile::EightOff => Self::EightOff,
            HistoryProfile::Seahaven => Self::Seahaven,
            HistoryProfile::Spiderette => Self::Spiderette,
            HistoryProfile::SpiderOne => Self::SpiderOne,
            HistoryProfile::SpiderTwo => Self::SpiderTwo,
            HistoryProfile::SpiderFour => Self::SpiderFour,
            HistoryProfile::PyramidSinglePass => Self::PyramidSinglePass,
            HistoryProfile::GolfNonWrapping => Self::GolfNonWrapping,
        }
    }
}

/// Bounded applied-action timeline with native first-win accounting.
pub struct Timeline {
    attempt: Attempt,
    profile: Profile,
    observed_win: bool,
    actions: Vec<Action>,
    depth: usize,
}

impl Timeline {
    fn deal(profile: HistoryProfile, seed: u64) -> Deal {
        let variant = match profile {
            HistoryProfile::FreeCell => Variant::FreeCell,
            HistoryProfile::Bakers => Variant::Bakers,
            HistoryProfile::EightOff => Variant::EightOff,
            HistoryProfile::Seahaven => Variant::Seahaven,
            HistoryProfile::Spiderette => Variant::Spiderette,
            HistoryProfile::SpiderOne => Variant::SpiderOne,
            HistoryProfile::SpiderTwo => Variant::SpiderTwo,
            HistoryProfile::SpiderFour => Variant::SpiderFour,
            HistoryProfile::PyramidSinglePass => Variant::PyramidSinglePass,
            HistoryProfile::GolfNonWrapping => Variant::GolfNonWrapping,
        };
        Deal {
            variant,
            seed,
            shuffle_version: Profile::from(profile).shuffle_version(),
        }
    }

    pub fn new(profile: HistoryProfile, seed: u64) -> Self {
        Self {
            attempt: Attempt::start(Self::deal(profile, seed)),
            profile: profile.into(),
            observed_win: false,
            actions: Vec::new(),
            depth: 0,
        }
    }

    pub fn from_checkpoint(profile: HistoryProfile, c: Checkpoint) -> io::Result<Self> {
        if Profile::from(profile) != c.profile {
            return Err(invalid("Checkpoint is not for this history profile"));
        }
        Ok(Self {
            attempt: Attempt::resume_unwon(c.attempt, Self::deal(profile, c.seed), c.elapsed_ms),
            profile: c.profile,
            observed_win: false,
            depth: c.actions.len(),
            actions: c.actions,
        })
    }

    fn spider_history_profile(profile: SpiderProfile) -> HistoryProfile {
        match profile {
            SpiderProfile::OneSuit => HistoryProfile::SpiderOne,
            SpiderProfile::TwoSuit => HistoryProfile::SpiderTwo,
            SpiderProfile::FourSuit => HistoryProfile::SpiderFour,
            SpiderProfile::Spiderette => HistoryProfile::Spiderette,
        }
    }

    pub fn new_spider(profile: SpiderProfile, seed: u64) -> Self {
        Self::new(Self::spider_history_profile(profile), seed)
    }

    pub fn from_spider_checkpoint(profile: SpiderProfile, c: Checkpoint) -> io::Result<Self> {
        Self::from_checkpoint(Self::spider_history_profile(profile), c)
    }

    pub fn set_clock_paused(&mut self, paused: bool) {
        self.attempt.set_clock_paused(paused || self.depth == 0);
    }

    /// The attempt's identity, plus its record when it is an unfinished deal
    /// with at least one move on the board (a candidate for abandonment).
    pub fn attempt_state(&self, won: bool) -> (AttemptId, Option<Win>) {
        let open = !won && !self.attempt.has_won() && self.depth > 0;
        (
            self.attempt.id(),
            open.then(|| self.attempt.progress(self.depth as u64)),
        )
    }

    pub fn observe_win(&mut self, won: bool) -> Option<Win> {
        let was_won = std::mem::replace(&mut self.observed_win, won);
        (won && !was_won).then(|| self.attempt.won(self.depth as u64))
    }

    pub fn progress(&self) -> crate::history::Win {
        self.attempt.progress(self.depth as u64)
    }
    pub fn applied(&mut self, action: Action) {
        if self.depth == 0 {
            self.attempt.set_clock_paused(false);
        }
        self.actions.truncate(self.depth);
        self.depth += 1;
        if self.actions.len() < MAX_ACTIONS {
            self.actions.push(action);
        }
    }

    pub fn undone(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }
    pub fn redone(&mut self) {
        self.depth += 1;
    }

    pub fn checkpoint(&self, won: bool) -> io::Result<Checkpoint> {
        if won || self.attempt.has_won() {
            return Err(io::Error::other("Only unfinished attempts can be saved"));
        }
        if self.depth > self.actions.len() {
            return Err(io::Error::other(
                "This deal exceeds the checkpoint move limit",
            ));
        }
        Ok(Checkpoint {
            attempt: self.attempt.id(),
            profile: self.profile,
            seed: self.attempt.deal().seed,
            shuffle_version: self.profile.shuffle_version(),
            elapsed_ms: self.attempt.elapsed_ms(),
            actions: self.actions[..self.depth].to_vec(),
        })
    }
}

impl Checkpoint {
    pub fn new(profile: Profile, seed: u64) -> Self {
        Self {
            attempt: AttemptId::new(),
            profile,
            shuffle_version: profile.shuffle_version(),
            seed,
            elapsed_ms: 0,
            actions: Vec::new(),
        }
    }

    /// The profile's initial legacy game, before any action.
    fn replay_empty(&self) -> io::Result<Resumed> {
        Checkpoint {
            actions: Vec::new(),
            ..self.clone()
        }
        .replay()
    }

    pub fn replay(&self) -> io::Result<Resumed> {
        if self.shuffle_version != self.profile.shuffle_version() {
            return Err(invalid("Unsupported resume shuffle version"));
        }
        if self.actions.len() > MAX_ACTIONS {
            return Err(invalid("Resume action limit exceeded"));
        }
        let mut game = match self.profile {
            Profile::Klondike(profile) => {
                Resumed::Klondike(Game::with_draw_profile(self.seed, profile))
            }
            Profile::Thoughtful => Resumed::Klondike(Game::thoughtful(self.seed)),
            Profile::Whitehead => Resumed::Klondike(Game::whitehead(self.seed)),
            Profile::Easthaven => Resumed::Klondike(Game::easthaven(self.seed)),
            Profile::Yukon => Resumed::Klondike(Game::yukon(self.seed)),
            Profile::Russian => Resumed::Klondike(Game::russian(self.seed)),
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
            | Profile::Canfield
            | Profile::Accordion
            | Profile::Clock
            | Profile::TriPeaks
            | Profile::EveningStar
            | Profile::CopperGate => {
                return Err(io::Error::other(
                    "This game requires the generic save format",
                ))
            }
            Profile::FreeCell => Resumed::FreeCell(freecell::Game::new(self.seed)),
            Profile::Bakers => Resumed::FreeCell(freecell::Game::with_profile(
                self.seed,
                freecell::Profile::Bakers,
            )),
            Profile::EightOff => Resumed::FreeCell(freecell::Game::with_profile(
                self.seed,
                freecell::Profile::EightOff,
            )),
            Profile::Seahaven => Resumed::FreeCell(freecell::Game::with_profile(
                self.seed,
                freecell::Profile::Seahaven,
            )),
            Profile::SpiderOne => Resumed::Spider(SpiderGame::new(self.seed)),
            Profile::SpiderTwo => {
                Resumed::Spider(SpiderGame::with_profile(self.seed, SpiderProfile::TwoSuit))
            }
            Profile::SpiderFour => {
                Resumed::Spider(SpiderGame::with_profile(self.seed, SpiderProfile::FourSuit))
            }
            Profile::Spiderette => Resumed::Spider(SpiderGame::with_profile(
                self.seed,
                SpiderProfile::Spiderette,
            )),
            Profile::PyramidSinglePass => {
                Resumed::Pyramid(pyramid::Game::new(self.seed, pyramid::Profile::SinglePass))
            }
            Profile::GolfNonWrapping => {
                Resumed::Golf(golf::Game::new(self.seed, golf::Profile::NonWrapping))
            }
        };
        for action in &self.actions {
            let legal = match (&mut game, action) {
                (Resumed::Klondike(g), Action::Klondike(a)) => g.apply(*a).is_ok(),
                (Resumed::FreeCell(g), Action::FreeCell(a)) => g.apply(*a).is_ok(),
                (Resumed::Spider(g), Action::Spider(a)) => g.apply(*a).is_ok(),
                (Resumed::Pyramid(g), Action::Pyramid(a)) => g.apply(*a).is_ok(),
                (Resumed::Golf(g), Action::Golf(a)) => g.apply(*a).is_ok(),
                _ => false,
            };
            if !legal {
                return Err(invalid("Illegal resume action"));
            }
        }
        if matches!(&game, Resumed::Pyramid(g) if g.outcome() != pyramid::Outcome::InProgress) {
            return Err(invalid("Only in-progress Pyramid deals can be resumed"));
        }
        if matches!(&game, Resumed::Golf(g) if g.outcome() != golf::Outcome::InProgress) {
            return Err(invalid("Only in-progress Golf deals can be resumed"));
        }
        Ok(game)
    }

    fn encode(&self) -> io::Result<Vec<u8>> {
        self.replay()?;
        let mut bytes = Vec::new();
        bytes.extend(MAGIC);
        bytes.extend(self.attempt.key().bytes());
        bytes.push(self.profile.code());
        bytes.push(self.shuffle_version);
        bytes.extend(self.seed.to_le_bytes());
        bytes.extend(self.elapsed_ms.to_le_bytes());
        let count = u16::try_from(self.actions.len())
            .map_err(|_| invalid("Resume action limit exceeded"))?;
        bytes.extend(count.to_le_bytes());
        for &action in &self.actions {
            bytes.extend(encode_action(action)?);
        }
        Ok(bytes)
    }

    fn decode(bytes: &[u8]) -> io::Result<(Self, Resumed)> {
        if bytes.len() > MAX_FILE {
            return Err(invalid("Resume file is too large"));
        }
        let body = bytes
            .strip_prefix(MAGIC)
            .ok_or_else(|| invalid("Unsupported resume format"))?;
        let (header, actions) = body
            .split_at_checked(HEADER_LEN)
            .ok_or_else(|| invalid("Truncated resume header"))?;
        let count = usize::from(u16::from_le_bytes(
            header[KEY_LEN + 18..HEADER_LEN]
                .try_into()
                .expect("fixed action count"),
        ));
        if count > MAX_ACTIONS || actions.len() != count * 4 {
            return Err(invalid("Resume action count does not match file length"));
        }
        let attempt = std::str::from_utf8(&header[..KEY_LEN])
            .ok()
            .and_then(AttemptId::parse_key)
            .ok_or_else(|| invalid("Invalid resume attempt ID"))?;
        let profile = Profile::from_code(header[KEY_LEN])?;
        let checkpoint = Checkpoint {
            attempt,
            profile,
            shuffle_version: header[KEY_LEN + 1],
            seed: u64::from_le_bytes(
                header[KEY_LEN + 2..KEY_LEN + 10]
                    .try_into()
                    .expect("fixed header"),
            ),
            elapsed_ms: u64::from_le_bytes(
                header[KEY_LEN + 10..KEY_LEN + 18]
                    .try_into()
                    .expect("fixed elapsed field"),
            ),
            actions: actions
                .chunks_exact(4)
                .map(|a| decode_action(profile, a.try_into().expect("fixed action")))
                .collect::<io::Result<_>>()?,
        };
        let game = checkpoint.replay()?;
        Ok((checkpoint, game))
    }
}

// Fixed four-byte opcodes. Piles have explicit codes independent of the Rust
// enum layout, usize size, or machine endianness.
fn encode_action(action: Action) -> io::Result<[u8; 4]> {
    fn bounded(n: usize, limit: u8) -> io::Result<u8> {
        u8::try_from(n)
            .ok()
            .filter(|x| *x < limit)
            .ok_or_else(|| invalid("Resume action index out of bounds"))
    }
    fn freecell_pile(pile: freecell::Pile) -> io::Result<u8> {
        match pile {
            freecell::Pile::Column(n @ 0..=7) => bounded(n, 8),
            freecell::Pile::Column(n) => Ok(20 + bounded(n - 8, 2)?),
            freecell::Pile::Cell(n @ 0..=3) => Ok(8 + bounded(n, 4)?),
            freecell::Pile::Cell(n) => Ok(16 + bounded(n - 4, 4)?),
            freecell::Pile::Foundation(suit) => Ok(12 + suit_code(suit)),
        }
    }
    fn pyramid_source(source: pyramid::Source) -> u8 {
        match source {
            pyramid::Source::Pyramid(pos) => pos.index() as u8,
            pyramid::Source::Waste => 28,
        }
    }
    Ok(match action {
        Action::Klondike(Move::Draw) | Action::Spider(spider::Action::DealRow) => [0, 0, 0, 0],
        Action::Klondike(Move::Transfer { from, to }) => {
            let (src, index) = match from {
                Source::Tableau { column, index } => (bounded(column, 7)?, bounded(index, 52)?),
                Source::Waste => (7, 0),
                Source::Foundation(suit) => (8 + suit_code(suit), 0),
            };
            let dst = match to {
                Destination::Tableau(n) => bounded(n, 7)?,
                Destination::Foundation(suit) => 8 + suit_code(suit),
            };
            [1, src, index, dst]
        }
        Action::FreeCell(mv) => [
            1,
            freecell_pile(mv.from)?,
            bounded(mv.count, 53)?,
            freecell_pile(mv.to)?,
        ],
        Action::Pyramid(pyramid::Action::Draw) => [0, 0, 0, 0],
        Action::Pyramid(pyramid::Action::RemoveKing(source)) => [1, pyramid_source(source), 0, 0],
        Action::Pyramid(pyramid::Action::RemovePair(first, second)) => {
            [2, pyramid_source(first), pyramid_source(second), 0]
        }
        Action::Golf(golf::Action::Draw) => [0, 0, 0, 0],
        Action::Golf(golf::Action::Play { column }) => {
            [1, bounded(column, golf::COLUMNS as u8)?, 0, 0]
        }
        Action::Spider(spider::Action::Move { from, index, to }) => [
            1,
            bounded(from, 10)?,
            bounded(index, 104)?,
            bounded(to, 10)?,
        ],
    })
}

fn decode_action(profile: Profile, record: [u8; 4]) -> io::Result<Action> {
    fn freecell_pile(code: u8, profile: Profile) -> io::Result<freecell::Pile> {
        Ok(match code {
            0..=7 => freecell::Pile::Column(usize::from(code)),
            8..=11 => freecell::Pile::Cell(usize::from(code - 8)),
            12..=15 => freecell::Pile::Foundation(Suit::ALL[usize::from(code - 12)]),
            16..=19 if profile == Profile::EightOff => {
                freecell::Pile::Cell(usize::from(code - 16) + 4)
            }
            20..=21 if profile == Profile::Seahaven => {
                freecell::Pile::Column(usize::from(code - 20) + 8)
            }
            _ => return Err(invalid("Invalid resume FreeCell pile")),
        })
    }
    fn pyramid_source(code: u8) -> io::Result<pyramid::Source> {
        if code == 28 {
            return Ok(pyramid::Source::Waste);
        }
        pyramid::Position::from_index(code.into())
            .map(pyramid::Source::Pyramid)
            .ok_or_else(|| invalid("Invalid resume Pyramid source"))
    }
    let [op, src, index, dst] = record;
    let action = match (profile, record) {
        (
            Profile::Klondike(_) | Profile::Thoughtful | Profile::Whitehead | Profile::Easthaven,
            [0, 0, 0, 0],
        ) => Action::Klondike(Move::Draw),
        (
            Profile::SpiderOne | Profile::SpiderTwo | Profile::SpiderFour | Profile::Spiderette,
            [0, 0, 0, 0],
        ) => Action::Spider(spider::Action::DealRow),
        (
            Profile::Klondike(_)
            | Profile::Thoughtful
            | Profile::Whitehead
            | Profile::Easthaven
            | Profile::Yukon
            | Profile::Russian,
            _,
        ) if op == 1 => {
            let from = match src {
                0..=6 => Source::Tableau {
                    column: src.into(),
                    index: index.into(),
                },
                7 if index == 0 => Source::Waste,
                8..=11 if index == 0 => Source::Foundation(Suit::ALL[usize::from(src - 8)]),
                _ => return Err(invalid("Invalid resume Klondike source")),
            };
            let to = match dst {
                0..=6 => Destination::Tableau(dst.into()),
                8..=11 => Destination::Foundation(Suit::ALL[usize::from(dst - 8)]),
                _ => return Err(invalid("Invalid resume Klondike destination")),
            };
            Action::Klondike(Move::Transfer { from, to })
        }
        (Profile::FreeCell | Profile::Bakers | Profile::EightOff | Profile::Seahaven, _)
            if op == 1 =>
        {
            Action::FreeCell(freecell::Move {
                from: freecell_pile(src, profile)?,
                to: freecell_pile(dst, profile)?,
                count: index.into(),
            })
        }
        (
            Profile::SpiderOne | Profile::SpiderTwo | Profile::SpiderFour | Profile::Spiderette,
            _,
        ) if op == 1 => Action::Spider(spider::Action::Move {
            from: src.into(),
            index: index.into(),
            to: dst.into(),
        }),
        (Profile::PyramidSinglePass, [0, 0, 0, 0]) => Action::Pyramid(pyramid::Action::Draw),
        (Profile::PyramidSinglePass, [1, source, 0, 0]) => {
            Action::Pyramid(pyramid::Action::RemoveKing(pyramid_source(source)?))
        }
        (Profile::PyramidSinglePass, [2, first, second, 0]) if first != second => Action::Pyramid(
            pyramid::Action::RemovePair(pyramid_source(first)?, pyramid_source(second)?),
        ),
        (Profile::GolfNonWrapping, [0, 0, 0, 0]) => Action::Golf(golf::Action::Draw),
        (Profile::GolfNonWrapping, [1, column, 0, 0]) => Action::Golf(golf::Action::Play {
            column: column.into(),
        }),
        _ => return Err(invalid("Unknown resume action")),
    };
    (encode_action(action)? == record)
        .then_some(action)
        .ok_or_else(|| invalid("Noncanonical resume action"))
}

const fn suit_code(suit: Suit) -> u8 {
    match suit {
        Suit::Clubs => 0,
        Suit::Diamonds => 1,
        Suit::Hearts => 2,
        Suit::Spades => 3,
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

pub struct Store(PathBuf);

struct Cleanup<'a>(&'a Path);
impl Drop for Cleanup<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.0);
    }
}

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    pub fn for_user() -> io::Result<Self> {
        fn absolute(key: &str) -> Option<PathBuf> {
            std::env::var_os(key)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
        }
        let base = if cfg!(target_os = "windows") {
            absolute("LOCALAPPDATA")
        } else if cfg!(target_os = "macos") {
            absolute("HOME").map(|p| p.join("Library/Application Support"))
        } else {
            absolute("XDG_DATA_HOME").or_else(|| absolute("HOME").map(|p| p.join(".local/share")))
        };
        base.map(|path| Self::new(path.join("solgame/checkpoint.bin")))
            .ok_or_else(|| io::Error::other("No user data directory"))
    }

    /// The automatic-save slot of one game: `solgame/saves/<game id>.bin`.
    /// Ids come from specs, but a slot path must never escape its directory.
    pub fn for_game(game_id: &str) -> io::Result<Self> {
        let main = Self::for_user()?;
        Self::in_dir(&main.0.with_file_name("saves"), game_id)
    }

    pub fn in_dir(dir: &Path, game_id: &str) -> io::Result<Self> {
        let safe = !game_id.is_empty()
            && game_id.len() <= 64
            && game_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if !safe {
            return Err(invalid("Unsafe game id for a save slot"));
        }
        Ok(Self::new(dir.join(format!("{game_id}.bin"))))
    }

    pub fn exists(&self) -> bool {
        fs::symlink_metadata(&self.0).is_ok()
    }

    /// Delete the slot. A missing file is success.
    pub fn clear(&self) -> io::Result<()> {
        match fs::remove_file(&self.0) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn read(&self) -> io::Result<Option<Vec<u8>>> {
        let meta = match fs::symlink_metadata(&self.0) {
            Ok(meta) => meta,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        if !meta.is_file() || meta.len() > MAX_FILE.max(save::MAX_FILE) as u64 {
            return Err(invalid("Not a bounded regular resume file"));
        }
        let mut bytes = Vec::new();
        File::open(&self.0)?
            .take(MAX_FILE.max(save::MAX_FILE) as u64 + 1)
            .read_to_end(&mut bytes)?;
        Ok(Some(bytes))
    }

    /// The legacy-format checkpoint, if that is what the file holds.
    pub fn load(&self) -> io::Result<Option<(Checkpoint, Resumed)>> {
        match self.read()? {
            None => Ok(None),
            Some(bytes) => Checkpoint::decode(&bytes).map(Some),
        }
    }

    /// Whatever the file holds. Legacy Klondike-family checkpoints are converted
    /// to the generic format; other legacy games load as before.
    pub fn load_any(&self) -> io::Result<Option<Saved>> {
        let Some(bytes) = self.read()? else {
            return Ok(None);
        };
        if bytes.starts_with(save::MAGIC) {
            let save = SaveGame::decode(&bytes)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            return Ok(Some(Saved::Generic(save)));
        }
        let (checkpoint, _) = Checkpoint::decode(&bytes)?;
        if klondike_game_id(checkpoint.profile).is_some() {
            return legacy_klondike_to_generic(&checkpoint).map(|s| Some(Saved::Generic(s)));
        }
        if crate::save_bridge::game_id(checkpoint.profile).is_some() {
            return crate::save_bridge::checkpoint_to_save(&checkpoint)
                .map(|s| Some(Saved::Generic(s)));
        }
        Err(invalid("Unsupported resume profile"))
    }

    /// Cooperating writers serialize with an exclusive sibling lock. A stale
    /// lock (e.g. after a crash) intentionally fails closed instead of risking
    /// another process's checkpoint. Caller must surface I/O errors.
    pub fn save(&self, checkpoint: &Checkpoint) -> io::Result<()> {
        self.write_atomic(&checkpoint.encode()?, &checkpoint.attempt.key())
    }

    pub fn save_generic(&self, save: &SaveGame) -> io::Result<()> {
        let bytes = save
            .encode()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        // Refuse anything the registry cannot replay, as the legacy writer does.
        save.replay()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        use std::fmt::Write as _;
        let mut label = String::with_capacity(save.attempt.len() * 2);
        for b in &save.attempt {
            write!(&mut label, "{b:02x}").expect("writing to a String cannot fail");
        }
        self.write_atomic(&bytes, &label)
    }

    fn write_atomic(&self, bytes: &[u8], label: &str) -> io::Result<()> {
        let dir = self
            .0
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| io::Error::other("Resume path needs a parent directory"))?;
        fs::create_dir_all(dir)?;
        fn add_suffix(path: &Path, suffix: &str) -> PathBuf {
            let mut name = path.as_os_str().to_os_string();
            name.push(suffix);
            PathBuf::from(name)
        }
        let lock = add_suffix(&self.0, ".lock");
        drop(
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&lock)?,
        );
        let _lock = Cleanup(&lock);
        self.load_any()?; // Preserve any unreadable or unsupported prior checkpoint.
        let scratch = add_suffix(&self.0, &format!(".{label}.tmp"));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&scratch)?;
        let _scratch = Cleanup(&scratch);
        let ready = file.write_all(bytes).and_then(|_| file.sync_all());
        drop(file);
        ready?;
        fs::rename(&scratch, &self.0)?;
        #[cfg(unix)]
        File::open(dir)?.sync_all()?;
        Ok(())
    }
}

/// What a checkpoint file holds.
#[derive(Debug)]
pub enum Saved {
    Generic(SaveGame),
}

/// Registry id of a Klondike-family profile, which now saves in the generic format.
pub fn klondike_game_id(profile: Profile) -> Option<&'static str> {
    use engine::klondike::*;
    Some(match profile {
        Profile::Klondike(DrawProfile::One) => KLONDIKE_DRAW1,
        Profile::Klondike(DrawProfile::Three) => KLONDIKE_DRAW3,
        Profile::Thoughtful => THOUGHTFUL,
        Profile::Whitehead => WHITEHEAD,
        Profile::Easthaven => EASTHAVEN,
        Profile::Yukon => YUKON,
        Profile::Russian => RUSSIAN,
        _ => return None,
    })
}

/// Replay a legacy Klondike-family checkpoint on the legacy and shared engines
/// in lockstep, translating each action; fails if the two ever disagree.
pub fn legacy_klondike_to_generic(checkpoint: &Checkpoint) -> io::Result<SaveGame> {
    let id = klondike_game_id(checkpoint.profile)
        .ok_or_else(|| invalid("Not a Klondike-family checkpoint"))?;
    let entry = registry::lookup_str(id).ok_or_else(|| invalid("Unknown game"))?;
    let mut generic: RuleGame = entry
        .start(checkpoint.seed)
        .map_err(|_| invalid("Unknown game"))?;
    let Resumed::Klondike(mut legacy) = checkpoint.replay_empty()? else {
        return Err(invalid("Not a Klondike-family checkpoint"));
    };
    let spec = entry.spec().clone();
    let tableau = spec.zones_of(ZoneRole::Tableau);
    let foundations = spec.zones_of(ZoneRole::Foundation);
    let mut actions = Vec::new();
    for action in &checkpoint.actions {
        let Action::Klondike(mv) = *action else {
            return Err(invalid("Illegal resume action"));
        };
        let translated = match mv {
            Move::Draw => [engine::Action::Draw, engine::Action::DealRow]
                .into_iter()
                .find(|&a| generic.can_apply(a))
                .ok_or_else(|| invalid("Illegal resume action"))?,
            Move::Transfer { from, to } => {
                let (from_zone, count) = match from {
                    Source::Waste => (spec.first_of(ZoneRole::Waste), 1),
                    Source::Foundation(s) => (foundations.get(s as usize).copied(), 1),
                    Source::Tableau { column, index } => (
                        tableau.get(column).copied(),
                        legacy.column(column).len().saturating_sub(index),
                    ),
                };
                let to_zone = match to {
                    Destination::Tableau(c) => tableau.get(c).copied(),
                    Destination::Foundation(s) => foundations.get(s as usize).copied(),
                };
                match (from_zone, to_zone, u8::try_from(count)) {
                    (Some(from), Some(to), Ok(count)) => engine::Action::Move { from, count, to },
                    _ => return Err(invalid("Illegal resume action")),
                }
            }
        };
        legacy
            .apply(mv)
            .map_err(|_| invalid("Illegal resume action"))?;
        generic
            .apply(translated)
            .map_err(|_| invalid("Resume action differs between engines"))?;
        actions.push(translated);
    }
    Ok(SaveGame {
        deal: generic.deal_id(),
        attempt: checkpoint.attempt.to_bytes(),
        elapsed_ms: checkpoint.elapsed_ms,
        standard_score: false,
        actions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checkpoint(profile: Profile, actions: Vec<Action>) -> Checkpoint {
        let seed = 42;
        let shuffle_version = profile.shuffle_version();
        let attempt = Attempt::start(Deal {
            variant: Variant::KlondikeDrawOne,
            shuffle_version,
            seed,
        });
        Checkpoint {
            attempt: attempt.id(),
            profile,
            shuffle_version,
            seed,
            elapsed_ms: 1234,
            actions,
        }
    }

    fn roundtrip(c: &Checkpoint) -> io::Result<Resumed> {
        let (decoded, restored) = Checkpoint::decode(&c.encode()?)?;
        assert_eq!(&decoded, c);
        Ok(restored)
    }

    #[test]
    fn golf_v2_codes_and_legacy_profile_bytes_are_stable() -> io::Result<()> {
        let p = Profile::GolfNonWrapping;
        assert_eq!(
            decode_action(p, [0, 0, 0, 0])?,
            Action::Golf(golf::Action::Draw)
        );
        assert_eq!(
            decode_action(p, [1, 6, 0, 0])?,
            Action::Golf(golf::Action::Play { column: 6 })
        );
        for bad in [[0, 1, 0, 0], [1, 7, 0, 0], [1, 6, 1, 0], [2, 0, 0, 0]] {
            assert!(decode_action(p, bad).is_err());
        }
        let mut golf = Checkpoint::new(p, 0);
        golf.actions
            .push(Action::Golf(golf::Action::Play { column: 5 }));
        let bytes = golf.encode()?;
        assert_eq!(bytes[MAGIC.len() + KEY_LEN], 5);
        assert_eq!(&bytes[bytes.len() - 4..], &[1, 5, 0, 0]);
        let (parsed, Resumed::Golf(g)) = Checkpoint::decode(&bytes)? else {
            panic!("wrong engine")
        };
        assert_eq!(parsed, golf);
        assert_eq!(g.move_count(), 1);
        golf.actions
            .push(Action::Golf(golf::Action::Play { column: 0 }));
        golf.actions.push(Action::FreeCell(freecell::Move {
            from: freecell::Pile::Column(0),
            to: freecell::Pile::Cell(0),
            count: 1,
        }));
        assert!(golf.replay().is_err());
        for (code, profile) in [
            Profile::Klondike(DrawProfile::One),
            Profile::Klondike(DrawProfile::Three),
            Profile::FreeCell,
            Profile::SpiderOne,
            Profile::PyramidSinglePass,
        ]
        .into_iter()
        .enumerate()
        {
            let legacy = Checkpoint::new(profile, 42);
            let bytes = legacy.encode()?;
            assert_eq!(bytes[MAGIC.len() + KEY_LEN] as usize, code);
            assert_eq!(Checkpoint::decode(&bytes)?.0, legacy);
        }
        Ok(())
    }

    #[test]
    fn pyramid_v2_opcodes_roundtrip_and_bad_moves_fail_replay() -> io::Result<()> {
        let p = Profile::PyramidSinglePass;
        let source = pyramid::Source::Pyramid(pyramid::Position::new(6, 6).unwrap());
        for (action, bytes) in [
            (pyramid::Action::Draw, [0, 0, 0, 0]),
            (pyramid::Action::RemoveKing(source), [1, 27, 0, 0]),
            (
                pyramid::Action::RemovePair(source, pyramid::Source::Waste),
                [2, 27, 28, 0],
            ),
        ] {
            assert_eq!(encode_action(Action::Pyramid(action))?, bytes);
            assert_eq!(decode_action(p, bytes)?, Action::Pyramid(action));
        }
        for malformed in [[1, 29, 0, 0], [1, 27, 1, 0], [2, 27, 27, 0], [2, 27, 28, 1]] {
            assert!(decode_action(p, malformed).is_err());
        }
        let mut c = checkpoint(p, vec![Action::Pyramid(pyramid::Action::Draw)]);
        assert_eq!(c.encode()?[MAGIC.len() + KEY_LEN], 4);
        c.actions = vec![Action::Pyramid(pyramid::Action::RemoveKing(
            pyramid::Source::Pyramid(pyramid::Position::new(0, 0).unwrap()),
        ))];
        assert!(c.replay().is_err()); // Apex is covered, irrespective of rank.
        c.actions = vec![Action::Pyramid(pyramid::Action::Draw); 25];
        assert!(c.replay().is_err()); // No redeal.
        c.actions.pop();
        let seeded = pyramid::Game::new(c.seed, pyramid::Profile::SinglePass);
        assert_eq!(seeded.outcome(), pyramid::Outcome::InProgress);
        // Find a deck whose exhausted stock leaves a stuck board.
        let (seed, terminal) = (0..4096)
            .find_map(|seed| {
                let mut game = pyramid::Game::new(seed, pyramid::Profile::SinglePass);
                for _ in 0..24 {
                    game.apply(pyramid::Action::Draw).unwrap();
                }
                (game.outcome() == pyramid::Outcome::Stuck).then_some((seed, game))
            })
            .expect("at least one seeded stuck state");
        c.seed = seed;
        assert_eq!(terminal.outcome(), pyramid::Outcome::Stuck);
        assert!(c.replay().is_err());
        Ok(())
    }

    #[test]
    fn klondike_family_checkpoint_tags_stay_distinct_and_legacy_bytes_stable() -> io::Result<()> {
        for (profile, tag, layout) in [
            (
                Profile::Klondike(DrawProfile::One),
                0,
                solgame_core::KlondikeLayout::Classic,
            ),
            (
                Profile::Klondike(DrawProfile::Three),
                1,
                solgame_core::KlondikeLayout::Classic,
            ),
            (
                Profile::Thoughtful,
                8,
                solgame_core::KlondikeLayout::Thoughtful,
            ),
            (
                Profile::Whitehead,
                9,
                solgame_core::KlondikeLayout::Whitehead,
            ),
            (
                Profile::Easthaven,
                10,
                solgame_core::KlondikeLayout::Easthaven,
            ),
        ] {
            let c = checkpoint(profile, vec![Action::Klondike(Move::Draw)]);
            let data = c.encode()?;
            let mut expected = MAGIC.to_vec();
            expected.extend(c.attempt.key().bytes());
            expected.extend([tag, 1]);
            expected.extend(c.seed.to_le_bytes());
            expected.extend(c.elapsed_ms.to_le_bytes());
            expected.extend([1, 0, 0, 0, 0, 0]);
            assert_eq!(data, expected);
            let (decoded, Resumed::Klondike(mut game)) = Checkpoint::decode(&data)? else {
                panic!("Klondike family");
            };
            assert_eq!(decoded, c);
            assert_eq!(game.layout(), layout);
            assert!(game.undo());
            assert!(game.waste().is_empty());
        }
        Ok(())
    }

    #[test]
    fn yukon_checkpoint_tag_and_no_stock_contract() -> io::Result<()> {
        let mut checkpoint = Checkpoint::new(Profile::Yukon, 8);
        checkpoint.actions = vec![Action::Klondike(Move::Transfer {
            from: Source::Tableau {
                column: 2,
                index: 2,
            },
            to: Destination::Tableau(5),
        })];
        let bytes = checkpoint.encode()?;
        let mut expected = MAGIC.to_vec();
        expected.extend(checkpoint.attempt.key().bytes());
        expected.extend([11, 1]);
        expected.extend(checkpoint.seed.to_le_bytes());
        expected.extend(checkpoint.elapsed_ms.to_le_bytes());
        expected.extend([1, 0, 1, 2, 2, 5]);
        assert_eq!(bytes, expected);
        let (decoded, Resumed::Klondike(game)) = Checkpoint::decode(&bytes)? else {
            panic!("Yukon resumes through the shared table");
        };
        assert_eq!(decoded, checkpoint);
        assert_eq!(game.layout(), solgame_core::KlondikeLayout::Yukon);
        checkpoint.actions = vec![Action::Klondike(Move::Draw)];
        assert!(checkpoint.replay().is_err());
        assert!(decode_action(Profile::Yukon, [0; 4]).is_err());
        Ok(())
    }

    #[test]
    fn russian_checkpoint_uses_distinct_tag_and_validates_the_landing_rule() -> io::Result<()> {
        let mv = Action::Klondike(Move::Transfer {
            from: Source::Tableau {
                column: 2,
                index: 5,
            },
            to: Destination::Tableau(6),
        });
        let mut checkpoint = Checkpoint::new(Profile::Russian, 8);
        checkpoint.actions = vec![mv];
        let bytes = checkpoint.encode()?;
        assert_eq!(bytes[MAGIC.len() + checkpoint.attempt.key().len()], 12);
        let (decoded, Resumed::Klondike(game)) = Checkpoint::decode(&bytes)? else {
            panic!("Russian Solitaire resumes through the shared table");
        };
        assert_eq!(decoded, checkpoint);
        assert_eq!(game.layout(), solgame_core::KlondikeLayout::Russian);
        checkpoint.profile = Profile::Yukon;
        assert!(checkpoint.replay().is_err());
        assert!(decode_action(Profile::Russian, [0; 4]).is_err());
        Ok(())
    }

    #[test]
    fn bakers_wire_tag_does_not_replace_freecell_codec() -> io::Result<()> {
        let mut checkpoint = Checkpoint::new(Profile::Bakers, 1);
        checkpoint.actions = vec![Action::FreeCell(freecell::Move {
            from: freecell::Pile::Column(1),
            to: freecell::Pile::Column(4),
            count: 2,
        })];
        let bytes = checkpoint.encode()?;
        assert_eq!(bytes[MAGIC.len() + checkpoint.attempt.key().len()], 13);
        let (decoded, Resumed::FreeCell(game)) = Checkpoint::decode(&bytes)? else {
            panic!("Baker’s Game resumes through FreeCell");
        };
        assert_eq!(decoded, checkpoint);
        assert_eq!(game.profile(), freecell::Profile::Bakers);
        checkpoint.profile = Profile::FreeCell;
        assert!(checkpoint.replay().is_err());
        Ok(())
    }

    #[test]
    fn eight_off_extra_cell_codes_leave_existing_freecell_codes_unchanged() -> io::Result<()> {
        let mv = Action::FreeCell(freecell::Move {
            from: freecell::Pile::Column(0),
            to: freecell::Pile::Cell(7),
            count: 1,
        });
        let mut checkpoint = Checkpoint::new(Profile::EightOff, 810);
        checkpoint.actions = vec![mv];
        let bytes = checkpoint.encode()?;
        assert_eq!(bytes[MAGIC.len() + checkpoint.attempt.key().len()], 14);
        assert_eq!(encode_action(mv)?, [1, 0, 1, 19]);
        assert_eq!(
            decode_action(Profile::EightOff, [1, 0, 1, 12])?,
            Action::FreeCell(freecell::Move {
                from: freecell::Pile::Column(0),
                to: freecell::Pile::Foundation(Suit::Clubs),
                count: 1,
            })
        );
        let (decoded, Resumed::FreeCell(game)) = Checkpoint::decode(&bytes)? else {
            panic!("Eight Off resumes through FreeCell");
        };
        assert_eq!(decoded, checkpoint);
        assert_eq!(game.profile(), freecell::Profile::EightOff);
        assert!(decode_action(Profile::FreeCell, [1, 0, 1, 19]).is_err());
        assert!(decode_action(Profile::Bakers, [1, 0, 1, 19]).is_err());
        Ok(())
    }

    #[test]
    fn spider_checkpoint_wire_tags_keep_one_suit_bytes_unchanged() -> io::Result<()> {
        for (profile, tag, mode) in [
            (Profile::SpiderOne, 3, SpiderProfile::OneSuit),
            (Profile::SpiderTwo, 6, SpiderProfile::TwoSuit),
            (Profile::SpiderFour, 7, SpiderProfile::FourSuit),
        ] {
            let c = checkpoint(profile, vec![Action::Spider(spider::Action::DealRow)]);
            let mut expected = b"SOLGAME-RESUME-2\n".to_vec();
            expected.extend(c.attempt.key().bytes());
            expected.extend([tag, 1]);
            expected.extend(c.seed.to_le_bytes());
            expected.extend(c.elapsed_ms.to_le_bytes());
            expected.extend([1, 0, 0, 0, 0, 0]);
            let bytes = c.encode()?;
            assert_eq!(bytes, expected);
            let (decoded, Resumed::Spider(game)) = Checkpoint::decode(&bytes)? else {
                panic!("wrong engine");
            };
            assert_eq!(decoded, c);
            assert_eq!(game.profile(), mode);
            assert_eq!(game.stock_len(), 40);

            if mode == SpiderProfile::TwoSuit {
                assert!(Timeline::from_spider_checkpoint(SpiderProfile::OneSuit, c).is_err());
                let mut wrong_version = bytes;
                wrong_version[MAGIC.len() + KEY_LEN + 1] = 2;
                assert!(Checkpoint::decode(&wrong_version).is_err());
            }
        }
        Ok(())
    }

    #[test]
    fn native_variant_attempts_keep_canonical_first_win_after_resume_and_undo() -> io::Result<()> {
        use crate::history::History;
        for (profile, variant) in [
            (Profile::FreeCell, Variant::FreeCell),
            (Profile::SpiderOne, Variant::SpiderOne),
            (Profile::SpiderTwo, Variant::SpiderTwo),
            (Profile::SpiderFour, Variant::SpiderFour),
        ] {
            let mut checkpoint = checkpoint(profile, Vec::new());
            checkpoint.elapsed_ms = 31_000;
            let history_profile = match profile {
                Profile::FreeCell => HistoryProfile::FreeCell,
                Profile::SpiderOne => HistoryProfile::SpiderOne,
                Profile::SpiderTwo => HistoryProfile::SpiderTwo,
                Profile::SpiderFour => HistoryProfile::SpiderFour,
                _ => unreachable!(),
            };
            let mut timeline = Timeline::from_checkpoint(history_profile, checkpoint.clone())?;
            assert_eq!(timeline.observe_win(false), None);
            let win = timeline.observe_win(true).unwrap();
            assert_eq!(win.attempt, checkpoint.attempt);
            assert_eq!(win.deal.variant, variant);
            assert_eq!(win.deal.seed, checkpoint.seed);
            assert!(win.elapsed_ms >= checkpoint.elapsed_ms);
            assert_eq!(timeline.observe_win(true), None);
            assert_eq!(timeline.observe_win(false), None);
            assert!(timeline.checkpoint(false).is_err());
            assert_eq!(timeline.observe_win(true), Some(win));
            let directory =
                std::env::temp_dir().join(format!("solgame-native-win-{}", win.attempt.key()));
            let history = History::new(directory.clone());
            assert!(history.record(win)?);
            assert!(!history.record(win)?);
            assert_eq!(history.get(win.attempt)?, Some(win));
            assert_eq!(history.recent()?, vec![win]);
            std::fs::remove_file(directory.join(win.attempt.key()))?;
            std::fs::remove_dir(directory)?;
            assert_ne!(
                Timeline::new(history_profile, checkpoint.seed)
                    .checkpoint(false)?
                    .attempt,
                win.attempt
            );
        }
        Ok(())
    }

    #[test]
    fn restores_all_profiles_and_rebuilds_undo_timeline() -> io::Result<()> {
        for profile in [DrawProfile::One, DrawProfile::Three] {
            let c = checkpoint(
                Profile::Klondike(profile),
                vec![Action::Klondike(Move::Draw)],
            );
            let Resumed::Klondike(mut game) = roundtrip(&c)? else {
                panic!("wrong engine")
            };
            assert_eq!(
                game.waste().len(),
                if profile == DrawProfile::One { 1 } else { 3 }
            );
            assert!(game.undo());
            assert_eq!(game, Game::with_draw_profile(c.seed, profile));
        }
        let mv = freecell::Move {
            from: freecell::Pile::Column(0),
            to: freecell::Pile::Cell(0),
            count: 1,
        };
        let c = checkpoint(Profile::FreeCell, vec![Action::FreeCell(mv)]);
        let Resumed::FreeCell(mut game) = roundtrip(&c)? else {
            panic!("wrong engine")
        };
        assert!(game.cells()[0].is_some());
        assert!(game.undo());
        assert_eq!(game, freecell::Game::new(c.seed));
        let c = checkpoint(
            Profile::SpiderOne,
            vec![Action::Spider(spider::Action::DealRow)],
        );
        let Resumed::Spider(mut game) = roundtrip(&c)? else {
            panic!("wrong engine")
        };
        assert!(game.undo());
        assert!(!game.undo());
        Ok(())
    }

    #[test]
    fn rejects_truncation_wrong_version_wrong_engine_and_illegal_actions() -> io::Result<()> {
        let mut c = checkpoint(
            Profile::Klondike(DrawProfile::One),
            vec![Action::Klondike(Move::Draw)],
        );
        let mut bytes = c.encode()?;
        bytes.pop();
        assert!(Checkpoint::decode(&bytes).is_err());
        bytes.truncate(bytes.len() - 3); // Removing one whole action is not a valid shorter save.
        assert!(Checkpoint::decode(&bytes).is_err());
        c.shuffle_version += 1;
        assert!(c.replay().is_err());
        c.shuffle_version -= 1;
        c.actions = vec![Action::Spider(spider::Action::DealRow)];
        assert!(c.replay().is_err());
        c.actions = vec![Action::Klondike(Move::Transfer {
            from: Source::Waste,
            to: Destination::Tableau(0),
        })];
        assert!(c.replay().is_err());
        c.actions = vec![Action::Klondike(Move::Draw); MAX_ACTIONS + 1];
        assert!(c.replay().is_err());
        Ok(())
    }

    #[test]
    fn valid_save_replaces_valid_predecessor_but_not_corrupted_file() -> io::Result<()> {
        let mut c = checkpoint(
            Profile::Klondike(DrawProfile::Three),
            vec![Action::Klondike(Move::Draw)],
        );
        let dir = std::env::temp_dir().join(format!("solgame-resume-{}", c.attempt.key()));
        let path = dir.join("save");
        let store = Store::new(path.clone());
        assert!(store.load()?.is_none());
        store.save(&c)?;
        assert_eq!(store.load()?.unwrap().0, c);
        c.actions.pop(); // UI would pop its checkpoint timeline after Undo.
        store.save(&c)?;
        let (stored, Resumed::Klondike(mut restored)) = store.load()?.unwrap() else {
            panic!("wrong engine")
        };
        assert_eq!(stored, c);
        assert!(!restored.undo());
        let lock = dir.join("save.lock");
        fs::write(&lock, [])?;
        assert_eq!(
            store.save(&c).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        fs::remove_file(lock)?;
        fs::write(&path, "future or broken checkpoint")?;
        assert_eq!(
            store.save(&c).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(fs::read_to_string(&path)?, "future or broken checkpoint");
        assert_eq!(fs::read_dir(&dir)?.count(), 1);
        fs::remove_file(path)?;
        fs::remove_dir(dir)
    }

    fn legacy_playout(profile: Profile, seed: u64, steps: usize) -> Checkpoint {
        let Resumed::Klondike(mut game) = Checkpoint::new(profile, seed).replay().unwrap() else {
            panic!("klondike")
        };
        let mut c = Checkpoint::new(profile, seed);
        c.elapsed_ms = 777;
        let mut rng = seed
            .wrapping_mul(2862933555777941757)
            .wrapping_add(3037000493);
        for _ in 0..steps {
            let mut moves = vec![Move::Draw];
            let sources = std::iter::once(Source::Waste)
                .chain(Suit::ALL.map(Source::Foundation))
                .chain((0..7).flat_map(|column| {
                    (0..game.column(column).len())
                        .map(move |index| Source::Tableau { column, index })
                }));
            for from in sources {
                for to in (0..7)
                    .map(Destination::Tableau)
                    .chain(Suit::ALL.map(Destination::Foundation))
                {
                    moves.push(Move::Transfer { from, to });
                }
            }
            let legal: Vec<_> = moves.into_iter().filter(|m| game.can_apply(*m)).collect();
            if legal.is_empty() {
                break;
            }
            rng = rng
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let mv = legal[(rng >> 33) as usize % legal.len()];
            game.apply(mv).unwrap();
            c.actions.push(Action::Klondike(mv));
        }
        c
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("solgame-resume-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("checkpoint")
    }

    #[test]
    fn legacy_klondike_family_checkpoints_load_as_generic_saves() -> io::Result<()> {
        for profile in [
            Profile::Klondike(DrawProfile::One),
            Profile::Klondike(DrawProfile::Three),
            Profile::Thoughtful,
            Profile::Whitehead,
            Profile::Easthaven,
            Profile::Yukon,
            Profile::Russian,
        ] {
            let legacy = legacy_playout(profile, 11, 60);
            assert!(legacy.actions.len() > 3, "{profile:?}");
            let path = scratch(&format!("{profile:?}").replace(['(', ')'], ""));
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(&path, legacy.encode()?)?;
            let Some(Saved::Generic(save)) = Store::new(path.clone()).load_any()? else {
                panic!("{profile:?} should load as generic");
            };
            assert_eq!(save.actions.len(), legacy.actions.len());
            assert_eq!(save.elapsed_ms, 777);
            assert_eq!(AttemptId::from_bytes(&save.attempt), Some(legacy.attempt));
            assert_eq!(save.deal.seed, 11);
            let game = save.replay().map_err(io::Error::other)?;
            assert_eq!(game.move_count(), legacy.actions.len());
            fs::remove_dir_all(path.parent().unwrap())?;
        }
        Ok(())
    }

    #[test]
    fn generic_saves_round_trip_through_the_store_and_old_files_are_preserved() -> io::Result<()> {
        let path = scratch("generic");
        let store = Store::new(path.clone());
        let legacy = legacy_playout(Profile::Yukon, 4, 30);
        let save = legacy_klondike_to_generic(&legacy)?;
        store.save_generic(&save)?;
        let Some(Saved::Generic(back)) = store.load_any()? else {
            panic!("generic file")
        };
        assert_eq!(back, save);
        // A different game replaces it; old files of every game load as generic saves.
        let free = Checkpoint::new(Profile::FreeCell, 3);
        store.save(&free)?;
        assert!(
            matches!(store.load_any()?, Some(Saved::Generic(s)) if s.deal.game.as_str() == "freecell")
        );
        store.save_generic(&save)?;
        // An unreadable prior file is never overwritten.
        fs::write(&path, b"garbage")?;
        assert!(store.save_generic(&save).is_err());
        assert_eq!(fs::read(&path)?, b"garbage");
        // Corrupt generic content is refused rather than guessed.
        let mut bytes = save.encode().unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        fs::write(&path, bytes)?;
        assert!(store.load_any().is_err());
        fs::remove_dir_all(path.parent().unwrap())
    }
}
