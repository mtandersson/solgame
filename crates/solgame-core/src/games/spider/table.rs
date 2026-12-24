//! One recipe for the Spider, Scorpion and Yukon relatives that differ only in
//! size, build rules, vacancies and how cards go home.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::{Rank, Suit};

use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

/// Any open card moves, with everything on top of it.
pub(in crate::games) const LOOSE: Link = Link::ANY;
pub(in crate::games) const ANY_SUIT: Link = Link {
    rank: RankStep::Descending,
    ..LOOSE
};
pub(in crate::games) const SAME_SUIT: Link = Link {
    suit: SuitRule::Same,
    ..ANY_SUIT
};
/// Down in one suit, and a King lies on an Ace.
pub(in crate::games) const ROUND_IN_SUIT: Link = Link {
    rank: RankStep::DescendingWrap,
    ..SAME_SUIT
};
/// Down in any suit, and a King lies on an Ace.
pub(in crate::games) const ROUND: Link = Link {
    rank: RankStep::DescendingWrap,
    ..LOOSE
};
pub(in crate::games) const ALTERNATING: Link = Link {
    colour: ColourRule::Alternating,
    ..ANY_SUIT
};
pub(in crate::games) const KINGS_ONLY: EmptyAccepts = EmptyAccepts::Rank(Rank::King);

/// How cards reach the foundations.
#[derive(Clone, Copy)]
pub(in crate::games) enum Finish {
    /// Only complete runs from King to Ace, on their own, linked like this.
    Runs(Link),
    /// One card at a time, from Ace to King in suit.
    Singles,
    /// Not at all: the deal is won when every column is empty or one whole run.
    Columns(Link),
}

pub(in crate::games) struct Table {
    /// The suits of the deck, or `None` for whole decks.
    pub(in crate::games) run_suits: Option<Vec<Suit>>,
    pub(in crate::games) decks: u8,
    /// Cards in each column, and how many of them are open.
    pub(in crate::games) columns: Vec<(u8, u8)>,
    /// What a card may be built on.
    pub(in crate::games) onto: Link,
    /// Which open cards move together.
    pub(in crate::games) run: Link,
    pub(in crate::games) empty: EmptyAccepts,
    pub(in crate::games) finish: Finish,
    /// How the stock deals its rows, if the columns leave a stock.
    pub(in crate::games) rows: Option<DealRowRule>,
    /// The stock turns one card at a time onto a waste instead, in a single pass.
    pub(in crate::games) waste: bool,
    pub(in crate::games) cells: u8,
    /// Single open cards beside the columns. They leave but never return.
    pub(in crate::games) reserves: u8,
}

/// A row that reaches every column, vacant ones too; the last may be short.
pub(in crate::games) const ROWS: DealRowRule = DealRowRule {
    to: Tableau,
    require_no_empty: false,
    width: DealRowWidth::AllowFinalPartial,
    per_pile: 1,
    redeals: 0,
};

impl Table {
    /// Spider rules: any suit takes a card, one suit moves, full runs go home.
    pub(in crate::games) fn spider(decks: u8, columns: Vec<(u8, u8)>) -> Self {
        Self {
            run_suits: None,
            decks,
            columns,
            onto: ANY_SUIT,
            run: SAME_SUIT,
            empty: EmptyAccepts::Any,
            finish: Finish::Runs(SAME_SUIT),
            rows: None,
            waste: false,
            cells: 0,
            reserves: 0,
        }
    }

    /// Scorpion rules: build in suit, move any open tail, Kings start columns.
    pub(in crate::games) fn scorpion(decks: u8, columns: Vec<(u8, u8)>) -> Self {
        Self {
            onto: SAME_SUIT,
            run: LOOSE,
            empty: KINGS_ONLY,
            ..Self::spider(decks, columns)
        }
    }

    /// Russian rules: Scorpion with single cards going home.
    pub(in crate::games) fn russian(decks: u8, columns: Vec<(u8, u8)>) -> Self {
        Self {
            finish: Finish::Singles,
            ..Self::scorpion(decks, columns)
        }
    }

    pub(in crate::games) fn build(self, identity: BuiltinIdentity) -> Arc<GameSpec> {
        self.spec(identity).finish()
    }

