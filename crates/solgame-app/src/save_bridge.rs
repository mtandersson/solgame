//! Converts between the legacy per-game checkpoint (fixed opcodes, one enum per
//! game) and the generic [`SaveGame`]. Every game now writes the generic
//! format; legacy files are converted when they are read. The adapters replay
//! each action in lockstep so a conversion fails closed on any disagreement.

use crate::freecell_game::FreecellGame;
use crate::golf_game::GolfGame;
use crate::history::AttemptId;
use crate::pyramid_game::PyramidGame;
use crate::resume::{Action as Saved, Checkpoint, Profile};
use crate::spider_game::{SpiderGame, SpiderProfile};
use solgame_core::engine::{
    self,
    freecell::{BAKERS, EIGHT_OFF, FREECELL, SEAHAVEN},
    golf::GOLF_NON_WRAPPING,
    pyramid::PYRAMID,
    registry,
    save::SaveGame,
    spider::{SPIDERETTE, SPIDER_1SUIT, SPIDER_2SUIT, SPIDER_4SUIT},
};
use std::io;

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// Registry id of a game that this bridge converts (everything but the
/// Klondike family, which `resume` converts itself).
pub fn game_id(profile: Profile) -> Option<&'static str> {
    Some(match profile {
        Profile::FreeCell => FREECELL,
        Profile::Bakers => BAKERS,
        Profile::EightOff => EIGHT_OFF,
        Profile::Seahaven => SEAHAVEN,
        Profile::SpiderOne => SPIDER_1SUIT,
        Profile::SpiderTwo => SPIDER_2SUIT,
        Profile::SpiderFour => SPIDER_4SUIT,
        Profile::Spiderette => SPIDERETTE,
        Profile::PyramidSinglePass => PYRAMID,
        Profile::GolfNonWrapping => GOLF_NON_WRAPPING,
        _ => return None,
    })
}

pub fn profile_of(id: &str) -> Option<Profile> {
    [
        Profile::FreeCell,
        Profile::Bakers,
        Profile::EightOff,
        Profile::Seahaven,
        Profile::SpiderOne,
        Profile::SpiderTwo,
        Profile::SpiderFour,
        Profile::Spiderette,
        Profile::PyramidSinglePass,
        Profile::GolfNonWrapping,
    ]
    .into_iter()
    .find(|&p| game_id(p) == Some(id))
}

/// One game in lockstep with its legacy action vocabulary.
trait Lockstep {
    fn engine(&self, action: Saved) -> Option<engine::Action>;
    fn legacy(&self, action: engine::Action) -> Option<Saved>;
    fn apply(&mut self, action: Saved) -> bool;
}

impl Lockstep for FreecellGame {
    fn engine(&self, action: Saved) -> Option<engine::Action> {
        let Saved::FreeCell(mv) = action else {
            return None;
        };
        self.action_for(mv)
    }
    fn legacy(&self, action: engine::Action) -> Option<Saved> {
        self.move_for(action).map(Saved::FreeCell)
    }
    fn apply(&mut self, action: Saved) -> bool {
        matches!(action, Saved::FreeCell(mv) if FreecellGame::apply(self, mv).is_ok())
    }
}

impl Lockstep for SpiderGame {
    fn engine(&self, action: Saved) -> Option<engine::Action> {
        use solgame_core::spider::Action;

        match action {
            Saved::Spider(a) => self.action_for(a),
            Saved::SpiderCompound { from, index, to } => {
                let engine::Action::Move { from, count, to } =
                    self.action_for(Action::Move { from, index, to })?
                else {
                    return None;
                };
                Some(engine::Action::CompoundMove { from, count, to })
            }
            _ => None,
        }
    }
    fn legacy(&self, action: engine::Action) -> Option<Saved> {
        use solgame_core::spider::Action;

        match action {
            engine::Action::CompoundMove { from, count, to } => {
                let Action::Move { from, index, to } =
                    self.legacy_for(engine::Action::Move { from, count, to })?
                else {
                    return None;
                };
                Some(Saved::SpiderCompound { from, index, to })
            }
            _ => self.legacy_for(action).map(Saved::Spider),
        }
    }
    fn apply(&mut self, action: Saved) -> bool {
        match action {
            Saved::Spider(a) => SpiderGame::apply(self, a).is_ok(),
            Saved::SpiderCompound { from, index, to } => {
                self.apply_compound(from, index, to).is_ok()
            }
            _ => false,
        }
    }
}

impl Lockstep for GolfGame {
    fn engine(&self, action: Saved) -> Option<engine::Action> {
        let Saved::Golf(a) = action else {
            return None;
        };
        self.action_for(a)
    }
    fn legacy(&self, action: engine::Action) -> Option<Saved> {
        self.legacy_for(action).map(Saved::Golf)
    }
    fn apply(&mut self, action: Saved) -> bool {
        matches!(action, Saved::Golf(a) if GolfGame::apply(self, a).is_ok())
    }
}

impl Lockstep for PyramidGame {
    fn engine(&self, action: Saved) -> Option<engine::Action> {
        let Saved::Pyramid(a) = action else {
            return None;
        };
        self.action_for(a)
    }
    fn legacy(&self, action: engine::Action) -> Option<Saved> {
        self.legacy_for(action).map(Saved::Pyramid)
    }
    fn apply(&mut self, action: Saved) -> bool {
        matches!(action, Saved::Pyramid(a) if PyramidGame::apply(self, a).is_ok())
    }
}

