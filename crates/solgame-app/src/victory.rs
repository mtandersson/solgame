//! Presentation-only win animations. Each one is a path for every card, so that
//! they work with any number of cards from any piles.
use macroquad::prelude::{vec2, Rect, Vec2};
use solgame_app::{board::BoardLayout, generic_board::GenericBoard, platform};
use solgame_core::{
    engine::{RuleGame, ZoneRole},
    Card, Rank, Suit,
};
use std::f32::consts::{PI, TAU};

/// The player's choice of animation (#900).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Falling,
    Fountain,
    Wheel,
    Wave,
    /// Another one of these every time.
    Random,
}

impl Style {
    pub const ALL: [Self; 5] = [
        Self::Falling,
        Self::Fountain,
        Self::Wheel,
        Self::Wave,
        Self::Random,
    ];

    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Falling => "Win animation: Falling",
            Self::Fountain => "Win animation: Fountain",
            Self::Wheel => "Win animation: Wheel",
            Self::Wave => "Win animation: Wave",
            Self::Random => "Win animation: Random",
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Falling => "falling",
            Self::Fountain => "fountain",
            Self::Wheel => "wheel",
            Self::Wave => "wave",
            Self::Random => "random",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.key() == key)
    }

    /// One that can be played.
    fn pick(self, random: u64) -> Self {
        match self {
            Self::Random => Self::ALL[(random % (Self::ALL.len() as u64 - 1)) as usize],
            style => style,
        }
    }

    const fn seconds(self) -> f32 {
        match self {
            Self::Falling | Self::Random => 3.2,
            Self::Fountain => 3.8,
            Self::Wheel => 4.6,
            Self::Wave => 4.2,
        }
    }

    /// Where card `i` of `n` is after `time` seconds and how it is turned, if
    /// it is on its way. It starts at `from`; `area` is what the window shows.
    fn place(self, i: usize, n: usize, from: Rect, area: Rect, time: f32) -> Option<(Rect, f32)> {
        // How far into the pack this card is.
        let turn = i as f32 / n as f32;
        // Spread evenly without a pattern that shows.
        let scatter = ((i * 137) % 800) as f32 / 800.;
        let at = |center: Vec2| {
            Rect::new(
                center.x - from.w / 2.,
                center.y - from.h / 2.,
                from.w,
                from.h,
            )
        };
        let under = |start: f32, lasts: f32| {
            let t = (time - start) / lasts;
            (0. ..1.).contains(&t).then_some(t)
        };
        match self {
            Self::Falling | Self::Random => {
                let t = under(1.6 * turn, 1.6)?;
                let mut r = from;
                r.x += (50. + 800. * scatter - r.x) * t;
                r.y += 950. * t * t - 230. * t;
                Some((r, 0.))
            }
            Self::Fountain => {
                // Up from the middle of the lower edge, over and out.
                let t = under(2.1 * turn, 1.7)?;
                let middle = vec2(area.center().x, area.bottom() + from.h);
                let start = from.center().lerp(middle, (t * 6.).min(1.));
                let sideways = (scatter - 0.5) * area.w * 0.95 * t;
                let height = (area.h + from.h) * (0.75 + 0.35 * ((i * 53) % 100) as f32 / 100.);
                let up = height * 4. * t * (1. - t);
                let spin = (scatter - 0.5) * 9. * t;
                Some((at(start + vec2(sideways, -up)), spin))
            }
            Self::Wheel => {
                // Into a turning ring, which then opens until it is outside.
                let t = under(0.9 * turn, self.seconds() - 0.9)?;
                let ring = if n > 60 && i % 2 == 1 { 0.62 } else { 1. };
                let ease = |t: f32| t * t * (3. - 2. * t);
                let joined = ease((t / 0.25).min(1.));
                let opening = ((t - 0.72) / 0.28).max(0.).powi(2);
                let radius = (area.h.min(area.w) / 2. - from.h * 0.6) * ring;
                let radius = radius + opening * (area.w + area.h);
                // The gap that late cards leave closes, as all turn together.
                let angle = TAU * turn + time * 1.7 * if ring < 1. { -1. } else { 1. };
                let out = vec2(angle.sin(), -angle.cos());
                let center = from.center().lerp(area.center() + out * radius, joined);
                Some((at(center), angle % TAU * joined))
            }
            Self::Wave => {
                // One after another across the window, up and down.
                let t = under(1.9 * turn, self.seconds() - 1.9)?;
                let joined = (t * 5.).min(1.);
                let x = area.x - from.w + (area.w + 2. * from.w) * t;
                let phase = t * 2.5 * TAU / 1.5;
                let y = area.center().y + area.h * 0.3 * phase.sin();
                let tilt = 0.5 * phase.cos();
                let center = from.center().lerp(vec2(x, y), joined);
                Some((at(center), tilt * joined))
            }
        }
    }
}

/// Preserve the actual cards and landing piles, including multiple packs.
#[derive(Default)]
pub struct PileCascade {
    cards: Vec<(Card, Rect)>,
    elapsed: f32,
    style: Style,
}

impl PileCascade {
    pub fn new(game: &RuleGame, layout: Option<BoardLayout>, style: Style, reduced: bool) -> Self {
        if reduced {
            return Self::default();
        }
        let board = layout.map(|l| GenericBoard::new(game, l));
        let mut cards = Vec::new();
        for role in [ZoneRole::Foundation, ZoneRole::Discard, ZoneRole::Waste] {
            for id in game.spec().zones_of(role) {
                if game.zone(id).is_empty() {
                    continue;
                }
                let origin = board.as_ref().and_then(|b| b.slot(id)).unwrap_or_else(|| {
                    if role == ZoneRole::Foundation {
                        crate::ui::table::spider::completed_runs_dest()
                    } else {
                        solgame_app::pyramid_board::removed_rect()
                    }
                });
                cards.extend(game.zone(id).iter().rev().map(|c| (c.card, origin)));
            }
            if !cards.is_empty() {
                break;
            }
        }
        Self::of(cards, style)
    }

