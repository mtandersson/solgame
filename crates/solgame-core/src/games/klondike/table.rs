//! One recipe for the many Klondike relatives that differ only in size, build
//! rules, vacancies and how the stock comes into play.

use std::sync::Arc;

pub(in crate::games) use super::builders::allow_takeback;
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::{Rank, Suit};

use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

pub(in crate::games) const ALTERNATING: Link = Link::DOWN_ALTERNATING;
pub(in crate::games) const SAME_COLOUR: Link = Link {
    colour: ColourRule::Same,
    ..ALTERNATING
};
pub(in crate::games) const ANY_SUIT: Link = Link {
    colour: ColourRule::Any,
    ..ALTERNATING
};
pub(in crate::games) const SAME_SUIT: Link = Link {
    suit: SuitRule::Same,
    ..ANY_SUIT
};
pub(in crate::games) const OTHER_SUIT: Link = Link {
    suit: SuitRule::Different,
    ..ANY_SUIT
};
pub(in crate::games) const KINGS_ONLY: EmptyAccepts = EmptyAccepts::Rank(Rank::King);

#[derive(Clone, Copy)]
pub(in crate::games) enum Feed {
    /// The whole deck is on the table.
    Nothing,
    /// Cards go to one waste, `draw` at a time.
    Waste { draw: u8, redeals: Redeals },
    /// One card to each of this many wastes.
    Wastes(u8),
    /// One open card to each column; the last row may be short.
    Rows,
    /// This many open cards to each reserve, at the start and with every row.
    Reserves { count: u8, cards: u8 },
}

pub(in crate::games) struct Table {
    pub(in crate::games) decks: u8,
    pub(in crate::games) columns: u8,
    /// How the columns are dealt; what is left becomes the stock.
    pub(in crate::games) opening: Vec<DealStep>,
    /// What a card may be built on.
    pub(in crate::games) onto: Link,
    /// Which exposed cards move together.
    pub(in crate::games) run: Link,
    pub(in crate::games) max_run: MaxRun,
    pub(in crate::games) empty: EmptyAccepts,
    pub(in crate::games) feed: Feed,
    /// The rank every foundation starts on. Past the King comes the Ace.
    pub(in crate::games) base: Rank,
    /// A vacant column takes the top of the waste at once, or of the stock when
    /// there is no waste. `empty` applies only when both have run out.
    pub(in crate::games) refill: bool,
    /// The top card of a foundation may return to a column that takes it.
    pub(in crate::games) takeback: bool,
}

impl Table {
    /// Alternating colours, whole runs, and only Kings in vacant columns.
    pub(in crate::games) fn new(decks: u8, columns: u8, feed: Feed) -> Self {
        Self {
            decks,
            columns,
            opening: vec![DealStep::Staircase(Tableau)],
            onto: ALTERNATING,
            run: ALTERNATING,
            max_run: MaxRun::Unlimited,
            empty: KINGS_ONLY,
            feed,
            base: Rank::Ace,
            refill: false,
            takeback: false,
        }
    }