fn start(profile: Profile, seed: u64) -> Option<Box<dyn Lockstep>> {
    use solgame_core::{freecell, golf, pyramid};
    Some(match profile {
        Profile::FreeCell => Box::new(FreecellGame::with_profile(seed, freecell::Profile::Classic)),
        Profile::Bakers => Box::new(FreecellGame::with_profile(seed, freecell::Profile::Bakers)),
        Profile::EightOff => Box::new(FreecellGame::with_profile(
            seed,
            freecell::Profile::EightOff,
        )),
        Profile::Seahaven => Box::new(FreecellGame::with_profile(
            seed,
            freecell::Profile::Seahaven,
        )),
        Profile::SpiderOne => Box::new(SpiderGame::with_profile(seed, SpiderProfile::OneSuit)),
        Profile::SpiderTwo => Box::new(SpiderGame::with_profile(seed, SpiderProfile::TwoSuit)),
        Profile::SpiderFour => Box::new(SpiderGame::with_profile(seed, SpiderProfile::FourSuit)),
        Profile::Spiderette => Box::new(SpiderGame::with_profile(seed, SpiderProfile::Spiderette)),
        Profile::PyramidSinglePass => {
            Box::new(PyramidGame::new(seed, pyramid::Profile::SinglePass))
        }
        Profile::GolfNonWrapping => Box::new(GolfGame::new(seed, golf::Profile::NonWrapping)),
        _ => return None,
    })
}

/// A legacy checkpoint of a non-Klondike game as a generic save.
pub fn checkpoint_to_save(checkpoint: &Checkpoint) -> io::Result<SaveGame> {
    let id = game_id(checkpoint.profile).ok_or_else(|| invalid("Unsupported game"))?;
    let mut game =
        start(checkpoint.profile, checkpoint.seed).ok_or_else(|| invalid("Unsupported game"))?;
    let mut actions = Vec::with_capacity(checkpoint.actions.len());
    for &action in &checkpoint.actions {
        let translated = game
            .engine(action)
            .ok_or_else(|| invalid("Illegal resume action"))?;
        if !game.apply(action) {
            return Err(invalid("Illegal resume action"));
        }
        actions.push(translated);
    }
    let deal = registry::lookup_str(id)
        .and_then(|entry| entry.start(checkpoint.seed).ok())
        .ok_or_else(|| invalid("Unknown game"))?
        .deal_id();
    Ok(SaveGame {
        deal,
        attempt: checkpoint.attempt.to_bytes(),
        elapsed_ms: checkpoint.elapsed_ms,
        standard_score: false,
        actions,
    })
}

/// A generic save of a non-Klondike game as the checkpoint the tables resume from.
pub fn save_to_checkpoint(save: &SaveGame) -> io::Result<Checkpoint> {
    // Replay on the engine first: this rejects changed revisions and illegal actions.
    save.replay()
        .map_err(|_| invalid("Save cannot be replayed"))?;
    let profile = profile_of(save.deal.game.as_str()).ok_or_else(|| invalid("Unsupported game"))?;
    let mut game = start(profile, save.deal.seed).ok_or_else(|| invalid("Unsupported game"))?;
    let mut actions = Vec::with_capacity(save.actions.len());
    for &action in &save.actions {
        let legacy = game
            .legacy(action)
            .ok_or_else(|| invalid("Illegal resume action"))?;
        if !game.apply(legacy) {
            return Err(invalid("Illegal resume action"));
        }
        actions.push(legacy);
    }
    Ok(Checkpoint {
        attempt: AttemptId::from_bytes(&save.attempt)
            .ok_or_else(|| invalid("Save has no attempt id"))?,
        profile,
        shuffle_version: profile.shuffle_version(),
        seed: save.deal.seed,
        elapsed_ms: save.elapsed_ms,
        actions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Play each game for a while on its adapter, convert both ways, compare.
    #[test]
    fn checkpoints_round_trip_through_the_generic_save() {
        for profile in [
            Profile::FreeCell,
            Profile::Bakers,
            Profile::EightOff,
            Profile::Seahaven,
            Profile::SpiderOne,
            Profile::SpiderTwo,
            Profile::SpiderFour,
            Profile::Spiderette,
            Profile::PyramidSinglePass,
            Profile::GolfNonWrapping,
        ] {
            let mut checkpoint = Checkpoint::new(profile, 7);
            let mut game = start(profile, 7).unwrap();
            // Follow the first legal action a few dozen times by searching the legacy space.
            for step in 0..30 {
                let Some(action) = legal_legacy(profile, &checkpoint, step) else {
                    break;
                };
                assert!(game.apply(action), "{profile:?}");
                checkpoint.actions.push(action);
            }
            assert!(!checkpoint.actions.is_empty(), "{profile:?}");
            let save = checkpoint_to_save(&checkpoint).unwrap();
            let back = save_to_checkpoint(&save).unwrap();
            assert_eq!(back, checkpoint, "{profile:?}");
            let decoded = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(decoded, save);
        }
    }

    /// The `step`th choice among the legal moves after replaying the checkpoint.
    fn legal_legacy(profile: Profile, played: &Checkpoint, step: usize) -> Option<Saved> {
        use engine::Game as _;
        let entry = registry::lookup_str(game_id(profile)?)?;
        let mut rules = entry.start(played.seed).ok()?;
        let mut mirror = start(profile, played.seed)?;
        for &a in &played.actions {
            let e = mirror.engine(a)?;
            rules.apply(e).ok()?;
            mirror.apply(a);
        }
        let legal = rules.legal_actions();
        let engine_action = *legal.get(step * 3 % legal.len().max(1))?;
        mirror.legacy(engine_action)
    }
}
