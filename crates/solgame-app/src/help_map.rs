//! Opening geometry of every game, read from the table itself, for the diagram
//! in Help and the thumbnails in the game library. Neither live state nor card
//! identities enter it.
use crate::art::{centered, plate, rgb, words};
use crate::toolkit::*;
use solgame_app::spec_game::SpecGame;
use solgame_app::{board::at_nominal_size, dial, generic_board::GenericBoard, pyramid_board};
use solgame_core::engine::{registry, ZoneRole};

/// One pile as the table deals it.
pub struct Pile {
    pub role: ZoneRole,
    /// Upright card outlines, bottom to top; an empty pile has its slot.
    pub cards: Vec<Rect>,
    pub empty: bool,
    /// Turn of each card around its own centre, in radians.
    pub angle: f32,
}

impl Pile {
    fn upright(role: ZoneRole, card: Rect, empty: bool) -> Self {
        Self {
            role,
            cards: vec![card],
            empty,
            angle: 0.,
        }
    }

    /// The upright box around the whole pile.
    fn bounds(&self) -> Rect {
        self.cards
            .iter()
            .map(|&card| dial::bounds(card, self.angle))
            .reduce(|a, b| a.combine_with(b))
            .expect("a pile has a card or a slot")
    }
}

pub struct Map {
    piles: Vec<Pile>,
    /// Whether the pile for removed cards is the place of the jokers.
    jokers: bool,
}

fn label(role: ZoneRole) -> &'static str {
    match role {
        ZoneRole::Stock => "Stock",
        ZoneRole::Waste => "Waste",
        ZoneRole::Tableau => "Tableau",
        ZoneRole::Foundation => "Foundations",
        ZoneRole::Reserve => "Reserve",
        ZoneRole::Cell => "Cells",
        ZoneRole::Discard => "Removed",
        ZoneRole::Pyramid => "Pyramid",
    }
}

impl Map {
    pub fn opening(variant: SpecGame) -> Option<Self> {
        at_nominal_size(|| Self::deal(variant))
    }

    fn deal(variant: SpecGame) -> Option<Self> {
        use ZoneRole::*;
        let game = registry::lookup_str(variant.spec().id.as_str())?
            .start(0)
            .ok()?;
        // A pyramid also maps its removed pile, which starts with no outline.
        if pyramid_board::layout(game.spec()).is_some() {
            let mut piles = vec![
                Pile::upright(Stock, pyramid_board::stock_rect(), false),
                Pile::upright(Waste, pyramid_board::waste_rect(), true),
                Pile::upright(Discard, pyramid_board::removed_rect(), true),
            ];
            piles.extend(
                pyramid_board::pyramid_rects().map(|(_, r)| Pile::upright(Pyramid, r, false)),
            );
            return Some(Self {
                piles,
                jokers: false,
            });
        }
        let layout = GenericBoard::layout_for_game(&game);
        let board = GenericBoard::new(&game, layout);
        let mut piles = Vec::new();
        for zone in board.draw_order(&game) {
            let role = game.spec().zones[zone.index()].role;
            // Completed runs leave a Spider board, so their piles have no place.
            let Some(slot) = board.slot(zone) else {
                continue;
            };
            let mut cards = board.card_rects(&game, zone);
            cards.dedup();
            let empty = cards.is_empty();
            if empty {
                if !board.shows_empty(&game, zone) {
                    continue;
                }
                cards.push(slot);
            }
            piles.push(Pile {
                role,
                cards,
                empty,
                angle: board.angle(zone),
            });
        }
        (!piles.is_empty()).then_some(Self {
            piles,
            jokers: game.spec().jokers > 0,
        })
    }

    pub fn piles(&self) -> &[Pile] {
        &self.piles
    }

    fn key(&self) -> Vec<(ZoneRole, String)> {
        let mut roles = Vec::new();
        for pile in &self.piles {
            if !roles.contains(&pile.role) {
                roles.push(pile.role);
            }
        }
        roles
            .into_iter()
            .map(|role| {
                let n = self.piles.iter().filter(|p| p.role == role).count();
                let name = if role == ZoneRole::Discard && self.jokers {
                    "Jokers"
                } else {
                    label(role)
                };
                (
                    role,
                    if n == 1 {
                        name.into()
                    } else {
                        format!("{name} ({n})")
                    },
                )
            })
            .collect()
    }

    pub fn rows(&self) -> usize {
        self.key().len().max(6)
    }

    pub fn bounds(&self) -> Rect {
        self.piles
            .iter()
            .map(Pile::bounds)
            .reduce(|a, b| a.combine_with(b))
            .unwrap()
    }

