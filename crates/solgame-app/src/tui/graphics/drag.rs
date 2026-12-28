//! A separate, transparent Kitty image for the carried cards. The opaque
//! board stays in the terminal; moving a placement is a few dozen bytes,
//! rather than encoding and transmitting the entire table for every cell.
use super::{
    compose_on, kitty_delete, mark_color, outline, Art, DragPreview, Look, Picture, MAX_PIXELS,
};
use crate::tui::board::{HELD, HINT};
use ratatui::layout::Rect;
use ratatui_image::FontSize;
use solgame_app::generic_table::Spot;
use std::io::{self, Write};
use terminal_image::{Rgba, RgbaImage};

/// Snapshot of only the cards already visible on the base board, clipped to
/// the original viewport. The source remains in place until the engine accepts
/// the drop. Never access the rule engine or concealed card faces here.
fn sprite(board: &Picture, drag: DragPreview) -> Option<Picture> {
    let mut cards: Vec<_> = board
        .cards
        .iter()
        .filter(|card| drag.carries(card.spot) && card.look != Look::Empty)
        .filter(|card| {
            card.x < i32::from(board.area.width)
                && card.y < i32::from(board.area.height)
                && card.x + board.width > 0
                && card.y + board.height > 0
        })
        .cloned()
        .collect();
    let left = cards.iter().map(|card| card.x).min()?.max(0);
    let top = cards.iter().map(|card| card.y).min()?.max(0);
    let right = cards
        .iter()
        .map(|card| card.x + board.width)
        .max()?
        .min(i32::from(board.area.width));
    let bottom = cards
        .iter()
        .map(|card| card.y + board.height)
        .max()?
        .min(i32::from(board.area.height));
    for card in &mut cards {
        card.x -= left;
        card.y -= top;
        card.mark = Some(HELD);
    }
    Some(Picture {
        area: Rect::new(
            board.area.x + u16::try_from(left).ok()?,
            board.area.y + u16::try_from(top).ok()?,
            u16::try_from(right - left).ok()?,
            u16::try_from(bottom - top).ok()?,
        ),
        width: board.width,
        height: board.height,
        cards,
    })
}

/// The part of the sprite visible within the same board viewport, at a
/// terminal cell coordinate. Kitty's source rectangle is in image pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Placement {
    pub(super) area: Rect,
    pub(super) offset: (u32, u32),
    pub(super) pixels: (u32, u32),
}

fn placement(source: Rect, viewport: Rect, drag: DragPreview, font: FontSize) -> Option<Placement> {
    let x = i32::from(source.x) + i32::from(drag.pointer.0) - i32::from(drag.origin.0);
    let y = i32::from(source.y) + i32::from(drag.pointer.1) - i32::from(drag.origin.1);
    let left = x.max(i32::from(viewport.x));
    let top = y.max(i32::from(viewport.y));
    let right = (x + i32::from(source.width)).min(i32::from(viewport.right()));
    let bottom = (y + i32::from(source.height)).min(i32::from(viewport.bottom()));
    if left >= right || top >= bottom {
        return None;
    }
    let area = Rect::new(
        left as u16,
        top as u16,
        (right - left) as u16,
        (bottom - top) as u16,
    );
    let (fw, fh) = (u32::from(font.width), u32::from(font.height));
    Some(Placement {
        area,
        offset: ((left - x) as u32 * fw, (top - y) as u32 * fh),
        pixels: (u32::from(area.width) * fw, u32::from(area.height) * fh),
    })
}

pub(super) fn upload(image: &RgbaImage, id: u32, compress: bool) -> io::Result<Vec<u8>> {
    upload_with_quiet(image, id, compress, 2)
}
pub(super) fn upload_with_quiet(
    image: &RgbaImage,
    id: u32,
    compress: bool,
    quiet: u8,
) -> io::Result<Vec<u8>> {
    let (width, height) = image.dimensions();
    let bytes = if compress {
        let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder.write_all(image.as_raw())?;
        encoder.finish()?
    } else {
        image.as_raw().clone()
    };
    let chunks = bytes.chunks(3072); // 4096 base64 chars per APC
    let n = chunks.len();
    let mut out = Vec::new();
    for (i, chunk) in chunks.enumerate() {
        write!(out, "\x1b_Gq={quiet},")?;
        if i == 0 {
            write!(out, "a=t,i={id},f=32,t=d,s={width},v={height},")?;
            if compress {
                write!(out, "o=z,")?;
            }
        }
        write!(
            out,
            "m={};{}\x1b\\",
            u8::from(i + 1 < n),
            base64_simd::STANDARD.encode_to_string(chunk)
        )?;
    }
    Ok(out)
}

