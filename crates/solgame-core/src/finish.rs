use super::{Destination, Game, Move, Source};

impl Game {
    /// Returns only a complete foundation-only finish, never a partial hint.
    /// No draw, recycle, hidden tableau reveal or tableau transfer is permitted.
    pub fn finish_plan(&self) -> Option<Vec<Move>> {
        if self.is_won()
            || self.stock_len() != 0
            || (0..Self::COLUMN_COUNT).any(|c| self.column(c).iter().any(|t| !t.face_up))
        {
            return None;
        }
        // Copy the position only: a long session's undo log is irrelevant.
        let mut sim = Self {
            seed: self.seed,
            draw_profile: self.draw_profile,
            layout: self.layout,
            board: self.board.clone(),
            history: crate::History::new(),
        };
        let mut plan = Vec::new();
        // Every transfer adds exactly one card to a foundation.
        for _ in 0..52 {
            let candidates = (0..Self::COLUMN_COUNT)
                .filter_map(|column| {
                    let pile = sim.column(column);
                    Some((
                        Source::Tableau {
                            column,
                            index: pile.len().checked_sub(1)?,
                        },
                        pile.last()?.card,
                    ))
                })
                .chain(sim.waste().last().map(|&card| (Source::Waste, card)));
            let mv = candidates
                .map(|(from, card)| Move::Transfer {
                    from,
                    to: Destination::Foundation(card.suit),
                })
                .find(|&mv| sim.can_apply(mv))?;
            sim.apply(mv).ok()?;
            sim.history.past.clear();
            plan.push(mv);
            if sim.is_won() {
                return Some(plan);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Card, Rank, Suit, TableauCard};

    fn almost() -> Game {
        let mut g = Game::new(1);
        g.board.stock.clear();
        g.board.tableau.iter_mut().for_each(Vec::clear);
        for suit in Suit::ALL {
            g.board.foundations[suit as usize] = Rank::ALL[..12]
                .iter()
                .map(|&rank| Card { suit, rank })
                .collect();
            let card = Card {
                suit,
                rank: Rank::King,
            };
            if suit == Suit::Hearts {
                g.board.waste.push(card);
            } else {
                g.board.tableau[suit as usize].push(TableauCard {
                    card,
                    face_up: true,
                });
            }
        }
        g
    }

    #[test]
    fn only_a_complete_replayable_plan_is_offered() {
        let mut g = almost();
        let initial = g.clone();
        let moves = g.finish_plan().unwrap();
        assert_eq!(moves.len(), 4);
        assert_eq!(g.finish_plan(), Some(moves.clone()));
        assert_eq!(initial, g);
        for (i, mv) in moves.into_iter().enumerate() {
            assert!(g.can_apply(mv));
            g.apply(mv).unwrap();
            assert_eq!(g.is_won(), i == 3);
        }
        assert_eq!(g.finish_plan(), None);
        while g.undo() {}
        assert_eq!(g, initial);
    }

    #[test]
    fn refuses_hidden_cards_and_stock_regardless_of_identity() {
        for suit in Suit::ALL {
            let mut g = almost();
            g.board.tableau[0][0] = TableauCard {
                card: Card {
                    suit,
                    rank: Rank::King,
                },
                face_up: false,
            };
            let before = g.clone();
            assert_eq!(g.finish_plan(), None);
            assert_eq!(g, before);
            g.board.tableau[0][0].face_up = true;
            g.board.stock.push(g.board.waste.pop().unwrap());
            assert_eq!(g.finish_plan(), None);
        }
    }

    #[test]
    fn discards_partial_progress_if_remaining_waste_is_blocked() {
        let mut g = almost();
        let queen = g.board.foundations[Suit::Hearts as usize].pop().unwrap();
        g.board.waste.insert(0, queen); // King covers the required queen.
        let before = g.clone();
        assert_eq!(g.finish_plan(), None);
        assert_eq!(g, before);
    }
}
