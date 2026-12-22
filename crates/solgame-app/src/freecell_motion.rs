use crate::board::BoardLayout;
use crate::generic_board::GenericBoard;
use macroquad::prelude::Rect;
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneId, ZoneRole};
use solgame_core::Card;

/// Visual scratch positions only: the real game commits the whole run at once.
pub struct Supermove {
    steps: Vec<Step>,
    elapsed: f32,
    segment: f32,
}

struct Step {
    board: RuleGame,
    from: ZoneId,
    to: ZoneId,
    card: Card,
}

pub struct Frame<'a> {
    pub before: &'a RuleGame,
    pub after: &'a RuleGame,
    pub from: ZoneId,
    pub to: ZoneId,
    pub card: Card,
    pub phase: f32,
}

impl Supermove {
    const MAX_STEPS: usize = 15;

    pub(crate) fn plan(rules: &RuleGame, action: Action, scale: f32) -> Option<Self> {
        let Action::Move { from, count, to } = action else {
            return None;
        };
        if count <= 1 || scale <= 0. {
            return None;
        }
        rules.check(action).ok()?;
        let spec = rules.spec();
        let columns = spec.zones_of(ZoneRole::Tableau);
        if !columns.contains(&from) || !columns.contains(&to) {
            return None;
        }
        let cells: Vec<_> = spec
            .zones_of(ZoneRole::Cell)
            .into_iter()
            .filter(|&z| rules.zone(z).is_empty())
            .collect();
        let spare: Vec<_> = columns
            .into_iter()
            .filter(|&z| z != from && z != to && rules.zone(z).is_empty())
            .collect();
        let mut planner = Planner {
            board: rules.clone(),
            steps: Vec::new(),
        };
        planner.transfer(from, to, usize::from(count), &cells, &spare)?;
        let duration = (0.100 * planner.steps.len() as f32).min(0.65) * scale;
        let duration = duration.min(0.90);
        Some(Self {
            segment: duration / planner.steps.len() as f32,
            steps: planner.steps,
            elapsed: 0.,
        })
    }

    /// The position of the final temporary move must match the one real move,
    /// down to card identities and visibility. Histories deliberately differ.
    pub(crate) fn matches(&self, settled: &RuleGame) -> bool {
        let Some(last) = self.steps.last() else {
            return false;
        };
        let mut expected = last.board.clone();
        expected
            .apply(Action::Move {
                from: last.from,
                count: 1,
                to: last.to,
            })
            .is_ok()
            && (0..settled.spec().zones.len()).all(|i| {
                u16::try_from(i).is_ok_and(|i| expected.zone(ZoneId(i)) == settled.zone(ZoneId(i)))
            })
    }

    pub(crate) fn advance(&mut self, dt: f32) -> bool {
        if dt.is_finite() {
            self.elapsed += dt.max(0.);
        }
        self.elapsed < self.steps.len() as f32 * self.segment
    }

    pub(crate) fn frame<'a>(&'a self, settled: &'a RuleGame) -> Option<Frame<'a>> {
        let index = (self.elapsed / self.segment) as usize;
        let step = self.steps.get(index)?;
        Some(Frame {
            before: &step.board,
            after: self.steps.get(index + 1).map_or(settled, |s| &s.board),
            from: step.from,
            to: step.to,
            card: step.card,
            phase: (self.elapsed / self.segment - index as f32).clamp(0., 1.),
        })
    }
}

struct Planner {
    board: RuleGame,
    steps: Vec<Step>,
}

impl Planner {
    fn single(&mut self, from: ZoneId, to: ZoneId) -> Option<()> {
        if self.steps.len() >= Supermove::MAX_STEPS {
            return None;
        }
        let card = self.board.zone(from).last()?.card;
        let before = self.board.clone();
        self.board.apply(Action::Move { from, count: 1, to }).ok()?;
        self.steps.push(Step {
            board: before,
            from,
            to,
            card,
        });
        Some(())
    }

    fn transfer(
        &mut self,
        from: ZoneId,
        to: ZoneId,
        count: usize,
        cells: &[ZoneId],
        spare_columns: &[ZoneId],
    ) -> Option<()> {
        if count <= cells.len() + 1 {
            let used = &cells[..count - 1];
            for &cell in used {
                self.single(from, cell)?;
            }
            self.single(from, to)?;
            for &cell in used.iter().rev() {
                self.single(cell, to)?;
            }
        } else {
            let (&temp, rest) = spare_columns.split_first()?;
            let subcapacity = (cells.len() + 1) << rest.len();
            if count <= subcapacity {
                return self.transfer(from, to, count, cells, rest);
            }
            let top = count - subcapacity;
            self.transfer(from, temp, top, cells, rest)?;
            self.transfer(from, to, subcapacity, cells, rest)?;
            self.transfer(temp, to, top, cells, rest)?;
        }
        Some(())
    }
}

impl Frame<'_> {
    /// Where the travelling card is, between the top of one pile and the other.
    pub fn rect(&self, layout: BoardLayout) -> Option<Rect> {
        let source = GenericBoard::new(self.before, layout);
        let target = GenericBoard::new(self.after, layout);
        let from = *source.card_rects(self.before, self.from).last()?;
        let to = *target.card_rects(self.after, self.to).last()?;
        let t = self.phase * self.phase * (3. - 2. * self.phase);
        Some(Rect::new(
            from.x + (to.x - from.x) * t,
            from.y + (to.y - from.y) * t,
            from.w + (to.w - from.w) * t,
            from.h + (to.h - from.h) * t,
        ))
    }
}
