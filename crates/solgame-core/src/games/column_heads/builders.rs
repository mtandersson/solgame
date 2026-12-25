use crate::games::klondike::table::{Feed, Table, ANY_SUIT};
use crate::games::prelude::*;

use ZoneRole::{Foundation, Tableau};

const COLUMNS: u8 = 8;

/// A row of eight foundations that build alike, whatever the suits.
#[derive(Clone, Copy)]
pub(super) struct Homes {
    first: Rank,
    step: RankStep,
    cards: u8,
    /// Each foundation waits for the column below it, or for its suit.
    over_columns: Option<bool>,
}

impl Homes {
    pub(super) const fn up(first: Rank, cards: u8) -> Self {
        Self {
            first,
            step: RankStep::Ascending,
            cards,
            over_columns: None,
        }
    }

    /// From Six up to Jack, and from Five down to a King after the Ace.
    pub(super) fn both_ways(over_columns: Option<bool>) -> Vec<Self> {
        let up = Self {
            over_columns,
            ..Self::up(Rank::Six, 6)
        };
        let down = Self {
            first: Rank::Five,
            step: RankStep::DescendingWrap,
            ..up
        };
        vec![up, down]
    }

    pub(super) const fn over_columns(mut self, in_suit: bool) -> Self {
        self.over_columns = Some(in_suit);
        self
    }
}

/// Games where the stock is dealt onto one column until a card of the `head` rank
/// starts the next.
pub(super) struct Heads {
    pub(super) head: Rank,
    /// Cards of this rank lie in a row of their own and take no part.
    pub(super) court: Option<Rank>,
    pub(super) homes: Vec<Homes>,
    /// What can be built on the columns, besides any card on a lone head.
    pub(super) onto: Link,
    /// Nothing goes to a column until the stock is empty.
    pub(super) waits: bool,
}

impl Heads {
    pub(super) const fn of(head: Rank) -> Self {
        Self {
            head,
            court: None,
            homes: Vec::new(),
            onto: Link {
                rank: RankStep::Never,
                ..Link::ANY
            },
            waits: false,
        }
    }

    pub(super) fn build(self, identity: BuiltinIdentity) -> Arc<GameSpec> {
        let mut spec = Table {
            opening: vec![DealStep::RanksToPiles {
                role: Tableau,
                ranks: vec![self.head],
            }],
            onto: self.onto,
            run: self.onto,
            max_run: MaxRun::One,
            empty: EmptyAccepts::None,
            ..Table::new(2, COLUMNS, Feed::Rows)
        }
        .spec(identity);
        spec.heads = Some(self.head);
        spec.builds_last = self.waits;
        spec.deal_row = spec.deal_row.map(|row| DealRowRule {
            width: DealRowWidth::NextAtRank(self.head),
            ..row
        });
        spec.zones.retain(|zone| zone.role != Foundation);
        let columns = spec.zones_of(Tableau);
        if let Some(rank) = self.court {
            let row = (0..COLUMNS).map(|i| {
                ZoneSpec::new(format!("court{}", i + 1), Foundation, Layout::Pile, (i, 0))
                    .capacity(1)
                    .empty_override(EmptyAccepts::None)
            });
            spec.zones.extend(row);
            spec.deal.insert(
                0,
                DealStep::RanksToPiles {
                    role: Foundation,
                    ranks: vec![rank; COLUMNS.into()],
                },
            );
        }
        let mut goal = if self.court.is_some() { 8 } else { 0 };
        for (row, homes) in self.homes.iter().enumerate() {
            goal += 8 * u16::from(homes.cards);
            for (i, &column) in columns.iter().enumerate() {
                let number = row * columns.len() + i;
                let place = (i as u8, row as u8);
                let name = format!("foundation{}", number + 1);
                let mut home = ZoneSpec::new(name, Foundation, Layout::Pile, place)
                    .capacity(homes.cards)
                    .empty_override(EmptyAccepts::Rank(homes.first))
                    .onto_override(Link {
                        rank: homes.step,
                        ..Link::ANY
                    });
                home.starts_over = homes
                    .over_columns
                    .map(|in_suit| StartsOver { column, in_suit });
                spec.zones.push(home);
            }
        }
        spec.win = WinRule::CountIn {
            role: Foundation,
            count: goal,
        };
        spec.finish()
    }
}

/// Eight open columns that hold the whole deck, and foundations of so many cards.
/// Without a rule for building only an empty column takes a card.
pub(super) fn all_dealt(
    identity: BuiltinIdentity,
    opening: DealStep,
    build: Option<Link>,
    home: u8,
) -> GameSpec {
    let onto = build.unwrap_or(Link {
        rank: RankStep::Never,
        ..Link::ANY
    });
    let base = match opening {
        DealStep::PilesByRank {
            rank,
            homes: Some(_),
            ..
        } => rank,
        _ => Rank::Ace,
    };
    let mut spec = Table {
        opening: vec![opening],
        onto,
        run: build.unwrap_or(ANY_SUIT),
        max_run: match build {
            Some(_) => MaxRun::Unlimited,
            None => MaxRun::One,
        },
        empty: EmptyAccepts::Any,
        base,
        ..Table::new(2, COLUMNS, Feed::Nothing)
    }
    .spec(identity);
    for rule in &mut spec.rules {
        if rule.to == Foundation {
            rule.onto.suit = SuitRule::Any;
        }
    }
    for zone in &mut spec.zones {
        if zone.role == Foundation {
            zone.capacity = Some(home);
        }
    }
    spec
}