    /// The unvalidated spec, for games with one more rule of their own.
    pub(in crate::games) fn spec(self, identity: BuiltinIdentity) -> GameSpec {
        let mut suits = self
            .run_suits
            .clone()
            .unwrap_or_else(|| Suit::ALL.repeat(usize::from(self.decks)));
        if matches!(self.finish, Finish::Columns(_)) {
            suits.clear();
        }
        let mut zones = Vec::new();
        let mut top = 0;
        let mut pile = |name: &str, i: usize, role| {
            let zone = ZoneSpec::new(format!("{name}{}", i + 1), role, Layout::Pile, (top, 0));
            top += 1;
            zone
        };
        let stock = self.rows.is_some() || self.waste;
        if stock {
            zones.push(pile("stock", 0, Stock));
        }
        if self.waste {
            zones.push(pile("waste", 0, Waste));
        }
        zones.extend((0..self.cells).map(|i| pile("cell", i.into(), Cell).capacity(1)));
        zones.extend((0..self.reserves).map(|i| pile("reserve", i.into(), Reserve).capacity(1)));
        zones.extend(suits.iter().enumerate().map(|(i, &suit)| {
            let home = pile("foundation", i, Foundation).capacity(13);
            match self.finish {
                Finish::Runs(_) | Finish::Columns(_) => home,
                Finish::Singles => home.fixed_suit(suit),
            }
        }));
        zones.extend(ZoneSpec::columns(self.columns.len() as u8));

        let mut deal = vec![DealStep::OpenTails {
            role: Tableau,
            columns: self.columns,
        }];
        // With a stock the cells start empty.
        let dealt_cells = if stock { 0 } else { self.cells };
        deal.extend(
            [(dealt_cells, Cell), (self.reserves, Reserve)]
                .into_iter()
                .filter(|&(piles, _)| piles > 0)
                .map(|(_, role)| DealStep::RoundRobin {
                    role,
                    face_up: true,
                }),
        );
        if stock {
            deal.push(DealStep::REST);
        }

        let to_column = |from, max_run| MoveRule {
            from,
            to: Tableau,
            max_run,
            run: self.run,
            onto: self.onto,
            empty: self.empty,
        };
        let single = |from, to, onto, empty| MoveRule {
            from,
            to,
            max_run: MaxRun::One,
            run: LOOSE,
            onto,
            empty,
        };
        let mut rules = vec![to_column(
            Tableau,
            crate::games::runs(self.run, self.onto, self.empty),
        )];
        let mut sources = vec![Tableau];
        if self.cells > 0 {
            sources.push(Cell);
            rules.push(single(Tableau, Cell, LOOSE, EmptyAccepts::Any));
        }
        if self.reserves > 0 {
            sources.push(Reserve);
        }
        if self.waste {
            sources.push(Waste);
        }
        rules.extend(
            sources[1..]
                .iter()
                .map(|&from| to_column(from, MaxRun::One)),
        );
        let collect = match self.finish {
            Finish::Runs(link) => Some(CollectRule {
                from: Tableau,
                to: Foundation,
                len: 13,
                link,
                across: false,
            }),
            Finish::Columns(_) => None,
            Finish::Singles => {
                let up = Link {
                    rank: RankStep::Ascending,
                    ..SAME_SUIT
                };
                rules.extend(
                    sources
                        .iter()
                        .map(|&from| single(from, Foundation, up, EmptyAccepts::Rank(Rank::Ace))),
                );
                None
            }
        };
        GameSpec {
            decks: self.decks,
            run_suits: self.run_suits,
            zones,
            deal,
            rules,
            stock: self.waste.then_some(StockPolicy {
                draw: 1,
                redeals: Redeals::Limited(0),
            }),
            deal_row: self.rows,
            collect,
            flip_exposed: true,
            win: match self.finish {
                Finish::Columns(link) => WinRule::SortedColumns(link),
                _ => WinRule::AllCardsIn(Foundation),
            },
            ..GameSpec::named(identity)
        }
    }
}

/// A game whose only cell stands beside the columns, takes any number of cards
/// and starts with some.
pub(in crate::games) fn with_deep_cell(mut spec: GameSpec, cards: u8) -> Arc<GameSpec> {
    let columns = spec.zones_of(Tableau).len() as u8;
    let cell = spec.first_of(Cell).expect("the recipe has a cell");
    let zone = &mut spec.zones[cell.index()];
    zone.grid = (columns, 1);
    zone.layout = Layout::FanDown;
    zone.capacity = Some(52 * spec.decks);
    spec.deal.insert(
        1,
        DealStep::BatchEach {
            role: Cell,
            count: cards,
            face_up: true,
        },
    );
    spec.finish()
}

/// Deal the columns row by row instead: a hidden row, an open one, and so on.
pub(in crate::games) fn hidden_then_open(mut spec: GameSpec) -> Arc<GameSpec> {
    let DealStep::OpenTails { columns, .. } = spec.deal.remove(0) else {
        unreachable!("the recipe deals its columns first");
    };
    let rows = (0..columns[0].0).map(|row| DealStep::OneEach {
        role: Tableau,
        face_up: row % 2 == 1,
    });
    spec.deal.splice(0..0, rows);
    spec.finish()
}
