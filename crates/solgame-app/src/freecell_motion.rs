use crate::board::BoardLayout;
use crate::generic_board::GenericBoard;
use crate::geometry::Rect;
use solgame_core::engine::{Action, Game as _, MaxRun, RuleGame, ZoneId, ZoneRole};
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
    /// The table before the first and after the last card moves.
    ends: [&'a RuleGame; 2],
    pub before: &'a RuleGame,
    pub after: &'a RuleGame,
    pub from: ZoneId,
    pub to: ZoneId,
    pub card: Card,
    pub phase: f32,
}

impl Supermove {
    /// Thirteen cards through the ten cells of a three-deck table, and more.
    const MAX_STEPS: usize = 40;
    /// Long transfers take longer, so that each card can still be followed.
    const SHORTEST_STEP: f32 = 0.045;
    const LONGEST: f32 = 1.8;

    pub(crate) fn plan(rules: &RuleGame, action: Action, scale: f32) -> Option<Self> {
        let (Action::Move { from, count, to } | Action::CompoundMove { from, count, to }) = action
        else {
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
        let rule = spec
            .rules
            .iter()
            .find(|rule| rule.from == ZoneRole::Tableau && rule.to == ZoneRole::Tableau)?;
        let mut planner = Planner {
            board: rules.clone(),
            steps: Vec::new(),
        };
        let (cells, spare) = match rule.max_run {
            MaxRun::OneWithEmptyBuffers | MaxRun::OneWithZoneBuffers => {
                for (from, _, to) in rules.compound_steps(from, count.into(), to)? {
                    planner.single(from, to)?;
                }
                return Some(planner.timed(scale));
            }
            MaxRun::FreeCells => (cells, spare),
            MaxRun::FreeCellsOnly => (cells, Vec::new()),
            // These runs are lifted as they are.
            _ => return None,
        };
        planner.transfer(from, to, usize::from(count), &cells, &spare)?;
        Some(planner.timed(scale))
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
            ends: [&self.steps[0].board, settled],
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
    fn timed(self, scale: f32) -> Supermove {
        let steps = self.steps.len() as f32;
        let duration = ((0.100 * steps).min(0.65) * scale).min(0.90);
        let duration =
            duration.max((Supermove::SHORTEST_STEP * steps * scale).min(Supermove::LONGEST));
        Supermove {
            segment: duration / steps,
            steps: self.steps,
            elapsed: 0.,
        }
    }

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
    /// The board of a step. The columns keep one spacing through all steps.
    pub fn board(&self, game: &RuleGame, layout: BoardLayout) -> GenericBoard {
        let mut board = GenericBoard::new(game, layout);
        board.share_steps(&self.ends);
        board
    }

    /// Where the travelling card is, between the top of one pile and the other.
    pub fn rect(&self, layout: BoardLayout) -> Option<Rect> {
        let source = self.board(self.before, layout);
        let target = self.board(self.after, layout);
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