pub(super) fn put(
    out: &mut impl Write,
    id: u32,
    placement_id: u8,
    z: u8,
    p: Placement,
) -> io::Result<()> {
    put_with_quiet(out, id, placement_id, z, p, 2)
}
pub(super) fn put_with_quiet(
    out: &mut impl Write,
    id: u32,
    placement_id: u8,
    z: u8,
    p: Placement,
    quiet: u8,
) -> io::Result<()> {
    // The pair of image and placement IDs is stable: a new put replaces the
    // old placement. Explicit cursor save/restore and C=1 avoid moving text.
    write!(out,"\x1b7\x1b[{};{}H\x1b_Ga=p,q={quiet},i={id},p={placement_id},C=1,z={z},x={},y={},w={},h={},c={},r={};\x1b\\\x1b8",
        u32::from(p.area.y)+1,u32::from(p.area.x)+1,p.offset.0,p.offset.1,p.pixels.0,p.pixels.1,p.area.width,p.area.height)
}

struct Sprite {
    gesture: DragPreview,
    area: Rect,
    encoded: Vec<u8>,
    target_offset: Option<u32>,
}

/// Two independently owned image IDs, one for the unchanged base image and
/// one for this ephemeral drag image. Deletes never address other images.
pub(super) struct KittyDrag {
    id: u32,
    sprite: Option<Sprite>,
    desired: Option<Placement>,
    placed: Option<Placement>,
    desired_target: Option<Placement>,
    placed_target: Option<Placement>,
    sent: bool,
    stale: bool,
}

impl KittyDrag {
    pub(super) fn new(base_id: u32) -> Self {
        Self {
            id: base_id.wrapping_add(1).max(1),
            sprite: None,
            desired: None,
            placed: None,
            desired_target: None,
            placed_target: None,
            sent: false,
            stale: false,
        }
    }

    pub(super) fn reset(&mut self) {
        self.sprite = None;
        self.desired = None;
        self.desired_target = None;
        self.stale = self.sent;
    }

    pub(super) fn prepare(
        &mut self,
        board: &Picture,
        font: FontSize,
        art: &mut Art,
        drag: Option<DragPreview>,
        target: Option<Spot>,
        compress: bool,
    ) {
        let Some(drag) = drag else {
            self.reset();
            return;
        };
        let gesture = DragPreview {
            pointer: drag.origin,
            ..drag
        };
        if self
            .sprite
            .as_ref()
            .is_none_or(|sprite| sprite.gesture != gesture)
        {
            self.reset();
            let Some(picture) = sprite(board, drag) else {
                return;
            };
            let Some(mut image) = compose_on(&picture, font, art, Rgba([0, 0, 0, 0])) else {
                return;
            };
            // Store a transparent target border beside the held stack in the
            // same upload. A second cropped placement can move independently.
            let (cw, ch) = (
                board.width as u32 * u32::from(font.width),
                board.height as u32 * u32::from(font.height),
            );
            let (w, h) = (image.width(), image.height().max(ch));
            let target_offset = (w
                .checked_add(cw)
                .and_then(|width| width.checked_mul(h))
                .is_some_and(|pixels| pixels <= MAX_PIXELS))
            .then_some(w);
            if let Some(x) = target_offset {
                let mut atlas = RgbaImage::new(w + cw, h);
                terminal_image::imageops::overlay(&mut atlas, &image, 0, 0);
                if art.shared {
                    use solgame_app::{
                        card_scene::{Mark, Node, Surface},
                        geometry::Rect,
                    };
                    if art
                        .paint(
                            &mut atlas,
                            Node::new(
                                Rect::new(x as f32, 0., cw as f32, ch as f32),
                                Surface::Mark(Mark::Hint),
                            ),
                        )
                        .is_none()
                    {
                        return;
                    }
                } else {
                    outline(
                        &mut atlas,
                        i64::from(x),
                        0,
                        cw,
                        ch,
                        mark_color(HINT),
                        i64::from((u32::from(font.width) / 4).max(1)),
                    );
                }
                image = atlas;
            }
            let Ok(encoded) = upload(&image, self.id, compress) else {
                return;
            };
            self.sprite = Some(Sprite {
                gesture,
                area: picture.area,
                encoded,
                target_offset,
            });
        }
        self.desired = self
            .sprite
            .as_ref()
            .and_then(|sprite| placement(sprite.area, board.area, drag, font));
        self.desired_target = self.sprite.as_ref().and_then(|sprite| {
            let offset = sprite.target_offset?;
            let spot = target.filter(|to| to.zone != drag.zone)?;
            let card = board.cards.iter().rev().find(|card| card.spot == spot)?;
            // Crop the target border at the viewport, with signed card coordinates.
            let left = card.x.max(0);
            let top = card.y.max(0);
            let right = (card.x + board.width).min(i32::from(board.area.width));
            let bottom = (card.y + board.height).min(i32::from(board.area.height));
            if left >= right || top >= bottom {
                return None;
            }
            let (fw, fh) = (u32::from(font.width), u32::from(font.height));
            let area = Rect::new(
                board.area.x + left as u16,
                board.area.y + top as u16,
                (right - left) as u16,
                (bottom - top) as u16,
            );
            Some(Placement {
                area,
                offset: (
                    offset + (left - card.x) as u32 * fw,
                    (top - card.y) as u32 * fh,
                ),
                pixels: (u32::from(area.width) * fw, u32::from(area.height) * fh),
            })
        });
    }

