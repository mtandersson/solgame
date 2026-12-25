//! Read-only appearance for the stock slot, not a legality or outcome decision.

use crate::announcer::rank_name;
use solgame_core::engine::{Action, Course, Game as _, IllegalMove, RuleGame, ZoneRole};
use solgame_core::Rank;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StockDisplay {
    /// There are physical cards here. Preserve the existing card back.
    Cards,
    /// The cards are still there, with a note: why the next row is blocked, or
    /// that a press gathers all cards for a redeal.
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
        game.spec().has_manual_fill()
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
                    // All rows of this round are dealt.
                    Err(IllegalMove::NoRedeals) if game.can_apply(Action::Redeal) => {
                        Self::Blocked("Shuffle (D)")
                    }
                    Err(IllegalMove::NoRedeals) => Self::Blocked("No redeals"),
                    _ => Self::Cards,
                }
            } else if spec.rotations.is_some() {
                match game.check(Action::Redeal) {
                    Ok(()) => Self::Blocked("Turn (D)"),
                    Err(_) => Self::Blocked("No turns"),
                }
            } else if spec.stock.is_some() && game.can_apply(Action::Draw) {
                Self::Cards
            } else if spec.gather.as_ref().is_some_and(|rule| rule.with_stock) {
                match game.check(Action::Redeal) {
                    Ok(()) => Self::Blocked("Redeal (D)"),
                    Err(_) => Self::Blocked("No redeals"),
                }
            } else if spec.course == Some(Course::OpensWastes) {
                Self::Blocked("Fills gaps")
            } else if matches!(
                spec.course,
                Some(Course::ForcedCard | Course::Twenties | Course::StepsUp)
            ) && game.check(Action::Draw) == Err(IllegalMove::DoesNotFit)
            {
                Self::Blocked("Play card")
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
                return Some(Self::Exhausted(if spec.rotations.is_some() {
                    "No turns"
                } else {
                    "No redeals"
                }));
            }
            if spec.rotations.is_some() {
                return Some(if game.can_apply(Action::Redeal) {
                    Self::Ready("Turn (D)")
                } else {
                    Self::Waiting("No turn")
                });
            }
            return Some(match game.check(Action::Redeal) {
                Ok(()) => Self::Ready("Redeal (D)"),
                Err(IllegalMove::GameOver) => Self::Waiting("No redeal"),
                Err(_) if spec.has_unlimited_redeal() => Self::Waiting("No change"),
                Err(_) => Self::Waiting("Play cards"),
            });
        }
        if spec.has_manual_fill() {
            // Monte Carlo may still compact its grid after the last stock card.
            return Some(if game.can_apply(Action::Fill) {
                Self::Ready("Fill (D)")
            } else {
                Self::Waiting("No fill")
            });
        }
        if let Some(row) = spec.deal_row {
            return Some(if game.turns_wastes_next() {
                match game.check(Action::DealRow) {
                    Ok(()) => Self::Ready("Recycle"),
                    Err(_) => Self::Waiting("Make room"),
                }
            } else if game.redeals_used() < row.redeals {
                Self::Waiting("Empty")
            } else {
                Self::Exhausted("No deals")
            });
        }
        if spec.stock.is_some() {
            return Some(match game.check(Action::Draw) {
                Ok(()) if game.open_card().is_some() => Self::Ready("Put aside"),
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
                Err(_) if spec.course == Some(Course::Calls) && !game.is_won() => {
                    Self::Exhausted("No hits")
                }
                Err(_) => Self::Exhausted("Empty"),
            });
        }
        Some(Self::PassiveEmpty)
    }
}

/// Finite supply information, separate from whether the next action is legal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StockAmounts {
    pub current: Option<StockAmount>,
    pub recycles: Option<StockAmount>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StockAmount {
    Cards(usize),
    Draws(usize),
    DrawsThisPass(usize),
    Rows(usize),
    Rounds(usize),
    Redeals(usize),
    Turns(usize),
    Recycles(usize),
    /// Drawn cards that still have to go to the piles.
    ToPlace(usize),
    /// The pack whose cards can all be played.
    Open(Rank),
    /// The rank called for the turned card.
    Called(Rank),
}

