use macroquad::prelude::{Rect, Vec2};
use solgame_app::{
    history::{AttemptId, Deal, RecordedScore, Variant, Win},
    resume::Profile,
};
use solgame_core::{scoring::Mode as ScoringMode, DrawProfile};

pub const BUTTON: Rect = Rect::new(495., 528., 200., 35.);

pub fn row(index: usize) -> Rect {
    Rect::new(174., 234. + index as f32 * 33., 770., 29.)
}

pub fn row_at(wins: &[Win], mouse: Vec2) -> Option<usize> {
    (0..wins.len().min(PAGE)).find(|&index| row(index).contains(mouse))
}

pub fn replay_profile(deal: Deal) -> Option<Profile> {
    let profile = match deal.variant {
        Variant::KlondikeDrawOne => Profile::Klondike(DrawProfile::One),
        Variant::KlondikeDrawThree => Profile::Klondike(DrawProfile::Three),
        Variant::FreeCell => Profile::FreeCell,
        Variant::SpiderOne => Profile::SpiderOne,
        Variant::SpiderTwo => Profile::SpiderTwo,
        Variant::SpiderFour => Profile::SpiderFour,
        Variant::Thoughtful => Profile::Thoughtful,
        Variant::Whitehead => Profile::Whitehead,
        Variant::Easthaven => Profile::Easthaven,
        Variant::Yukon => Profile::Yukon,
        Variant::Russian => Profile::Russian,
        Variant::Bakers => Profile::Bakers,
        Variant::EightOff => Profile::EightOff,
        Variant::Seahaven => Profile::Seahaven,
        Variant::Spiderette => Profile::Spiderette,
        Variant::FortyThieves => Profile::FortyThieves,
        Variant::PyramidSinglePass => Profile::PyramidSinglePass,
        Variant::GolfNonWrapping => Profile::GolfNonWrapping,
    };
    (profile.shuffle_version() == deal.shuffle_version).then_some(profile)
}

#[derive(Default)]
pub struct Selection {
    index: usize,
    armed: Option<AttemptId>,
}

impl Selection {
    pub const fn index(&self) -> usize {
        self.index
    }

    pub const fn armed(&self) -> bool {
        self.armed.is_some()
    }

    pub fn select(&mut self, index: usize) {
        self.index = index;
        self.armed = None;
    }

    pub fn step(&mut self, count: usize, down: bool) {
        if count > 0 {
            self.select((self.index + if down { 1 } else { count - 1 }) % count);
        }
    }

    pub fn cancel(&mut self) -> bool {
        self.armed.take().is_some()
    }

    pub fn request(&mut self, wins: &[Win]) -> Option<(Profile, u64)> {
        let win = wins.get(self.index)?;
        let profile = replay_profile(win.deal)?;
        if self.armed.take() == Some(win.attempt) || !crate::appearance::confirm_abandon() {
            Some((profile, win.deal.seed))
        } else {
            self.armed = Some(win.attempt);
            None
        }
    }

    /// The score mode is part of the classic deal's replay identity.
    pub fn replay_scoring(&self, wins: &[Win]) -> Option<ScoringMode> {
        let win = wins.get(self.index)?;
        if matches!(replay_profile(win.deal), Some(Profile::Klondike(_))) {
            Some(win.score.map_or(ScoringMode::None, RecordedScore::mode))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_app::history::Attempt;

    fn win(variant: Variant, seed: u64) -> Win {
        Attempt::start(Deal {
            variant,
            shuffle_version: 1,
            seed,
        })
        .won(1)
    }

    #[test]
    fn row_select_cancel_and_confirm_do_not_mutate_results() {
        let wins = [
            win(Variant::GolfNonWrapping, 0),
            win(Variant::SpiderOne, 28),
        ];
        let snapshot = wins;
        let mut selected = Selection::default();
        selected.select(row_at(&wins, row(1).center()).unwrap());
        assert_eq!(selected.request(&wins), None);
        assert!(selected.cancel());
        assert_eq!(selected.request(&wins), None);
        assert_eq!(selected.request(&wins), Some((Profile::SpiderOne, 28)));
        selected.step(wins.len(), true);
        assert_eq!(selected.index(), 0);
        assert_eq!(selected.request(&wins), None);
        selected.step(wins.len(), true);
        assert!(!selected.armed());
        assert_eq!(wins, snapshot);
        assert!(row_at(&wins, BUTTON.center()).is_none());
    }

    #[test]
    fn vegas_replay_keeps_scoring_mode_for_this_win() {
        let vegas = Win {
            score: Some(RecordedScore::Vegas(208)),
            ..win(Variant::KlondikeDrawThree, 5)
        };
        let old = win(Variant::KlondikeDrawThree, 5);
        let mut selected = Selection::default();
        assert_eq!(selected.request(&[vegas]), None);
        // Same seed/profile but not the same attempt, so it may not confirm.
        assert_eq!(selected.request(&[old]), None);
        let replay = Some((Profile::Klondike(DrawProfile::Three), 5));
        assert_eq!(selected.request(&[old]), replay);
        assert_eq!(selected.replay_scoring(&[old]), Some(ScoringMode::None));
        assert_eq!(selected.request(&[vegas]), None);
        assert_eq!(selected.request(&[vegas]), replay);
        assert_eq!(selected.replay_scoring(&[vegas]), Some(ScoringMode::Vegas));
    }

    #[test]
    fn unknown_shuffle_version_cannot_start_a_different_deal() {
        let mut win = win(Variant::GolfNonWrapping, 0);
        win.deal.shuffle_version += 1;
        let mut selected = Selection::default();
        assert_eq!(selected.request(&[win]), None);
        assert!(!selected.armed());
        assert_eq!(selected.request(&[]), None);
    }
}

pub const PAGE: usize = 8;
impl Selection {
    pub fn start(&self) -> usize {
        self.index / PAGE * PAGE
    }
    pub fn page(&mut self, len: usize, forward: bool) {
        self.select(if forward {
            (self.index + PAGE).min(len.saturating_sub(1))
        } else {
            self.index.saturating_sub(PAGE)
        });
    }
}

#[test]
fn page_navigation_reaches_every_win() {
    let mut selection = Selection::default();
    selection.page(19, true);
    assert_eq!(selection.start(), 8);
    selection.page(19, true);
    selection.page(19, true);
    assert_eq!(selection.index(), 18);
    selection.page(19, false);
    assert_eq!(selection.start(), 8);
}
