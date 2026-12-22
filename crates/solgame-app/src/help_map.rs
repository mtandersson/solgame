//! Opening geometry only. Neither live state nor card identities enter Help.
use crate::{
    art::{centered, plate, rgb, words},
    variant::Variant,
};
use macroquad::prelude::*;
use solgame_app::{board::BoardLayout, generic_board::GenericBoard, pyramid_board};
use solgame_core::engine::{registry, ZoneRole};

pub struct Map {
    piles: Vec<(ZoneRole, Vec<Rect>)>,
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
    pub fn opening(variant: Variant) -> Option<Self> {
        use ZoneRole::*;
        let game = registry::lookup_str(variant.spec().id.as_str())?
            .start(0)
            .ok()?;
        // A pyramid also maps its removed pile, which starts with no outline.
        if pyramid_board::layout(game.spec()).is_some() {
            let mut piles = vec![
                (Stock, vec![pyramid_board::stock_rect()]),
                (Waste, vec![pyramid_board::waste_rect()]),
                (Discard, vec![pyramid_board::removed_rect()]),
            ];
            piles.extend(pyramid_board::pyramid_rects().map(|(_, r)| (Pyramid, vec![r])));
            return Some(Self { piles });
        }
        let layout = match variant {
            Variant::SpiderOneSuit | Variant::SpiderTwoSuit | Variant::SpiderFourSuit => {
                BoardLayout::SPIDER
            }
            Variant::Spiderette => BoardLayout::SPIDERETTE,
            Variant::EightOff => BoardLayout::EIGHT_OFF,
            Variant::Seahaven => BoardLayout::SEAHAVEN,
            Variant::FreeCell | Variant::Bakers => BoardLayout::FREECELL,
            Variant::Spec(_) => GenericBoard::layout_for_game(&game),
            _ => BoardLayout::KLONDIKE,
        };
        let board = GenericBoard::new(&game, layout);
        let mut piles = Vec::new();
        for zone in board.draw_order(&game) {
            let role = game.spec().zones[zone.index()].role;
            let slot = board.slot(zone)?;
            let mut cards = board.card_rects(&game, zone);
            cards.dedup();
            if cards.is_empty() {
                if !board.shows_empty(&game, zone) {
                    continue;
                }
                cards.push(slot);
            }
            piles.push((role, cards));
        }
        (!piles.is_empty()).then_some(Self { piles })
    }

    fn key(&self) -> Vec<(ZoneRole, String)> {
        let mut roles = Vec::new();
        for (role, _) in &self.piles {
            if !roles.contains(role) {
                roles.push(*role);
            }
        }
        roles
            .into_iter()
            .map(|role| {
                let n = self.piles.iter().filter(|(r, _)| *r == role).count();
                let name = label(role);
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

    fn bounds(&self) -> Rect {
        self.piles
            .iter()
            .flat_map(|(_, cards)| cards.iter().copied())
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
                .filter(|(r, _)| *r == role)
                .flat_map(|(_, cards)| cards.iter().copied())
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
        for (_, cards) in &self.piles {
            for &r in cards {
                if let Some(card) = project(r).intersect(clip) {
                    draw_rectangle(card.x, card.y, card.w, card.h, rgb(0xbde2d3));
                    if card.w > 2. && card.h > 2. {
                        draw_rectangle(
                            card.x + 1.,
                            card.y + 1.,
                            card.w - 2.,
                            card.h - 2.,
                            rgb(0x327366),
                        );
                    }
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
            let (_, cards) = self.piles.iter().find(|(r, _)| r == role).unwrap();
            let anchor = project(*cards.last().unwrap()).center();
            let mut p = anchor;
            for delta in [0., 22., -22., 44., -44.] {
                let candidate = anchor + vec2(0., delta);
                if candidate.y >= area.y + 10.
                    && candidate.y <= area.bottom() - 10.
                    && badges.iter().all(|other| other.distance(candidate) > 20.)
                {
                    p = candidate;
                    break;
                }
            }
            if p != anchor && clip.contains(anchor) && clip.contains(p) {
                draw_line(anchor.x, anchor.y, p.x, p.y, 1.5, rgb(0xffdb87));
            }
            badges.push(p);
            badge(p, i + 1);
            let x = area.right() - 153.;
            let y = area.center().y + (i as f32 - (key.len() - 1) as f32 / 2.) * 23.;
            badge(vec2(x, y), i + 1);
            if y - 10. >= clip.y && y + 10. <= clip.bottom() {
                let size = (16. * 128. / crate::art::text_width(name, 16.))
                    .min(16.)
                    .floor();
                words(name, x + 15., y + 5., size, WHITE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whitehead_text_describes_the_strip_in_order() {
        let map = Map::opening(Variant::Whitehead).unwrap();
        assert_eq!(
            map.description(),
            "Top from left — Stock, Waste, Foundations (4) · Bottom — Tableau (7)"
        );
    }

    #[test]
    fn previews_only_label_present_zones() {
        for &v in crate::variant::VARIANTS.iter() {
            if let Some(map) = Map::opening(v) {
                for (role, cards) in map.piles {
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
            (Variant::Whitehead, vec![Stock, Waste, Foundation, Tableau]),
            (Variant::FreeCell, vec![Cell, Foundation, Tableau]),
            (
                Variant::from_favorite_key("pyramid").unwrap(),
                vec![Stock, Waste, Discard, Pyramid],
            ),
        ] {
            let map = Map::opening(v).unwrap();
            let key = map.key();
            assert_eq!(key.len(), roles.len());
            for role in roles {
                assert!(key.iter().any(|(r, _)| *r == role));
                assert_eq!(
                    map.piles.iter().filter(|(r, _)| *r == role).count(),
                    v.spec().zones_of(role).len()
                );
            }
        }
    }
}
