use crate::games::prelude::*;

pub(crate) const NEVER: Link = Link::ANY.step(RankStep::Never);

pub(crate) const fn in_suit(rank: RankStep) -> Link {
    Link::ANY.step(rank).suits(SuitRule::Same)
}

/// A place on the table, counted in cards from the top left corner.
pub(crate) type At = (f32, f32);

/// Whole cards across from `x`, all at the same height.
pub(crate) fn row(count: u8, (x, y): At) -> impl Iterator<Item = At> {
    (0..count).map(move |i| (x + f32::from(i), y))
}

/// As [`row`], but down.
pub(crate) fn column(count: u8, (x, y): At) -> impl Iterator<Item = At> {
    (0..count).map(move |i| (x, y + f32::from(i)))
}

/// Put the piles of one kind in these places.
pub(crate) fn lay_out(spec: &mut GameSpec, role: ZoneRole, places: impl Iterator<Item = At>) {
    for (zone, (x, y)) in spec.zones_of(role).into_iter().zip(places) {
        spec.zones[zone.index()].grid = ((x * 2.) as u8, (y * 4.) as u8);
    }
}

/// A table that is put together pile by pile.
pub(crate) struct Shape(pub(crate) GameSpec);

impl Shape {
    pub(crate) fn new(identity: BuiltinIdentity, decks: u8) -> Self {
        Self(GameSpec {
            decks,
            flip_exposed: true,
            ..GameSpec::named(identity)
        })
    }

    /// Turn single cards, and the waste over this often.
    pub(crate) fn waste(&mut self, redeals: u8, stock: At, waste: At) {
        self.piles("stock", Stock, Layout::Pile, [stock]);
        self.piles("waste", Waste, Layout::Pile, [waste]);
        self.0.stock = Some(StockPolicy::new(1, Redeals::Limited(redeals)));
    }

    pub(crate) fn piles(
        &mut self,
        name: &str,
        role: ZoneRole,
        layout: Layout,
        places: impl IntoIterator<Item = At>,
    ) -> Vec<ZoneId> {
        let first = self.0.zones.len() as u16;
        for (i, (x, y)) in places.into_iter().enumerate() {
            let grid = ((x * 2.) as u8, (y * 4.) as u8);
            let name = match role {
                Stock | Waste if i == 0 => name.to_owned(),
                _ => format!("{name}{}", i + 1),
            };
            self.0.zones.push(ZoneSpec::new(name, role, layout, grid));
        }
        (first..self.0.zones.len() as u16).map(ZoneId).collect()
    }

    /// One foundation of each suit in turn.
    pub(crate) fn homes(
        &mut self,
        first: Rank,
        step: RankStep,
        cards: u8,
        places: impl IntoIterator<Item = At>,
    ) -> Vec<ZoneId> {
        let count = self.0.zones_of(Foundation).len();
        let homes = self.piles(
            &format!("foundation{count}-"),
            Foundation,
            Layout::Pile,
            places,
        );
        for (i, home) in homes.iter().enumerate() {
            let zone = &mut self.0.zones[home.index()];
            zone.fixed_suit = Some(Suit::ALL[i % 4]);
            zone.capacity = Some(cards);
            zone.empty_override = Some(EmptyAccepts::Rank(first));
            zone.onto_override = Some(in_suit(step));
        }
        homes
    }

    /// Put a card of this rank on each foundation that starts with it.
    pub(crate) fn start_homes(&mut self, homes: &[ZoneId], rank: Rank) {
        for home in homes {
            let suit = self.0.zones[home.index()].fixed_suit.expect("suited");
            self.0.deal.push(DealStep::SpecificCard {
                role: Foundation,
                card: Card { rank, suit },
                face_up: true,
            });
        }
    }

    pub(crate) fn deal(&mut self, role: ZoneRole, heights: Vec<u8>, open: u8) {
        self.0.deal.push(DealStep::Heights {
            role,
            heights,
            face_up_tail: open,
        });
    }

    /// Single cards from these piles to one kind of pile.
    pub(crate) fn singles(
        &mut self,
        from: &[ZoneRole],
        to: ZoneRole,
        onto: Link,
        empty: EmptyAccepts,
    ) {
        self.0.rules.extend(from.iter().map(|&from| MoveRule {
            from,
            to,
            max_run: MaxRun::One,
            run: onto,
            onto,
            empty,
        }));
    }

    /// Each foundation has its own first card and direction.
    pub(crate) fn play_home(&mut self, from: &[ZoneRole]) {
        let up = in_suit(RankStep::Ascending);
        self.singles(from, Foundation, up, EmptyAccepts::Rank(Rank::Ace));
    }

    pub(crate) fn runs_between_columns(&mut self) {
        for rule in &mut self.0.rules {
            if (rule.from, rule.to) == (Tableau, Tableau) {
                rule.max_run = MaxRun::Unlimited;
            }
        }
    }

    pub(crate) fn refilled_by(&mut self, pile: ZoneId, sources: Vec<ZoneId>) {
        self.0.zones[pile.index()].refilled_by = sources;
    }

    pub(crate) fn finish(mut self) -> Arc<GameSpec> {
        if self.0.first_of(Stock).is_some() {
            self.0.deal.push(DealStep::REST);
        }
        self.0.finish()
    }
}