    /// Remove outdated imagery before the board redraw. Visible sprite data
    /// stays uploaded when temporarily clipped entirely outside the viewport.
    pub(super) fn before_draw(&mut self, out: &mut impl Write) -> io::Result<()> {
        if self.stale {
            write!(out, "{}", kitty_delete(self.id))?;
            self.sent = false;
            self.stale = false;
            self.placed = None;
            self.placed_target = None;
            out.flush()?;
        } else {
            for (desired, placed, p) in [
                (self.desired, &mut self.placed, 1),
                (self.desired_target, &mut self.placed_target, 2),
            ] {
                if desired.is_none() && placed.take().is_some() {
                    write!(out, "\x1b_Ga=d,d=i,i={},p={p},q=2\x1b\\", self.id)?;
                    out.flush()?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn after_draw(&mut self, out: &mut impl Write) -> io::Result<()> {
        let Some(sprite) = &self.sprite else {
            return Ok(());
        };
        if self.desired.is_none() && self.desired_target.is_none() {
            return Ok(());
        }
        if !self.sent {
            // Track ownership before attempting output, to clean up partial uploads.
            self.sent = true;
            out.write_all(&sprite.encoded)?;
        }
        for (desired, placed, p, z) in [
            (self.desired_target, &mut self.placed_target, 2, 1),
            (self.desired, &mut self.placed, 1, 2),
        ] {
            if let Some(desired) = desired.filter(|desired| Some(*desired) != *placed) {
                put(out, self.id, p, z, desired)?;
                *placed = Some(desired);
            }
        }
        out.flush()?;
        Ok(())
    }

    /// A terminal clear/exit invalidates the wire image, not the pending
    /// snapshot. After a clear the next frame can upload the desired sprite.
    pub(super) fn erase(&mut self, out: &mut impl Write) -> io::Result<()> {
        if self.sent {
            write!(out, "{}", kitty_delete(self.id))?;
            out.flush()?;
        }
        self.sent = false;
        self.placed = None;
        self.placed_target = None;
        self.stale = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::board::Visual;
    use solgame_core::{engine::ZoneId, Card, Rank, Suit};

    fn sample() -> (Picture, DragPreview, Spot) {
        let source = ZoneId(0);
        let to = Spot {
            zone: ZoneId(1),
            index: 0,
        };
        let face = Card {
            rank: Rank::Ace,
            suit: Suit::Spades,
        };
        let board = Picture {
            area: Rect::new(5, 2, 70, 30),
            width: 5,
            height: 4,
            cards: vec![
                Visual {
                    spot: Spot {
                        zone: source,
                        index: 0,
                    },
                    x: 8,
                    y: 4,
                    look: Look::Back(1),
                    empty_card: None,
                    label: String::new(),
                    mark: None,
                },
                Visual {
                    spot: Spot {
                        zone: source,
                        index: 1,
                    },
                    x: 8,
                    y: 5,
                    look: Look::Face(face),
                    empty_card: None,
                    label: String::new(),
                    mark: None,
                },
                Visual {
                    spot: Spot {
                        zone: source,
                        index: 2,
                    },
                    x: 8,
                    y: 6,
                    look: Look::Face(face),
                    empty_card: None,
                    label: String::new(),
                    mark: None,
                },
                Visual {
                    spot: to,
                    x: 28,
                    y: 6,
                    look: Look::Empty,
                    empty_card: None,
                    label: String::new(),
                    mark: None,
                },
            ],
        };
        let drag = DragPreview {
            zone: source,
            first: 1,
            last: 2,
            origin: (14, 8),
            pointer: (31, 9),
        };
        (board, drag, to)
    }

    #[test]
    fn held_sprite_contains_only_carried_visible_cards_and_has_transparent_corners() {
        let (board, drag, _) = sample();
        let picture = sprite(&board, drag).unwrap();
        assert_eq!(picture.area, Rect::new(13, 7, 5, 5));
        assert_eq!(picture.cards.len(), 2);
        assert!(picture
            .cards
            .iter()
            .all(|card| matches!(card.look, Look::Face(_)) && card.mark == Some(HELD)));
        assert_eq!((picture.cards[0].x, picture.cards[0].y), (0, 0));
        assert_eq!((picture.cards[1].x, picture.cards[1].y), (0, 1));
        let image = compose_on(
            &picture,
            FontSize::new(8, 16),
            &mut Art::default(),
            Rgba([0, 0, 0, 0]),
        )
        .unwrap();
        assert_eq!(image.dimensions(), (40, 80));
        // Alpha remains bounded by the card sprite. All transparent pixels,
        // if artwork/outline leave any, are transparent rather than felt.
        assert!(!image.pixels().any(|pixel| *pixel == super::super::FELT));
    }

    #[test]
    fn placement_clips_each_edge_in_cell_and_pixel_coordinates() {
        let (board, mut drag, _) = sample();
        let font = FontSize::new(8, 16);
        let origin = Rect::new(13, 7, 5, 5);
        drag.pointer = (0, 0);
        let top_left = placement(origin, board.area, drag, font);
        assert!(top_left.is_none(), "outside viewport");
        drag.pointer = (7, 5);
        let clipped = placement(origin, board.area, drag, font).unwrap();
        assert_eq!(clipped.area, Rect::new(6, 4, 5, 5));
        assert_eq!(clipped.offset, (0, 0));
        drag.pointer = (3, 2);
        let clipped = placement(origin, board.area, drag, font).unwrap();
        assert_eq!(clipped.area, Rect::new(5, 2, 2, 4));
        assert_eq!(clipped.offset, (24, 16));
        assert_eq!(clipped.pixels, (16, 64));
        drag.pointer = (75, 30);
        let clipped = placement(origin, board.area, drag, font).unwrap();
        assert_eq!(clipped.area, Rect::new(74, 29, 1, 3));
        assert_eq!(clipped.offset, (0, 0));
        assert_eq!(clipped.pixels, (8, 48));
    }

    #[test]
    fn one_upload_moves_both_placements_and_cleans_only_owned_image() {
        for shared in [false, true] {
            check_kitty_placement(shared);
        }
    }

    fn check_kitty_placement(shared: bool) {
        let (board, mut drag, target) = sample();
        let font = FontSize::new(8, 16);
        let mut art = Art {
            shared,
            ..Art::default()
        };
        let mut layer = KittyDrag::new(42);
        let mut wire = Vec::new();
        layer.prepare(&board, font, &mut art, Some(drag), Some(target), true);
        layer.before_draw(&mut wire).unwrap();
        layer.after_draw(&mut wire).unwrap();
        let first = String::from_utf8(std::mem::take(&mut wire)).unwrap();
        assert!(first.contains("a=t,i=43,f=32"));
        assert!(first.contains("a=p,q=2,i=43,p=1,C=1,z=2"));
        assert!(first.contains("a=p,q=2,i=43,p=2,C=1,z=1"));
        drag.pointer.1 += 2;
        layer.prepare(&board, font, &mut art, Some(drag), Some(target), true);
        layer.before_draw(&mut wire).unwrap();
        layer.after_draw(&mut wire).unwrap();
        let moved = String::from_utf8(std::mem::take(&mut wire)).unwrap();
        assert!(!moved.contains("a=t,"));
        assert!(!moved.contains("p=2,"));
        assert!(moved.contains("a=p,q=2,i=43,p=1"));
        assert!(moved.len() < 160, "sprite movement must be constant-size");
        eprintln!(
            "shared={shared}: initial Kitty upload/placements {} B, move {} B",
            first.len(),
            moved.len()
        );
        layer.prepare(&board, font, &mut art, Some(drag), Some(target), true);
        layer.before_draw(&mut wire).unwrap();
        layer.after_draw(&mut wire).unwrap();
        assert!(wire.is_empty(), "unchanged placement should not write");
        drag.pointer = (0, 0);
        layer.prepare(&board, font, &mut art, Some(drag), None, true);
        layer.before_draw(&mut wire).unwrap();
        layer.after_draw(&mut wire).unwrap();
        let hidden = String::from_utf8(std::mem::take(&mut wire)).unwrap();
        assert!(hidden.contains("d=i,i=43,p=1"));
        assert!(hidden.contains("d=i,i=43,p=2"));
        assert!(!hidden.contains("d=I"));
        drag.pointer = (31, 9);
        layer.prepare(&board, font, &mut art, Some(drag), Some(target), true);
        layer.before_draw(&mut wire).unwrap();
        layer.after_draw(&mut wire).unwrap();
        let back = String::from_utf8(std::mem::take(&mut wire)).unwrap();
        assert!(back.contains("a=p"));
        assert!(!back.contains("a=t,"));
        layer.reset();
        layer.before_draw(&mut wire).unwrap();
        assert_eq!(
            String::from_utf8(std::mem::take(&mut wire)).unwrap(),
            kitty_delete(43)
        );
        layer.erase(&mut wire).unwrap();
        assert!(wire.is_empty());
    }
}
