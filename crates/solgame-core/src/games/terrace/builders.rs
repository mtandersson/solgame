//! Terrace and its relatives: a long open reserve whose cards go only to the
//! foundations, which start on a rank the player or the deal picks.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::games::klondike::table::{Feed, Table, ALTERNATING, SAME_SUIT};

use ZoneRole::{Foundation, Reserve, Tableau, Waste};

pub(super) struct Terrace {
    pub(super) decks: u8,
    pub(super) columns: u8,
    pub(super) reserve: u8,
    /// How the columns build. Kings go on Aces.
    pub(super) columns_build: Link,
    /// How the foundations build. Aces go on Kings.
    pub(super) homes_build: Link,
    pub(super) max_run: MaxRun,
    pub(super) redeals: u8,
    /// Only so many columns get a card at first, and one of these cards has to start
    /// the foundations. After that the gaps are filled.
    pub(super) first: Option<u8>,
    /// The deal picks the rank the foundations start on, not the player.
    pub(super) dealt_base: bool,
}

impl Terrace {
    pub(super) const SIGNORA: Self = Self {
        decks: 2,
        columns: 9,
        reserve: 11,
        columns_build: ALTERNATING,
        homes_build: ALTERNATING,
        max_run: MaxRun::One,
        redeals: 0,
        first: None,
        dealt_base: false,
    };

    /// Empty columns are filled from the waste, or from the stock without one.
    pub(super) fn spec(self, identity: BuiltinIdentity) -> GameSpec {
        let link = Link {
            rank: RankStep::DescendingWrap,
            ..self.columns_build
        };
        let feed = Feed::Waste {
            draw: 1,
            redeals: Redeals::Limited(self.redeals),
        };
        let mut opening = vec![DealStep::Heights {
            role: Reserve,
            heights: vec![self.reserve],
            face_up_tail: self.reserve,
        }];
        if self.dealt_base {
            let mut homes = vec![0; 4 * usize::from(self.decks)];
            homes[0] = 1;
            opening.push(DealStep::Heights {
                role: Foundation,
                heights: homes,
                face_up_tail: 1,
            });
        }
        let first = usize::from(self.first.unwrap_or(self.columns));
        opening.push(DealStep::Heights {
            role: Tableau,
            heights: (0..self.columns.into())
                .map(|column| u8::from(column < first))
                .collect(),
            face_up_tail: 1,
        });
        let mut spec = Table {
            opening,
            onto: link,
            run: link,
            max_run: self.max_run,
            empty: EmptyAccepts::Any,
            refill: true,
            ..Table::new(self.decks, self.columns, feed)
        }
        .spec(identity);
        let reserve = ZoneSpec::new("reserve", Reserve, Layout::FanDown, (0, 2));
        spec.zones.push(reserve);
        let home = MoveRule {
            from: Reserve,
            to: Foundation,
            max_run: MaxRun::One,
            run: link,
            onto: Link {
                rank: RankStep::AscendingWrap,
                ..self.homes_build
            },
            empty: EmptyAccepts::SharedFoundationBase,
        };
        spec.rules.retain(|rule| rule.to != Foundation);
        spec.rules
            .extend([Tableau, Waste, Reserve].map(|from| MoveRule { from, ..home }));
        if self.homes_build != SAME_SUIT {
            for zone in &mut spec.zones {
                zone.fixed_suit = None;
            }
        }
        if self.first.is_some() {
            spec.opens_from = Some(Tableau);
        }
        spec
    }

    pub(super) fn build(self, identity: BuiltinIdentity) -> Arc<GameSpec> {
        self.spec(identity).finish()
    }
}

/// Empty columns take the top of the stock at once, and of the waste after that.
pub(super) fn fill_from_stock(spec: &mut GameSpec) {
    if let Some(refill) = &mut spec.refill {
        refill.from = ZoneRole::Stock;
        refill.fallback = Some(Waste);
    }
}