impl StockAmount {
    pub const fn count(self) -> usize {
        match self {
            Self::Cards(n)
            | Self::Draws(n)
            | Self::DrawsThisPass(n)
            | Self::Rows(n)
            | Self::Rounds(n)
            | Self::Redeals(n)
            | Self::Turns(n)
            | Self::Recycles(n)
            | Self::ToPlace(n) => n,
            Self::Called(rank) | Self::Open(rank) => rank.value() as usize,
        }
    }

    pub fn caption(self) -> String {
        if let Self::Called(rank) = self {
            return format!("Call: {}", rank_name(rank));
        }
        if let Self::Open(rank) = self {
            return format!("Open: {}", rank_name(rank));
        }
        let n = self.count();
        let (singular, end) = match self {
            Self::Cards(_) => ("card", " left"),
            Self::Draws(_) => ("draw", " left"),
            Self::DrawsThisPass(_) => ("draw", " this pass"),
            Self::Rows(_) => ("row", " left"),
            Self::Rounds(_) => ("round", " left"),
            Self::Redeals(_) => ("redeal", " left"),
            Self::Turns(_) => ("turn", " left"),
            Self::Recycles(_) => ("recycle", " left"),
            Self::ToPlace(_) => return format!("{n} to place"),
            Self::Called(_) | Self::Open(_) => unreachable!("has its own text"),
        };
        let plural = if n == 1 { "" } else { "s" };
        format!("{n} {singular}{plural}{end}")
    }
}

impl StockAmounts {
    pub fn for_game(game: &RuleGame) -> Self {
        let spec = game.spec();
        let Some(stock) = spec.first_of(ZoneRole::Stock) else {
            return Self::default();
        };
        if spec.hands.is_some() {
            return Self {
                current: game.rounds_left().map(StockAmount::Rounds),
                recycles: None,
            };
        }
        let cards = game.zone(stock).len();
        if spec.open_pack_row() {
            let packs = spec.zones_of(ZoneRole::Tableau);
            let open = packs
                .iter()
                .position(|&pack| game.open_pack() == Some(pack));
            return Self {
                current: Some(StockAmount::Cards(cards)),
                recycles: open.map(|at| StockAmount::Open(Rank::ALL[at])),
            };
        }
        if let Some(rank) = game.called_rank() {
            return Self {
                current: Some(StockAmount::Called(rank)),
                recycles: None,
            };
        }
        if let Some(left) = game.still_to_place() {
            return Self {
                current: Some(StockAmount::Cards(cards)),
                recycles: Some(StockAmount::ToPlace(left.into())),
            };
        }
        if let Some(left) = game.draws_left() {
            if let Some(row) = spec.deal_row {
                let rows = cards.div_ceil(spec.zones_of(row.to).len());
                let limit = spec.manual_redeal_limit();
                let redeals = limit.map(|limit| limit.saturating_sub(game.redeals_used()));
                return Self {
                    current: Some(StockAmount::Rows(rows.min(left.into()))),
                    recycles: redeals.map(|left| StockAmount::Redeals(left.into())),
                };
            }
            return Self {
                current: Some(StockAmount::Draws(cards.min(left.into()))),
                recycles: None,
            };
        }
        let used = game.redeals_used();
        // While there are rows to deal, they come before a redeal.
        let rows_first = spec.deal_row.is_some() && cards > 0;
        if let Some(limit) = spec.manual_redeal_limit().filter(|_| !rows_first) {
            let left = usize::from(limit.saturating_sub(used));
            return Self {
                current: Some(if spec.rotations.is_some() {
                    StockAmount::Turns(left)
                } else {
                    StockAmount::Redeals(left)
                }),
                recycles: None,
            };
        }
        if let Some(row) = spec.deal_row {
            let width = spec.zones.iter().filter(|z| z.role == row.to).count();
            if width == 0 {
                return Self::default();
            }
            let width = width * usize::from(row.per_pile);
            let recycles = (row.redeals > 0)
                .then(|| StockAmount::Recycles(usize::from(row.redeals.saturating_sub(used))));
            use solgame_core::engine::DealRowWidth;
            // What was set aside comes back one card at a time.
            if spec.course == Some(Course::SetsAside) && used > 0 {
                return Self {
                    current: Some(StockAmount::Cards(cards)),
                    recycles,
                };
            }
            let extra = match row.width {
                DealRowWidth::Full => false,
                DealRowWidth::OccupiedOnly
                | DealRowWidth::FirstOnly
                | DealRowWidth::OneFewerEachPass
                | DealRowWidth::LastRowTo(_)
                | DealRowWidth::DropsOnto(_)
                | DealRowWidth::RankSentHome(_)
                | DealRowWidth::NextAtRank(_)
                | DealRowWidth::UnderItsRank
                | DealRowWidth::EmptyFirst
                | DealRowWidth::GapsThenRow(_)
                | DealRowWidth::BetweenReserves
                | DealRowWidth::SkipKingRuns(_) => {
                    return Self {
                        current: Some(StockAmount::Cards(cards)),
                        recycles,
                    };
                }
                DealRowWidth::AllowFinalPartial | DealRowWidth::LastOneOpen => {
                    !cards.is_multiple_of(width)
                }
                DealRowWidth::DivertFinalPartial { to } => {
                    let remainder = cards % width;
                    remainder != 0
                        && remainder == spec.zones.iter().filter(|z| z.role == to).count()
                }
            };
            return Self {
                current: Some(StockAmount::Rows(cards / width + usize::from(extra))),
                recycles,
            };
        }
        if spec.has_manual_fill() {
            return Self::default();
        }
        if spec.stock.is_some() {
            if let Some(limit) = game.redeal_limit() {
                let draw = usize::from(game.cards_per_draw());
                if draw == 0 {
                    return Self::default();
                }
                let remaining = cards.div_ceil(draw);
                return Self {
                    current: Some(match (limit, draw) {
                        (0, 1) => StockAmount::Cards(cards),
                        (0, _) => StockAmount::Draws(remaining),
                        _ => StockAmount::DrawsThisPass(remaining),
                    }),
                    recycles: (limit > 0)
                        .then(|| StockAmount::Recycles(usize::from(limit.saturating_sub(used)))),
                };
            }
        }
        // Neither the number of ordered-fan redeals nor the number of
        // variable-size fills in a supply pile can be known in advance.
        Self::default()
    }