    pub(in crate::games) fn spec(self, identity: BuiltinIdentity) -> GameSpec {
        let mut zones = Vec::new();
        let wastes = match self.feed {
            Feed::Nothing | Feed::Rows | Feed::Reserves { .. } => 0,
            Feed::Waste { .. } => 1,
            Feed::Wastes(count) => count,
        };
        if !matches!(self.feed, Feed::Nothing) {
            zones.push(ZoneSpec::stock((0, 0)));
        }
        zones.extend((0..wastes).map(|i| {
            let (name, layout) = if wastes == 1 {
                ("waste".into(), Layout::FanRight)
            } else {
                (format!("waste{}", i + 1), Layout::Pile)
            };
            ZoneSpec::new(name, Waste, layout, (i + 1, 0))
        }));
        let homes = 4 * self.decks;
        let first_home = if self.decks == 1 {
            3.max(wastes + 1)
        } else {
            self.columns.saturating_sub(homes).max(wastes + 1)
        };
        zones.extend((0..homes).map(|i| {
            let home = ZoneSpec::new(
                format!("foundation{}", i + 1),
                Foundation,
                Layout::Pile,
                (first_home + i, 0),
            )
            .capacity(13);
            if self.decks == 1 {
                home.fixed_suit(Suit::ALL[usize::from(i)])
            } else {
                home
            }
        }));
        zones.extend(ZoneSpec::columns(self.columns));

        let (reserves, per_pile) = match self.feed {
            Feed::Reserves { count, cards } => (count, cards),
            _ => (0, 1),
        };
        zones.extend((0..reserves).map(|i| {
            ZoneSpec::new(
                format!("reserve{}", i + 1),
                Reserve,
                Layout::FanDown,
                (i, 2),
            )
        }));

        let mut rules = Vec::new();
        let between = match self.max_run {
            MaxRun::Unlimited => crate::games::runs(self.run, self.onto, self.empty),
            other => other,
        };
        let sources = [
            (Tableau, between),
            (Waste, MaxRun::One),
            (Reserve, MaxRun::One),
        ];
        for (from, max_run) in sources {
            if (from == Waste && wastes == 0) || (from == Reserve && reserves == 0) {
                continue;
            }
            rules.push(MoveRule {
                from,
                to: Tableau,
                max_run,
                run: self.run,
                onto: self.onto,
                empty: self.empty,
            });
            rules.push(MoveRule {
                from,
                to: Foundation,
                max_run: MaxRun::One,
                run: self.run,
                onto: Link {
                    rank: if self.base == Rank::Ace {
                        RankStep::Ascending
                    } else {
                        RankStep::AscendingWrap
                    },
                    ..SAME_SUIT
                },
                empty: EmptyAccepts::Rank(self.base),
            });
        }
        let mut deal = self.opening;
        if reserves > 0 {
            deal.push(DealStep::BatchEach {
                role: Reserve,
                count: per_pile,
                face_up: true,
            });
        }
        if !matches!(self.feed, Feed::Nothing) {
            deal.push(DealStep::REST);
        }
        let row = |to| DealRowRule {
            to,
            require_no_empty: false,
            width: DealRowWidth::AllowFinalPartial,
            per_pile,
            redeals: 0,
        };
        let mut spec = GameSpec {
            decks: self.decks,
            zones,
            deal,
            rules,
            stock: match self.feed {
                Feed::Waste { draw, redeals } => Some(StockPolicy { draw, redeals }),
                _ => None,
            },
            deal_row: match self.feed {
                Feed::Rows => Some(row(Tableau)),
                Feed::Wastes(_) => Some(row(Waste)),
                Feed::Reserves { .. } => Some(row(Reserve)),
                _ => None,
            },
            refill: self.refill.then_some(RefillRule {
                count: 1,
                from: Waste,
                to: Tableau,
                fallback: Some(Stock),
            }),
            flip_exposed: true,
            ..GameSpec::named(identity)
        };
        if self.takeback {
            allow_takeback(&mut spec);
        }
        spec
    }

    pub(in crate::games) fn build(self, identity: BuiltinIdentity) -> Arc<GameSpec> {
        self.spec(identity).finish()
    }
}

/// `columns` equal columns, the last `open` cards of each face up.
pub(in crate::games) fn equal(columns: u8, height: u8, open: u8) -> Vec<DealStep> {
    vec![DealStep::Heights {
        role: Tableau,
        heights: vec![height; columns.into()],
        face_up_tail: open,
    }]
}

pub(in crate::games) fn open_staircase() -> Vec<DealStep> {
    vec![DealStep::OpenStaircase(Tableau)]
}

/// Leave out the Twos to Sixes, so that the Seven follows the Ace everywhere.
pub(in crate::games) fn short_deck(spec: &mut GameSpec) {
    spec.left_out = SHORT_DECK.to_vec();
    for rule in &mut spec.rules {
        for link in [&mut rule.onto, &mut rule.run] {
            link.rank = match link.rank {
                RankStep::Descending => RankStep::DescendingShort,
                RankStep::Ascending => RankStep::AscendingShort,
                other => other,
            };
        }
    }
}

/// Every card of this rank starts a foundation, then `columns` are dealt.
pub(in crate::games) fn homes_first(
    rank: Rank,
    decks: u8,
    columns: Vec<DealStep>,
) -> Vec<DealStep> {
    let role = Foundation;
    let homes = if decks == 1 {
        DealStep::RankToSuitPiles { role, rank }
    } else {
        DealStep::RanksToPiles {
            role,
            ranks: vec![rank; 4 * usize::from(decks)],
        }
    };
    std::iter::once(homes).chain(columns).collect()
}

/// The first card dealt starts its foundation and sets the rank for the others,
/// which all go on from King to Ace.
pub(in crate::games) fn dealt_base(spec: &mut GameSpec) {
    let role = Foundation;
    let homes = spec.zones.iter_mut().filter(|zone| zone.role == role);
    for (i, home) in homes.enumerate() {
        home.fixed_suit = Some(Suit::ALL[i % 4]);
    }
    spec.deal.insert(0, DealStep::FirstCardToSuitPile { role });
    homes_from(spec, EmptyAccepts::InitialFoundationBase);
}