    /// The legend in reading order, with positions for readers who
    /// cannot distinguish the numbered markers.
    pub fn description(&self) -> String {
        let bounds = self.bounds();
        let mut bands = [Vec::new(), Vec::new(), Vec::new()];
        for (role, name) in self.key() {
            let area = self
                .piles
                .iter()
                .filter(|p| p.role == role)
                .map(Pile::bounds)
                .reduce(|a, b| a.combine_with(b))
                .unwrap();
            let y = (area.center().y - bounds.y) / bounds.h;
            let index = if y < 0.36 {
                0
            } else if y > 0.64 {
                2
            } else {
                1
            };
            bands[index].push((area.center().x, name));
        }
        ["Top", "Middle", "Bottom"]
            .into_iter()
            .zip(bands)
            .filter(|(_, items)| !items.is_empty())
            .map(|(row, mut items)| {
                items.sort_by(|a, b| a.0.total_cmp(&b.0));
                let order = if items.len() > 1 { " from left" } else { "" };
                let names = items
                    .into_iter()
                    .map(|(_, name)| name)
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{row}{order} — {names}")
            })
            .collect::<Vec<_>>()
            .join(" · ")
    }

    pub fn draw(&self, area: Rect, clip: Rect) {
        let Some(bg) = area.intersect(clip) else {
            return;
        };
        plate(bg, 7_f32.min(bg.h / 2.), rgb(0x123f3b));
        let bounds = self.bounds();
        let scale = ((area.w - 197.) / bounds.w).min((area.h - 24.) / bounds.h);
        let project = |r: Rect| {
            Rect::new(
                area.x + (area.w - 171.) / 2. + (r.x - bounds.center().x) * scale,
                area.center().y + (r.y - bounds.center().y) * scale,
                r.w * scale,
                r.h * scale,
            )
        };
        for pile in &self.piles {
            for &card in &pile.cards {
                let card = project(card);
                fill(card, pile.angle, clip, rgb(0xbde2d3));
                if card.w > 2. && card.h > 2. {
                    let inner = Rect::new(card.x + 1., card.y + 1., card.w - 2., card.h - 2.);
                    fill(inner, pile.angle, clip, rgb(0x327366));
                }
            }
        }
        let key = self.key();
        let badge = |p: Vec2, n: usize| {
            if p.y - 10. >= clip.y && p.y + 10. <= clip.bottom() {
                draw_circle(p.x, p.y, 9.5, rgb(0xffdb87));
                centered(&n.to_string(), p.x, p.y + 5., 15., rgb(0x102e31));
            }
        };
        let mut badges: Vec<Vec2> = Vec::new();
        for (i, (role, name)) in key.iter().enumerate() {
            let piles = self.piles.iter().filter(|p| p.role == *role);
            let centres: Vec<Vec2> = piles
                .map(|pile| project(*pile.cards.last().unwrap()).center())
                .collect();
            let free = |at: &Vec2| {
                at.y >= area.y + 10.
                    && at.y <= area.bottom() - 10.
                    && badges.iter().all(|other| other.distance(*at) >= 19.)
            };
            let clear = |at: &Vec2| {
                self.piles
                    .iter()
                    .all(|pile| !project(pile.bounds()).contains(*at))
            };
            // On any pile of its kind, or else above or below the first one, clear
            // of the other piles if there is such a place.
            let mut anchor = centres[0];
            let out = if anchor.y < area.center().y {
                -22.
            } else {
                22.
            };
            let beside: Vec<Vec2> = [out, -out, 2. * out, -2. * out]
                .iter()
                .flat_map(|&down| [0., 10., -10.].map(|along| centres[0] + vec2(along, down)))
                .collect();
            let p = match centres.iter().copied().find(free) {
                Some(centre) => {
                    anchor = centre;
                    centre
                }
                None => {
                    let open = || beside.iter().copied().filter(free);
                    open()
                        .find(clear)
                        .or_else(|| open().next())
                        .unwrap_or(anchor)
                }
            };
            if p != anchor && clip.contains(anchor) && clip.contains(p) {
                draw_line(anchor.x, anchor.y, p.x, p.y, 1.5, rgb(0xffdb87));
            }
            badges.push(p);
            badge(p, i + 1);
            let x = area.right() - 153.;
            let y = area.center().y + (i as f32 - (key.len() - 1) as f32 / 2.) * 23.;
            badge(vec2(x, y), i + 1);
            if y - 10. >= clip.y && y + 10. <= clip.bottom() {
                let size = crate::art::fitted(name, 16., 128.);
                words(name, x + 15., y + 5., size, WHITE);
            }
        }
    }
}

/// Fill the part of a turned rectangle that lies inside `clip`.
fn fill(rect: Rect, angle: f32, clip: Rect, color: Color) {
    let shape = clipped(&dial::corners(rect, angle), clip);
    for i in 2..shape.len() {
        draw_triangle(shape[0], shape[i - 1], shape[i], color);
    }
}