    /// Show `style` with one pack from the homes of the game on the table. The
    /// cards of the deal itself may still be hidden.
    pub fn preview(game: &RuleGame, layout: BoardLayout, style: Style) -> Self {
        let board = GenericBoard::new(game, layout);
        let homes = game.spec().zones_of(ZoneRole::Foundation);
        let homes: Vec<_> = homes.into_iter().filter_map(|id| board.slot(id)).collect();
        let mut cards = Vec::new();
        for (i, suit) in Suit::ALL.into_iter().enumerate() {
            let home = homes
                .get(i % homes.len().max(1))
                .copied()
                .unwrap_or_else(solgame_app::pyramid_board::removed_rect);
            let ranks = Rank::ALL.into_iter().rev();
            let ranks = ranks.filter(|rank| !game.spec().left_out.contains(rank));
            cards.extend(ranks.map(|rank| (Card { rank, suit }, home)));
        }
        Self::of(cards, style)
    }

    fn of(cards: Vec<(Card, Rect)>, style: Style) -> Self {
        Self {
            cards,
            elapsed: 0.,
            style: style.pick(platform::random()),
        }
    }

    pub fn active(&self) -> bool {
        !self.cards.is_empty()
    }
    pub fn advance(&mut self, dt: f32, skip: bool) {
        self.elapsed += dt.max(0.);
        if skip || self.elapsed >= self.style.seconds() {
            self.cards.clear();
        }
    }
    /// The cards on their way, each with its place and how it is turned, in a
    /// window that shows `area`.
    pub fn cards(&self, area: Rect) -> impl Iterator<Item = (Card, Rect, f32)> + '_ {
        let n = self.cards.len();
        let cards = self.cards.iter().enumerate();
        cards.filter_map(move |(i, &(card, from))| {
            let (r, angle) = self.style.place(i, n, from, area, self.elapsed)?;
            // The shorter way round, for as little turning as possible.
            Some((card, r, (angle + PI).rem_euclid(TAU) - PI))
        })
    }
}

#[test]
fn every_animation_brings_all_cards_out_and_lets_them_leave() {
    let area = Rect::new(-200., 0., 1400., 700.);
    let pile = Rect::new(400., 90., 96., 134.);
    let card = Card {
        rank: Rank::Ace,
        suit: Suit::Spades,
    };
    for style in Style::ALL {
        assert_eq!(Style::from_key(style.key()), Some(style));
        for n in [1, 52, 208] {
            let mut show = PileCascade::of(vec![(card, pile); n], style);
            assert_ne!(show.style, Style::Random);
            let mut seen = vec![false; n];
            let mut last = 0;
            while show.active() {
                for (i, seen) in seen.iter_mut().enumerate() {
                    let place = show.style.place(i, n, pile, area, show.elapsed);
                    if let Some((r, angle)) = place {
                        assert!(r.x.is_finite() && r.y.is_finite() && angle.is_finite());
                        assert_eq!(r.size(), pile.size());
                        *seen |= area.contains(r.center());
                    }
                }
                let inside = |(_, r, _): &(Card, Rect, f32)| area.contains(r.center());
                last = show.cards(area).filter(inside).count();
                show.advance(1. / 60., false);
            }
            assert!(seen.iter().all(|&seen| seen), "{style:?} {n}");
            // Nothing vanishes in the middle of the window at the end.
            assert_eq!(last, 0, "{style:?} {n}");
        }
    }
    let names = (0..4).map(|n| Style::Random.pick(n));
    assert_eq!(names.collect::<Vec<_>>(), Style::ALL[..4]);
}

#[test]
fn pile_cascade_uses_real_cards_and_respects_skip_and_reduced_motion() {
    use solgame_core::engine::{golf::golf, pyramid::pyramid, Action, Game as _};
    let layout = BoardLayout::KLONDIKE;
    let area = Rect::new(0., 0., 1000., 700.);
    let mut game = RuleGame::new(golf(), 5).unwrap();
    game.apply(Action::Draw).unwrap();
    let before = game.clone();
    let mut cascade = PileCascade::new(&game, Some(layout), Style::Falling, false);
    let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
    let card = game.zone(waste).last().unwrap().card;
    assert_eq!(
        cascade.cards(area).next(),
        Some((
            card,
            layout.slot(solgame_app::board::Zone::Waste).unwrap(),
            0.
        ))
    );
    cascade.advance(0.5, false);
    assert!(cascade.active());
    cascade.advance(0., true);
    assert!(!cascade.active());
    assert!(!PileCascade::new(&game, Some(layout), Style::Falling, true).active());
    assert_eq!(game, before);
    let mut game = RuleGame::new(pyramid(), 5).unwrap();
    for _ in 0..25 {
        let action = game
            .legal_actions()
            .into_iter()
            .find(|a| *a != Action::Draw)
            .unwrap_or(Action::Draw);
        game.apply(action).unwrap();
        if action != Action::Draw {
            break;
        }
    }
    let mut cascade = PileCascade::new(&game, None, Style::Falling, false);
    assert_eq!(
        cascade.cards(area).next().unwrap().1,
        solgame_app::pyramid_board::removed_rect()
    );
    cascade.advance(3.2, false);
    assert!(!cascade.active());
}