    /// The badge shows useful remaining supply, not a clickable suggestion.
    pub fn captions(self) -> impl DoubleEndedIterator<Item = String> {
        [
            self.current.filter(|amount| amount.count() > 0),
            self.recycles,
        ]
        .into_iter()
        .flatten()
        .map(StockAmount::caption)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::{
        five_piles::FIVE_PILES,
        freecell::FREECELL,
        golf::GOLF_NON_WRAPPING,
        klondike::{EASTHAVEN, KLONDIKE_DRAW3, VEGAS_DRAW1},
        pyramid::PYRAMID,
        registry,
        spider::{SPIDERETTE, SPIDER_1SUIT},
        trusty_twelve::TRUSTY_TWELVE,
    };

    fn started(id: &str) -> RuleGame {
        if id == VEGAS_DRAW1 {
            // Vegas is a native scoring mode, not a catalog registry entry.
            return solgame_core::engine::RuleGame::new(
                solgame_core::engine::klondike::vegas(solgame_core::DrawProfile::One),
                5,
            )
            .unwrap();
        }
        registry::lookup_str(id).unwrap().start(5).unwrap()
    }

    fn stock(game: &RuleGame) -> solgame_core::engine::ZoneId {
        game.spec().first_of(ZoneRole::Stock).unwrap()
    }

    #[test]
    fn stock_amounts_do_not_invent_budgets_for_unlimited_or_variable_stock() {
        use solgame_core::engine::{fan::CRUEL, monte_carlo::MONTE_CARLO};
        for id in [FREECELL, KLONDIKE_DRAW3, CRUEL, MONTE_CARLO, TRUSTY_TWELVE] {
            assert_eq!(
                StockAmounts::for_game(&started(id)),
                StockAmounts::default(),
                "{id}"
            );
        }
    }

    #[test]
    fn stock_amounts_separate_current_vegas_draws_and_future_recycles() {
        let start = solgame_core::engine::RuleGame::new(
            solgame_core::engine::klondike::vegas(solgame_core::DrawProfile::Three),
            5,
        )
        .unwrap();
        let mut game = start.clone();
        let counts = |game: &RuleGame, draws, recycles| {
            assert_eq!(
                StockAmounts::for_game(game),
                StockAmounts {
                    current: Some(StockAmount::DrawsThisPass(draws)),
                    recycles: Some(StockAmount::Recycles(recycles)),
                },
            );
        };
        counts(&game, 8, 2);
        for draws in (0..8).rev() {
            game.apply(Action::Draw).unwrap();
            counts(&game, draws, 2);
        }
        assert_eq!(
            StockDisplay::for_game(&game),
            Some(StockDisplay::Ready("Recycle"))
        );
        game.apply(Action::Draw).unwrap();
        counts(&game, 8, 1);
        assert!(game.undo());
        counts(&game, 0, 2);
        assert!(game.redo());
        counts(&game, 8, 1);
        for _ in 0..9 {
            game.apply(Action::Draw).unwrap();
        }
        counts(&game, 8, 0);
        assert_eq!(
            StockAmounts::for_game(&game).captions().collect::<Vec<_>>(),
            ["8 draws this pass", "0 recycles left"]
        );

        for (id, draws) in [(VEGAS_DRAW1, 24), (GOLF_NON_WRAPPING, 16), (PYRAMID, 24)] {
            let mut once = started(id);
            let one_pass = |n| StockAmounts {
                current: Some(StockAmount::Cards(n)),
                recycles: None,
            };
            assert_eq!(StockAmounts::for_game(&once), one_pass(draws));
            once.apply(Action::Draw).unwrap();
            assert_eq!(StockAmounts::for_game(&once), one_pass(draws - 1));
        }
    }

    #[test]
    fn single_pass_multiple_cards_per_action_still_counts_draws() {
        let mut game = started(solgame_core::engine::forty_thieves::CROWN_RELAY);
        let n = game.zone(stock(&game)).len().div_ceil(3);
        let expected = |n| StockAmounts {
            current: Some(StockAmount::Draws(n)),
            recycles: None,
        };
        assert_eq!(StockAmounts::for_game(&game), expected(n));
        game.apply(Action::Draw).unwrap();
        assert_eq!(StockAmounts::for_game(&game), expected(n - 1));
    }

    #[test]
    fn variable_width_stock_shows_cards_not_a_fixed_row_count() {
        let mut game = started("grounds-for-a-divorce");
        assert_eq!(
            StockAmounts::for_game(&game).current,
            Some(StockAmount::Cards(54))
        );
        game.apply(Action::DealRow).unwrap();
        assert_eq!(
            StockAmounts::for_game(&game).current,
            Some(StockAmount::Cards(44))
        );
    }

    #[test]
    fn cards_that_were_set_aside_are_counted_one_by_one() {
        let mut game = started("double-fives");
        let opening = game.spec().zones_of(ZoneRole::Tableau)[0];
        let to = game.spec().zones_of(ZoneRole::Foundation);
        let home = to.into_iter().find(|&to| {
            let action = Action::Move {
                from: opening,
                count: 1,
                to,
            };
            game.apply(action).is_ok()
        });
        assert!(home.is_some());
        let rows = StockAmounts::for_game(&game).current;
        assert_eq!(rows, Some(StockAmount::Rows(11)));
        while game.redeals_used() == 0 {
            game.apply(Action::DealRow).unwrap();
        }
        for left in [52, 51] {
            let cards = StockAmounts::for_game(&game).current;
            assert_eq!(cards, Some(StockAmount::Cards(left)));
            game.apply(Action::DealRow).unwrap();
        }
    }

    #[test]
    fn stock_amounts_use_complete_rows_and_configured_partial_deals() {
        for (id, rows, last_width) in [
            (SPIDER_1SUIT, 5, 10),
            (SPIDERETTE, 4, 3),
            (EASTHAVEN, 5, 3),
            (FIVE_PILES, 10, 2),
        ] {
            let mut game = started(id);
            let stock = stock(&game);
            for remaining in (1..=rows).rev() {
                assert_eq!(
                    StockAmounts::for_game(&game).current,
                    Some(StockAmount::Rows(remaining)),
                    "{id}"
                );
                if remaining == 1 {
                    assert_eq!(game.zone(stock).len(), last_width, "{id}");
                }
                game.apply(Action::DealRow).unwrap();
            }
            assert_eq!(
                StockAmounts::for_game(&game).current,
                Some(StockAmount::Rows(0))
            );
            assert_eq!(
                StockDisplay::for_game(&game),
                Some(StockDisplay::Exhausted("No deals"))
            );
        }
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
        let amounts = StockAmounts::for_game(&game);
        assert_eq!(amounts.current, Some(StockAmount::Rows(4)));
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
        assert_eq!(StockAmounts::for_game(&game), amounts);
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
        assert_eq!(StockAmounts::for_game(&game), amounts);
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

    #[test]
    fn several_wastes_offer_a_recycle_while_one_is_left() {
        let mut game = started("apophis");
        for left in [2, 1, 0] {
            assert_eq!(
                StockAmounts::for_game(&game),
                StockAmounts {
                    current: Some(StockAmount::Rows(8)),
                    recycles: Some(StockAmount::Recycles(left)),
                }
            );
            for _ in 0..8 {
                assert_eq!(StockDisplay::for_game(&game), Some(StockDisplay::Cards));
                game.apply(Action::DealRow).unwrap();
            }
            let expected = match left {
                0 => StockDisplay::Exhausted("No deals"),
                _ => StockDisplay::Ready("Recycle"),
            };
            assert_eq!(StockDisplay::for_game(&game), Some(expected));
            if left > 0 {
                game.apply(Action::DealRow).unwrap();
            }
        }
    }

    #[test]
    fn games_with_turns_of_their_own_say_what_the_stock_does_next() {
        let label = |game: &RuleGame| StockDisplay::for_game(game).unwrap();
        let mut game = started("knockout");
        for rows in (1..=4).rev() {
            let amounts = StockAmounts {
                current: Some(StockAmount::Rows(rows)),
                recycles: Some(StockAmount::Redeals(2)),
            };
            assert_eq!(StockAmounts::for_game(&game), amounts);
            assert_eq!(label(&game), StockDisplay::Cards);
            game.apply(Action::DealRow).unwrap();
        }
        assert_eq!(label(&game), StockDisplay::Blocked("Shuffle (D)"));

        let mut game = started("hit-or-miss");
        game.apply(Action::Draw).unwrap();
        game.apply(Action::Draw).unwrap();
        let captions: Vec<_> = StockAmounts::for_game(&game).captions().collect();
        assert_eq!(captions, ["Call: Two"]);

        let mut game = started("the-bogey");
        assert_eq!(label(&game), StockDisplay::Cards);
        game.apply(Action::Draw).unwrap();
        assert_eq!(label(&game), StockDisplay::Blocked("Play card"));

        let mut game = started("sly-fox");
        game.apply(Action::Draw).unwrap();
        assert_eq!(label(&game), StockDisplay::Blocked("Play card"));
        let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
        let actions = game.legal_actions().into_iter();
        let mut places = actions.filter(|action| match action {
            Action::Move { from, to, .. } => {
                *from == waste && game.spec().zones[to.index()].role == ZoneRole::Tableau
            }
            _ => false,
        });
        game.apply(places.next().unwrap()).unwrap();
        let captions: Vec<_> = StockAmounts::for_game(&game).captions().collect();
        assert_eq!(captions[1], "19 to place");

        let game = started("valentine");
        assert_eq!(label(&game), StockDisplay::Blocked("Redeal (D)"));

        let mut game = started("rosamunds-bower");
        game.apply(Action::DealRow).unwrap();
        assert_eq!(label(&game), StockDisplay::Blocked("Make room"));
    }
}
