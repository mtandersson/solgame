//! Read-only appearance for the stock slot, not a legality or outcome decision.

use solgame_core::engine::{Action, Game as _, IllegalMove, RuleGame, ZoneRole};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StockDisplay {
    /// There are physical cards here. Preserve the existing card back.
    Cards,
    /// The cards are still there, but the next row is blocked by the position.
    Blocked(&'static str),
    Ready(&'static str),
    Waiting(&'static str),
    Exhausted(&'static str),
    /// An empty supply pile, replenished/used only by automatic game rules.
    PassiveEmpty,
}

impl StockDisplay {
    /// Discoverability while the card back hides the label inside the slot.
    pub fn shows_fill_shortcut(game: &RuleGame) -> bool {
        game.spec().compaction.is_some()
            && matches!(Self::for_game(game), Some(Self::Cards | Self::Ready(_)))
    }

    pub fn for_game(game: &RuleGame) -> Option<Self> {
        let spec = game.spec();
        let stock = spec.first_of(ZoneRole::Stock)?;
        if !game.zone(stock).is_empty() {
            return Some(if spec.deal_row.is_some() {
                match game.check(Action::DealRow) {
                    Err(IllegalMove::BlockedByEmptyZone) => Self::Blocked("Fill empty piles"),
                    Err(IllegalMove::DoesNotFit) => Self::Blocked("Make room"),
                    Err(IllegalMove::Empty | IllegalMove::CountOutOfRange) => {
                        Self::Blocked("No row")
                    }
                    _ => Self::Cards,
                }
            } else {
                Self::Cards
            });
        }
        if spec.has_manual_redeal() {
            // Some profiles gate a redeal on playable cards even when the
            // budget hasn't run out. Test the finite budget independently.
            if spec
                .manual_redeal_limit()
                .is_some_and(|limit| game.redeals_used() >= limit)
            {
                return Some(Self::Exhausted("No redeals"));
            }
            return Some(match game.check(Action::Redeal) {
                Ok(()) => Self::Ready("Redeal (D)"),
                Err(IllegalMove::GameOver) => Self::Waiting("No redeal"),
                Err(_) if spec.has_unlimited_redeal() => Self::Waiting("No change"),
                Err(_) => Self::Waiting("Play cards"),
            });
        }
        if spec.compaction.is_some() {
            // Monte Carlo may still compact its grid after the last stock card.
            return Some(if game.can_apply(Action::Fill) {
                Self::Ready("Fill (D)")
            } else {
                Self::Waiting("No fill")
            });
        }
        if spec.deal_row.is_some() {
            return Some(Self::Exhausted("No deals"));
        }
        if spec.stock.is_some() {
            return Some(match game.check(Action::Draw) {
                Ok(()) => Self::Ready("Recycle"),
                Err(_)
                    if matches!(
                        spec.id.as_str(),
                        solgame_core::engine::klondike::VEGAS_DRAW1
                            | solgame_core::engine::klondike::VEGAS_DRAW3
                    ) =>
                {
                    Self::Exhausted("No passes")
                }
                Err(_) => Self::Exhausted("Empty"),
            });
        }
        Some(Self::PassiveEmpty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::{
        freecell::FREECELL,
        golf::GOLF_NON_WRAPPING,
        klondike::{KLONDIKE_DRAW3, VEGAS_DRAW1},
        pyramid::PYRAMID,
        registry,
        spider::{SPIDERETTE, SPIDER_1SUIT},
        trusty_twelve::TRUSTY_TWELVE,
    };

    fn started(id: &str) -> RuleGame {
        if id == VEGAS_DRAW1 {
            // Vegas is a native scoring mode, not a catalog registry entry.
            return crate::klondike_game::KlondikeGame::vegas(5, solgame_core::DrawProfile::One)
                .rules()
                .clone();
        }
        registry::lookup_str(id).unwrap().start(5).unwrap()
    }

    fn stock(game: &RuleGame) -> solgame_core::engine::ZoneId {
        game.spec().first_of(ZoneRole::Stock).unwrap()
    }

    #[test]
    fn stock_display_preserves_stockless_and_passive_piles() {
        assert_eq!(StockDisplay::for_game(&started(FREECELL)), None);
        let game = started(TRUSTY_TWELVE);
        assert!(!game.spec().has_manual_stock());
        assert_eq!(StockDisplay::for_game(&game), Some(StockDisplay::Cards));
    }

    #[test]
    fn stock_display_keeps_recycling_and_exposes_one_pass_exhaustion() {
        for (id, count, label) in [
            (KLONDIKE_DRAW3, 8, StockDisplay::Ready("Recycle")),
            (VEGAS_DRAW1, 24, StockDisplay::Exhausted("No passes")),
            (GOLF_NON_WRAPPING, 16, StockDisplay::Exhausted("Empty")),
            (PYRAMID, 24, StockDisplay::Exhausted("Empty")),
        ] {
            let mut game = started(id);
            assert_eq!(StockDisplay::for_game(&game), Some(StockDisplay::Cards));
            for _ in 0..count {
                game.apply(Action::Draw).unwrap();
            }
            assert!(game.zone(stock(&game)).is_empty(), "{id}");
            assert_eq!(StockDisplay::for_game(&game), Some(label), "{id}");
            assert!(game.undo());
            assert_eq!(StockDisplay::for_game(&game), Some(StockDisplay::Cards));
        }
    }

    #[test]
    fn stock_display_keeps_the_blocked_spiderette_stock_visible() {
        let mut game = started(SPIDERETTE);
        let columns = game.spec().zones_of(ZoneRole::Tableau);
        let stock = stock(&game);
        let count = game.zone(stock).len();
        let mv = |from: usize, to: usize| Action::Move {
            from: columns[from],
            to: columns[to],
            count: 1,
        };
        assert_eq!(StockDisplay::for_game(&game), Some(StockDisplay::Cards));
        game.apply(mv(0, 4)).unwrap();
        assert!(game.zone(columns[0]).is_empty());
        assert_eq!(
            game.check(Action::DealRow),
            Err(IllegalMove::BlockedByEmptyZone)
        );
        assert_eq!(game.zone(stock).len(), count);
        assert_eq!(
            StockDisplay::for_game(&game),
            Some(StockDisplay::Blocked("Fill empty piles"))
        );
        assert!(game.undo());
        assert_eq!(StockDisplay::for_game(&game), Some(StockDisplay::Cards));
        assert!(game.redo());
        assert_eq!(
            StockDisplay::for_game(&game),
            Some(StockDisplay::Blocked("Fill empty piles"))
        );
        game.apply(mv(4, 0)).unwrap();
        assert!(game.can_apply(Action::DealRow));
        assert_eq!(StockDisplay::for_game(&game), Some(StockDisplay::Cards));
    }

    #[test]
    fn stock_display_shows_spider_rows_until_the_last_deal() {
        let mut game = started(SPIDER_1SUIT);
        for _ in 0..5 {
            assert_eq!(StockDisplay::for_game(&game), Some(StockDisplay::Cards));
            game.apply(Action::DealRow).unwrap();
        }
        assert_eq!(
            StockDisplay::for_game(&game),
            Some(StockDisplay::Exhausted("No deals"))
        );
        assert!(game.undo());
        assert_eq!(StockDisplay::for_game(&game), Some(StockDisplay::Cards));
        assert!(game.redo());
        assert_eq!(
            StockDisplay::for_game(&game),
            Some(StockDisplay::Exhausted("No deals"))
        );
    }
}