/// Cut a convex shape along the four edges of `clip`.
fn clipped(shape: &[Vec2], clip: Rect) -> Vec<Vec2> {
    let edges = [
        (Vec2::X, clip.x),
        (Vec2::NEG_X, -clip.right()),
        (Vec2::Y, clip.y),
        (Vec2::NEG_Y, -clip.bottom()),
    ];
    edges.iter().fold(shape.to_vec(), |shape, &(inward, edge)| {
        let depth = |p: Vec2| p.dot(inward) - edge;
        let mut kept = Vec::new();
        for (i, &to) in shape.iter().enumerate() {
            let from = shape[(i + shape.len() - 1) % shape.len()];
            let (a, b) = (depth(from), depth(to));
            if (a < 0.) != (b < 0.) {
                kept.push(from.lerp(to, a / (a - b)));
            }
            if b >= 0. {
                kept.push(to);
            }
        }
        kept
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_opens_as_a_ring_of_turned_piles() {
        let clock = SpecGame::from_key("clock").unwrap();
        let map = Map::opening(clock).unwrap();
        assert_eq!(map.piles().len(), 13);
        let middle = map.piles()[12].bounds().center();
        for (i, pile) in map.piles()[..12].iter().enumerate() {
            let hour = std::f32::consts::TAU * (i + 1) as f32 / 12.;
            let out = (pile.cards[0].center() - middle).normalize();
            assert!(out.dot(vec2(hour.sin(), -hour.cos())) > 0.9, "pile {i}");
            assert_eq!(pile.angle.abs() > 0.01, (i + 1) % 6 != 0, "pile {i}");
        }
    }

    #[test]
    fn the_map_does_not_depend_on_the_window() {
        use solgame_app::board::{extra_height, set_extra_height, set_visible_span, visible_span};
        for key in ["clock", "klondike-one", "spider-four", "golf"] {
            let Some(v) = SpecGame::from_key(key) else {
                panic!("{key}")
            };
            let nominal = Map::opening(v).unwrap().bounds();
            set_visible_span(-300., 1600.);
            set_extra_height(400.);
            let wide = Map::opening(v).unwrap().bounds();
            let kept = (visible_span(), extra_height());
            set_visible_span(0., 1000.);
            set_extra_height(0.);
            assert_eq!(nominal, wide, "{key}");
            assert_eq!(kept, ((-300., 1600.), 400.));
        }
    }

    #[test]
    fn clipping_cuts_turned_cards_at_the_edge() {
        let clip = Rect::new(0., 0., 10., 10.);
        let card = Rect::new(2., 2., 4., 6.);
        assert_eq!(clipped(&dial::corners(card, 0.), clip).len(), 4);
        assert!(clipped(&dial::corners(card.offset(vec2(0., 20.)), 0.5), clip).is_empty());
        let cut = clipped(&dial::corners(card.offset(vec2(0., 5.)), 0.5), clip);
        assert!(cut.len() >= 3);
        assert!(cut.iter().all(|p| p.y <= 10.001 && p.y >= 0.));
    }

    #[test]
    fn whitehead_text_describes_the_strip_in_order() {
        let map = Map::opening(SpecGame::from_key("whitehead").unwrap()).unwrap();
        assert_eq!(
            map.description(),
            "Top from left — Stock, Waste, Foundations (4) · Bottom — Tableau (7)"
        );
    }

    #[test]
    fn previews_only_label_present_zones() {
        for &v in SpecGame::all().iter() {
            if let Some(map) = Map::opening(v) {
                for Pile { role, cards, .. } in map.piles {
                    assert!(v.spec().first_of(role).is_some(), "{v:?} {role:?}");
                    assert!(cards.iter().all(|r| r.w > 0. && r.h > 0.));
                }
            }
        }
    }

    #[test]
    fn opening_maps_follow_the_game_zones() {
        use ZoneRole::*;
        for (v, roles) in [
            (
                SpecGame::from_key("whitehead").unwrap(),
                vec![Stock, Waste, Foundation, Tableau],
            ),
            (
                crate::spider_spec("freecell"),
                vec![Cell, Foundation, Tableau],
            ),
            (
                SpecGame::from_key("pyramid").unwrap(),
                vec![Stock, Waste, Discard, Pyramid],
            ),
        ] {
            let map = Map::opening(v).unwrap();
            let key = map.key();
            assert_eq!(key.len(), roles.len());
            for role in roles {
                assert!(key.iter().any(|(r, _)| *r == role));
                assert_eq!(
                    map.piles.iter().filter(|p| p.role == role).count(),
                    v.spec().zones_of(role).len()
                );
            }
        }
    }
}