/// Four fields that the end of a long braid refills, and eight that take cards from
/// the waste.
pub(super) fn on_a_braid(identity: BuiltinIdentity, decks: u8, length: u8) -> Shape {
    let mut shape = Shape::new(identity, decks);
    shape.waste(2, (6.5, 0.5), (6.5, 2.));
    let braid = shape.piles("braid", Reserve, Layout::FanDown, [(2.5, 0.)])[0];
    let fields = [(0.5, 0.), (4.5, 0.), (0.5, 3.), (4.5, 3.)];
    for field in shape.piles("field", Tableau, Layout::Pile, fields) {
        shape.0.zones[field.index()].capacity = Some(1);
        shape.refilled_by(field, vec![braid]);
    }
    let helpers = [0., 4.].into_iter().flat_map(|x| {
        let two = move |y| row(2, (x, y));
        two(1.).chain(two(2.))
    });
    for cell in shape.piles("helper", Cell, Layout::Pile, helpers) {
        shape.0.zones[cell.index()].capacity = Some(1);
    }
    shape.deal(Reserve, vec![length], length);
    shape.deal(Tableau, vec![1; 4], 1);
    shape.deal(Cell, vec![1; 8], 1);
    shape.singles(&[Waste], Cell, NEVER, EmptyAccepts::Any);
    shape.singles(&[Waste, Cell], Tableau, NEVER, EmptyAccepts::Any);
    shape.play_home(&[Waste, Cell, Tableau, Reserve]);
    shape
}

/// The foundations of a braid start on the rank of the first card dealt to them, and
/// the player builds all of them up or all of them down.
pub(super) fn either_way(mut shape: Shape, decks: u8) -> Arc<GameSpec> {
    let places = (0..decks).flat_map(|deck| column(4, (8. + f32::from(deck), 0.)));
    let homes = shape.homes(Rank::Ace, RankStep::AdjacentWrap, 13, places);
    for home in homes {
        let zone = &mut shape.0.zones[home.index()];
        zone.empty_override = Some(EmptyAccepts::InitialFoundationBase);
    }
    let to_homes = shape.0.rules.iter_mut();
    for rule in to_homes.filter(|rule| rule.to == Foundation) {
        rule.onto = in_suit(RankStep::AdjacentWrap);
    }
    shape.0.home_order = Some(HomeOrder::OneWay);
    shape
        .0
        .deal
        .push(DealStep::FirstCardToSuitPile { role: Foundation });
    shape.finish()
}

/// Sixteen open cards in rows of one and two, each row across the one before, between
/// eight columns.
pub(super) fn tree(identity: BuiltinIdentity) -> Shape {
    let mut shape = Shape::new(identity, 2);
    let mut places = Vec::new();
    for line in 0..11_u8 {
        let y = 1. + f32::from(line) / 4.;
        if line % 2 == 0 {
            places.push((4.5, y));
        } else {
            places.extend([(4., y), (5., y)]);
        }
    }
    let lines: Vec<f32> = places.iter().map(|place| place.1).collect();
    let cards = shape.piles("tree", Reserve, Layout::Pile, places);
    for (card, line) in cards.iter().zip(&lines) {
        let over = cards.iter().zip(&lines);
        let over = over.filter(|(_, other)| **other == line + 0.25);
        shape.0.zones[card.index()].blocked_by = over.map(|(&cover, _)| cover).collect();
    }
    let columns = row(4, (0., 1.)).chain(row(4, (6., 1.)));
    shape.piles("column", Tableau, Layout::FanDown, columns);
    shape
}

/// Four rows of eight places under the foundations of a deck without Queens and Kings.
/// Cards climb from row to row.
pub(super) fn constitution(
    identity: BuiltinIdentity,
    link: Link,
    empty: EmptyAccepts,
) -> Arc<GameSpec> {
    let mut shape = Shape::new(identity, 2);
    shape.0.left_out = vec![Rank::Queen, Rank::King];
    shape.waste(0, (0., 0.), (0., 1.25));
    let (stock, waste) = (ZoneId(0), ZoneId(1));
    let homes = shape.homes(Rank::Ace, RankStep::Ascending, 11, row(8, (1.5, 0.)));
    shape.start_homes(&homes, Rank::Ace);
    let rows = [1., 2., 3., 4.].into_iter().flat_map(|y| row(8, (1.5, y)));
    let places = shape.piles("tableau", Tableau, Layout::Pile, rows);
    // Each row is closed to all cards but those of the row below it.
    let mut close = |pile: ZoneId, open: std::ops::Range<usize>| {
        let mut closed: Vec<_> = places.clone();
        closed.drain(open.clone());
        if !open.is_empty() {
            closed.push(waste);
        }
        shape.0.zones[pile.index()].closed_to = Some(ClosedTo {
            piles: closed,
            until: ClosedUntil::Never,
        });
    };
    for &home in &homes {
        close(home, 0..8);
    }
    for (i, &place) in places.iter().enumerate() {
        let below = (i / 8 + 1) * 8;
        close(place, below.min(24)..if i < 24 { below + 8 } else { 24 });
    }
    for &place in &places[24..] {
        shape.refilled_by(place, vec![waste, stock]);
    }
    shape.deal(Tableau, vec![1; 32], 1);
    shape.singles(&[Tableau, Waste], Tableau, link, empty);
    shape.play_home(&[Tableau, Waste]);
    shape.finish()
}
