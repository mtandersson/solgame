//! One recipe for the Golf relatives: cards leave the table for piles that take
//! the next rank up or down, whatever the suits.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;

use ZoneRole::{Foundation, Stock, Tableau, Waste};

pub(super) enum Target {
    /// One pile that also takes the cards of the stock, one at a time.
    Waste,
    /// This many piles with no stock, each open to any first card.
    Piles(u8),
    /// As many piles as columns. Pile and column get a card each, and the stock
    /// deals a row to the columns.
    Rows,
}

pub(super) struct Table {
    pub(super) decks: u8,
    pub(super) columns: u8,
    pub(super) height: u8,
    pub(super) target: Target,
    /// Whether King and Ace are neighbours.
    pub(super) wraps: bool,
}

impl Table {
    pub(super) fn build(self, identity: BuiltinIdentity) -> Arc<GameSpec> {
        finish(self.spec(identity))
    }

    pub(super) fn spec(self, identity: BuiltinIdentity) -> GameSpec {
        let (role, homes) = match self.target {
            Target::Waste => (Waste, 1),
            Target::Piles(count) => (Foundation, count),
            Target::Rows => (Foundation, self.columns),
        };
        let stock = !matches!(self.target, Target::Piles(_));
        let mut zones = Vec::new();
        if stock {
            zones.push(ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)));
        }
        zones.extend((0..homes).map(|i| {
            let name = match homes {
                1 => "waste".into(),
                _ => format!("foundation{}", i + 1),
            };
            let left = 2 * u8::from(stock);
            ZoneSpec::new(name, role, Layout::Pile, (left + i, 0))
        }));
        // Columns stand under the piles they feed.
        let left = if matches!(self.target, Target::Rows) {
            2
        } else {
            homes.saturating_sub(self.columns) / 2
        };
        zones.extend((0..self.columns).map(|i| {
            ZoneSpec::new(
                format!("tableau{}", i + 1),
                Tableau,
                Layout::FanDown,
                (left + i, 1),
            )
        }));
        let mut deal = vec![DealStep::Heights {
            role: Tableau,
            heights: vec![self.height; self.columns.into()],
            face_up_tail: self.height,
        }];
        if stock {
            deal.push(DealStep::OneEach {
                role,
                face_up: true,
            });
            deal.push(DealStep::Rest {
                role: Stock,
                face_up: false,
            });
        }
        let any = Link {
            rank: RankStep::Any,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        };
        GameSpec {
            id: GameId::new(identity.key),
            title: identity.title.into(),
            rules_revision: 1,
            shuffle_revision: 1,
            decks: self.decks,
            run_suits: None,
            zones,
            deal,
            rules: vec![MoveRule {
                from: Tableau,
                to: role,
                max_run: MaxRun::One,
                run: any,
                onto: Link {
                    rank: if self.wraps {
                        RankStep::AdjacentWrap
                    } else {
                        RankStep::Adjacent
                    },
                    ..any
                },
                empty: if stock {
                    EmptyAccepts::None
                } else {
                    EmptyAccepts::Any
                },
            }],
            stock: matches!(self.target, Target::Waste).then_some(StockPolicy {
                draw: 1,
                redeals: Redeals::Limited(0),
            }),
            deal_row: matches!(self.target, Target::Rows).then_some(DealRowRule {
                to: Tableau,
                require_no_empty: false,
                width: DealRowWidth::AllowFinalPartial,
                per_pile: 1,
                redeals: 0,
            }),
            collect: None,
            pair: None,
            compaction: None,
            refill: None,
            reach: None,
            clock: None,
            gather: None,
            rotations: None,
            jokers: 0,
            left_out: Vec::new(),
            raise_buried: false,
            home_order: None,
            flip_exposed: false,
            win: if role == Waste {
                WinRule::ZonesEmpty(Tableau)
            } else {
                WinRule::AllCardsIn(Foundation)
            },
        }
    }
}

pub(super) fn finish(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in Golf rules are valid");
    Arc::new(spec)
}