/// The foundations start as `empty` says and go on from King to Ace.
pub(in crate::games) fn homes_from(spec: &mut GameSpec, empty: EmptyAccepts) {
    for rule in &mut spec.rules {
        if rule.to == Foundation {
            rule.onto.rank = RankStep::AscendingWrap;
            rule.empty = empty;
        }
    }
}

/// `count` reserves with this many open cards each, dealt before the columns.
pub(in crate::games) fn with_reserves(spec: &mut GameSpec, count: u8, cards: u8) {
    spec.zones.extend((0..count).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            Reserve,
            Layout::FanDown,
            (i, 1),
        )
    }));
    let role = Reserve;
    spec.deal.insert(
        0,
        DealStep::BatchEach {
            role,
            count: cards,
            face_up: true,
        },
    );
    play_from_reserves(spec);
}

/// A reserve card may go wherever the last card of a column may.
pub(in crate::games) fn play_from_reserves(spec: &mut GameSpec) {
    let from_columns = spec.rules.iter().filter(|rule| rule.from == Tableau);
    let exits: Vec<_> = from_columns
        .map(|rule| MoveRule {
            from: Reserve,
            max_run: MaxRun::One,
            ..*rule
        })
        .collect();
    spec.rules.extend(exits);
}

/// Vacant columns take the top of the waste and nothing else.
pub(in crate::games) fn waste_fills_gaps(mut spec: GameSpec) -> Arc<GameSpec> {
    for rule in &mut spec.rules {
        if (rule.from, rule.to) == (Waste, Tableau) {
            rule.empty = EmptyAccepts::Any;
        }
    }
    spec.finish()
}

/// `count` cells of this size beside the columns. A card in one may go wherever
/// the top of the waste may.
pub(in crate::games) fn with_cells(spec: &mut GameSpec, count: u8, capacity: u8) {
    let column = spec.zones_of(Tableau).len() as u8;
    let layout = if capacity == 1 {
        Layout::Pile
    } else {
        Layout::FanDown
    };
    spec.zones.extend((0..count).map(|i| {
        ZoneSpec::new(format!("cell{}", i + 1), Cell, layout, (column + i, 1)).capacity(capacity)
    }));
    let exits = spec.rules.iter().filter(|rule| rule.from == Waste);
    let exits: Vec<_> = exits
        .map(|rule| MoveRule {
            from: Cell,
            ..*rule
        })
        .collect();
    spec.rules.extend(exits);
    spec.rules.extend([Tableau, Waste].map(|from| MoveRule {
        from,
        to: Cell,
        max_run: MaxRun::One,
        run: SAME_SUIT,
        onto: Link {
            rank: if capacity == 1 {
                RankStep::Never
            } else {
                RankStep::Any
            },
            ..ANY_SUIT
        },
        empty: EmptyAccepts::Any,
    }));
}

/// A place beside the columns that opens when the stock has run out. It takes and gives
/// single cards, up to this many.
pub(in crate::games) fn pocket(spec: &mut GameSpec, capacity: u8) {
    let stock = spec.first_of(Stock).expect("a game with a stock");
    let column = spec.zones_of(Tableau).len() as u8;
    let pocket = ZoneSpec::new("pocket", Cell, Layout::FanDown, (column, 1));
    spec.zones
        .push(pocket.capacity(capacity).opens_after(stock));
    let exits = spec.rules.iter().filter(|rule| rule.from == Tableau);
    let exits: Vec<_> = exits
        .map(|rule| MoveRule {
            from: Cell,
            max_run: MaxRun::One,
            ..*rule
        })
        .collect();
    spec.rules.extend(exits);
    spec.rules.push(MoveRule {
        from: Tableau,
        to: Cell,
        max_run: MaxRun::One,
        run: SAME_SUIT,
        onto: Link {
            rank: RankStep::Any,
            ..ANY_SUIT
        },
        empty: EmptyAccepts::Any,
    });
}

/// One foundation of each suit goes up from the Ace and one down from the King.
pub(in crate::games) fn half_go_down(spec: &mut GameSpec) {
    let homes = spec.zones.iter_mut().filter(|zone| zone.role == Foundation);
    for (i, home) in homes.enumerate() {
        home.fixed_suit = Some(Suit::ALL[i % 4]);
        let (first, rank) = if i < 4 {
            (Rank::Ace, RankStep::Ascending)
        } else {
            (Rank::King, RankStep::Descending)
        };
        home.onto_override = Some(Link { rank, ..SAME_SUIT });
        home.empty_override = Some(EmptyAccepts::Rank(first));
    }
}

/// Each empty column takes the open cards of the column on its right.
pub(in crate::games) fn moves_left(spec: &mut GameSpec) {
    let columns = spec.zones_of(Tableau);
    for next in columns.windows(2) {
        spec.zones[next[0].index()].refilled_by = vec![next[1]];
    }
}
