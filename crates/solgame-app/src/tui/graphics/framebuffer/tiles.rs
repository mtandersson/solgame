//! Lossless cell-aligned dirty tiles for the full GUI. Compare the native
//! X11 BGRX bytes before converting/compressing, keep each unchanged image
//! resident, and edit all changed rectangles of the same root image in one
//! synchronized batch. There is no image-ID or placement swap during play.
use super::{ImageOrder, Projection, Result};
use crate::tui::graphics::{
    drag::{put, upload, Placement},
    kitty_delete,
};
use ratatui::layout::Rect;
use std::io::{self, Write};
use terminal_image::RgbaImage;

const TILE_PX: u16 = 384;
const MAX_TILE_WIRE: usize = 4_000_000;
const BEGIN_SYNC: &[u8] = b"\x1b[?2026h";
const END_SYNC: &[u8] = b"\x1b[?2026l";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Tile {
    pub cells: Rect,
    /// Coordinates inside the private GUI's actual framebuffer.
    pub pixels: Rect,
}

pub(super) fn grid(projection: Projection) -> Vec<Tile> {
    let area = projection.cells;
    let (w, h) = projection.pixels;
    let nx = w.div_ceil(TILE_PX).min(area.width);
    let ny = h.div_ceil(TILE_PX).min(area.height);
    let boundary = |i: u16, count: u16, extent: u16| {
        (u32::from(i) * u32::from(extent) / u32::from(count)) as u16
    };
    let mut tiles = Vec::with_capacity(usize::from(nx) * usize::from(ny));
    for iy in 0..ny {
        let cy = boundary(iy, ny, area.height);
        let cb = boundary(iy + 1, ny, area.height);
        let py = boundary(cy, area.height, h);
        let pb = boundary(cb, area.height, h);
        for ix in 0..nx {
            let cx = boundary(ix, nx, area.width);
            let cr = boundary(ix + 1, nx, area.width);
            let px = boundary(cx, area.width, w);
            let pr = boundary(cr, area.width, w);
            tiles.push(Tile {
                cells: Rect::new(area.x + cx, area.y + cy, cr - cx, cb - cy),
                pixels: Rect::new(px, py, pr - px, pb - py),
            });
        }
    }
    tiles
}

/// Xvfb's verified 24-bit RGB visual has 32-bit padded pixels, with
/// B,G,R,X on little endian and X,R,G,B on big endian. Keeping those bytes
/// unchanged avoids converting millions of untouched pixels every frame.
pub(super) struct RawFrame {
    size: (u16, u16),
    order: ImageOrder,
    bytes: Vec<u8>,
}
impl RawFrame {
    pub fn new(size: (u16, u16), order: ImageOrder, bytes: Vec<u8>) -> Result<Self> {
        if bytes.len() != usize::from(size.0) * usize::from(size.1) * 4 {
            return Err("unexpected private X11 pixel stride".into());
        }
        Ok(Self { size, order, bytes })
    }
    fn row(&self, tile: Rect, y: u16) -> &[u8] {
        let start = (usize::from(y) * usize::from(self.size.0) + usize::from(tile.x)) * 4;
        &self.bytes[start..start + usize::from(tile.width) * 4]
    }
    fn rgb(&self, p: [u8; 4]) -> [u8; 3] {
        if self.order == ImageOrder::LSB_FIRST {
            [p[2], p[1], p[0]]
        } else {
            [p[1], p[2], p[3]]
        }
    }
    pub fn differs(&self, old: &Self, tile: Rect) -> bool {
        if self.size != old.size || self.order != old.order {
            return true;
        }
        (tile.top()..tile.bottom()).any(|y| {
            let row = self.row(tile, y);
            let old = old.row(tile, y);
            // Fast path: normal Xvfb padding is stable. Padding is not visible;
            // if only those bytes differ the image is still identical.
            row != old
                && row
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(old.as_chunks::<4>().0)
                    .any(|(&a, &b)| self.rgb(a) != self.rgb(b))
        })
    }
    fn rgba(&self, tile: Rect) -> RgbaImage {
        let mut bytes = Vec::with_capacity(usize::from(tile.width) * usize::from(tile.height) * 4);
        for y in tile.top()..tile.bottom() {
            for &p in self.row(tile, y).as_chunks::<4>().0 {
                let [r, g, b] = self.rgb(p);
                bytes.extend_from_slice(&[r, g, b, 255]);
            }
        }
        RgbaImage::from_raw(tile.width.into(), tile.height.into(), bytes).expect("exact tile bytes")
    }
}

#[derive(Default, Debug)]
pub(super) struct Update {
    pub tiles: usize,
    pub total_tiles: usize,
    pub bytes: usize,
}

// Kitty's animation protocol allows editing an existing frame. r=1 edits
// the root frame; X=1 replaces its pixels rather than alpha-compositing. Keep
// the original image/placement ID every time, including ordinary dragging.
// The explicit action is repeated on continuation chunks.
fn edit(image: &RgbaImage, id: u32, at: Rect, quiet: u8) -> io::Result<Vec<u8>> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(image.as_raw())?;
    let compressed = encoder.finish()?;
    let chunks = compressed.chunks(3072);
    let count = chunks.len();
    let mut result = Vec::new();
    for (n, chunk) in chunks.enumerate() {
        write!(result, "\x1b_Ga=f,q={quiet},")?;
        if n == 0 {
            write!(
                result,
                "i={id},r=1,X=1,f=32,t=d,o=z,x={},y={},s={},v={},",
                at.x,
                at.y,
                image.width(),
                image.height()
            )?;
        }
        write!(
            result,
            "m={};{}\x1b\\",
            u8::from(n + 1 < count),
            base64_simd::STANDARD.encode_to_string(chunk)
        )?;
    }
    Ok(result)
}

/// Own the one visible image; a live root is never replaced during drawing.
/// Resize is the only operation that invalidates projection and placement.
pub(super) struct TiledOutput {
    id: u32,
    tiles: Vec<Tile>,
    live: bool,
    previous: Option<(Projection, RawFrame)>,
}
impl TiledOutput {
    pub fn new(id: u32) -> Self {
        Self {
            id: id.max(1),
            tiles: Vec::new(),
            live: false,
            previous: None,
        }
    }
    pub fn ready(&self) -> bool {
        self.previous.is_some()
    }
    pub fn present(
        &mut self,
        out: &mut impl Write,
        frame: RawFrame,
        projection: Projection,
    ) -> Result<Update> {
        if frame.size != projection.pixels {
            return Err("GUI frame dimensions differ from input projection".into());
        }
        if self.previous.as_ref().is_none_or(|(p, _)| *p != projection) {
            self.clear(out)?;
            self.tiles = grid(projection);
            let area = Rect::new(0, 0, frame.size.0, frame.size.1);
            let encoded = upload(&frame.rgba(area), self.id, true)?;
            // A maximum 4K RGBA frame is < 34MB raw and < 46MB base64
            // including zlib framing; do not retain an unbounded update queue.
            if encoded.len() > 48_000_000 {
                return Err("initial GUI frame exceeds wire budget".into());
            }
            self.live = true; // also clean up a partially written upload
            out.write_all(&encoded)?;
            out.flush()?;
            let mut batch = BEGIN_SYNC.to_vec();
            put(
                &mut batch,
                self.id,
                1,
                0,
                Placement {
                    area: projection.cells,
                    offset: (0, 0),
                    pixels: (u32::from(frame.size.0), u32::from(frame.size.1)),
                },
            )?;
            batch.extend(END_SYNC);
            Self::send_batch(out, &batch)?;
            self.previous = Some((projection, frame));
            return Ok(Update {
                tiles: self.tiles.len(),
                total_tiles: self.tiles.len(),
                bytes: encoded.len() + batch.len(),
            });
        }
        let mut batch = BEGIN_SYNC.to_vec();
        let mut changed = 0;
        for tile in &self.tiles {
            if self
                .previous
                .as_ref()
                .is_some_and(|(_, old)| !frame.differs(old, tile.pixels))
            {
                continue;
            }
            let encoded = edit(&frame.rgba(tile.pixels), self.id, tile.pixels, 2)?;
            if encoded.len() > MAX_TILE_WIRE {
                return Err("one dirty GUI tile exceeds the bounded wire size".into());
            }
            changed += 1;
            batch.extend(encoded);
        }
        if changed == 0 {
            return Ok(Update {
                tiles: 0,
                total_tiles: self.tiles.len(),
                bytes: 0,
            });
        }
        batch.extend(END_SYNC);
        // All compression completed before beginning the synchronized update,
        // so no terminal time is spent waiting for CPU encoding.
        Self::send_batch(out, &batch)?;
        self.previous = Some((projection, frame));
        Ok(Update {
            tiles: changed,
            total_tiles: self.tiles.len(),
            bytes: batch.len(),
        })
    }
    fn send_batch(out: &mut impl Write, batch: &[u8]) -> io::Result<()> {
        if let Err(error) = out.write_all(batch).and_then(|()| out.flush()) {
            let _ = out.write_all(END_SYNC);
            let _ = out.flush();
            return Err(error);
        }
        Ok(())
    }
    pub fn clear(&mut self, out: &mut impl Write) -> io::Result<()> {
        self.previous = None;
        if self.live {
            out.write_all(kitty_delete(self.id).as_bytes())?;
            out.flush()?;
            self.live = false;
        }
        self.tiles.clear();
        Ok(())
    }
}
impl Drop for TiledOutput {
    fn drop(&mut self) {
        let _ = self.clear(&mut io::stdout().lock());
    }
}

// Probe the very operation we rely on, not a brand string or version. The
// tiny image is never placed, and the same owned ID is removed in every
// outcome. Read directly with a deadline BEFORE the terminal event reader.
pub(super) fn probe(id: u32) -> io::Result<bool> {
    use rustix::event::{poll, PollFd, PollFlags};
    use std::{
        os::fd::AsFd,
        time::{Duration, Instant},
    };
    let mut image = TiledOutput::new(id);
    let root = RgbaImage::from_pixel(2, 2, terminal_image::Rgba([1, 2, 3, 255]));
    {
        let mut out = io::stdout().lock();
        image.live = true;
        out.write_all(&upload(&root, id, true)?)?;
        let patch = RgbaImage::from_pixel(1, 1, terminal_image::Rgba([4, 5, 6, 255]));
        out.write_all(&edit(&patch, id, Rect::new(0, 0, 1, 1), 0)?)?;
        out.flush()?;
    }
    let stdin = io::stdin();
    let fd = stdin.as_fd();
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut received = Vec::new();
    let success = loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() || received.len() >= 8192 {
            break false;
        }
        let mut fds = [PollFd::new(&fd, PollFlags::IN)];
        if poll(&mut fds, remaining.as_millis().max(1) as i32)? == 0 {
            break false;
        }
        if !fds[0].revents().contains(PollFlags::IN) {
            break false;
        }
        let mut bytes = [0u8; 256];
        let count = rustix::io::read(&fd, &mut bytes)?;
        if count == 0 {
            break false;
        }
        received.extend_from_slice(&bytes[..count]);
        if edit_reply(&received, id).is_some_and(|ok| ok) {
            break true;
        }
        if edit_reply(&received, id) == Some(false) {
            break false;
        }
    };
    image.clear(&mut io::stdout().lock())?;
    Ok(success)
}

fn edit_reply(mut bytes: &[u8], id: u32) -> Option<bool> {
    // Reply order is not specified; accept only the owned image, frame 1,
    // a complete APC and explicit OK. Ignore unrelated terminal replies.
    while let Some(start) = bytes.windows(3).position(|v| v == b"\x1b_G") {
        bytes = &bytes[start + 3..];
        let end = bytes.windows(2).position(|v| v == b"\x1b\\")?;
        let payload = &bytes[..end];
        bytes = &bytes[end + 2..];
        let Some(separator) = payload.iter().position(|&b| b == b';') else {
            continue;
        };
        let Ok(header) = std::str::from_utf8(&payload[..separator]) else {
            continue;
        };
        let has_id = header
            .split(',')
            .any(|kv| kv.strip_prefix("i=").and_then(|v| v.parse::<u32>().ok()) == Some(id));
        if has_id && header.split(',').any(|kv| kv == "r=1") {
            return Some(&payload[separator + 1..] == b"OK");
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(w: u16, h: u16, order: ImageOrder, fill: [u8; 4]) -> RawFrame {
        RawFrame::new((w, h), order, fill.repeat(usize::from(w) * usize::from(h))).unwrap()
    }
    #[test]
    fn grid_tiles_cover_every_pixel_and_cell_once_even_with_odd_scales() {
        let p = Projection {
            cells: Rect::new(4, 2, 231, 63),
            pixels: (2281, 1197),
        };
        let tiles = grid(p);
        assert!(tiles.len() <= 60);
        let mut seen = vec![0u8; usize::from(p.pixels.0) * usize::from(p.pixels.1)];
        let mut cells = vec![0u8; usize::from(p.cells.width) * usize::from(p.cells.height)];
        for tile in tiles {
            for y in tile.pixels.top()..tile.pixels.bottom() {
                for x in tile.pixels.left()..tile.pixels.right() {
                    seen[usize::from(y) * usize::from(p.pixels.0) + usize::from(x)] += 1;
                }
            }
            for y in tile.cells.top()..tile.cells.bottom() {
                for x in tile.cells.left()..tile.cells.right() {
                    cells[usize::from(y - p.cells.y) * usize::from(p.cells.width)
                        + usize::from(x - p.cells.x)] += 1;
                }
            }
        }
        assert!(seen.into_iter().all(|n| n == 1));
        assert!(cells.into_iter().all(|n| n == 1));
    }
    #[test]
    fn x11_raw_bytes_convert_only_the_requested_tile_and_ignore_padding() {
        for (order, a, b) in [
            (
                ImageOrder::LSB_FIRST,
                [0x11, 0x22, 0x33, 0],
                [0x11, 0x22, 0x33, 127],
            ),
            (
                ImageOrder::MSB_FIRST,
                [0, 0x33, 0x22, 0x11],
                [127, 0x33, 0x22, 0x11],
            ),
        ] {
            let first = frame(3, 2, order, a);
            let second = frame(3, 2, order, b);
            let tile = Rect::new(1, 1, 1, 1);
            assert!(!first.differs(&second, tile));
            assert_eq!(first.rgba(tile).as_raw(), &[0x33, 0x22, 0x11, 255]);
            let mut third = second;
            let at = (3 + 1) * 4;
            third.bytes[at + 2] ^= 0x80;
            assert!(first.differs(&third, tile));
            assert!(!first.differs(&third, Rect::new(0, 0, 1, 1)));
        }
        assert!(RawFrame::new((1, 1), ImageOrder::LSB_FIRST, vec![1, 2, 3]).is_err());
    }
    #[test]
    fn only_dirty_rectangles_edit_one_stable_placed_root() {
        let p = Projection {
            cells: Rect::new(0, 0, 80, 20),
            pixels: (800, 400),
        };
        let mut output = TiledOutput::new(42);
        let mut wire = Vec::new();
        let first = frame(800, 400, ImageOrder::LSB_FIRST, [0, 0, 1, 0]);
        let initial = output.present(&mut wire, first, p).unwrap();
        assert_eq!(initial.tiles, grid(p).len());
        assert_eq!(initial.bytes, wire.len());
        let initial = String::from_utf8_lossy(&wire);
        assert!(initial.contains("a=t,i=42,"));
        assert!(initial.contains("a=p,q=2,i=42,"));
        let mutated = frame(800, 400, ImageOrder::LSB_FIRST, [0, 0, 1, 0]);
        wire.clear();
        assert_eq!(output.present(&mut wire, mutated, p).unwrap().tiles, 0);
        assert!(wire.is_empty());
        let mut mutated = frame(800, 400, ImageOrder::LSB_FIRST, [0, 0, 1, 0]);
        mutated.bytes[0] = 255;
        wire.clear();
        let update = output.present(&mut wire, mutated, p).unwrap();
        assert_eq!(update.tiles, 1);
        let tile = grid(p)[0].pixels;
        let text = String::from_utf8_lossy(&wire);
        assert!(text.starts_with("\x1b[?2026h"));
        assert!(text.contains(&format!(
            "a=f,q=2,i=42,r=1,X=1,f=32,t=d,o=z,x=0,y=0,s={},v={},",
            tile.width, tile.height
        )));
        assert!(text.ends_with("\x1b[?2026l"));
        assert!(!text.contains("a=d,") && !text.contains("a=p,") && !text.contains("a=t,"));
        wire.clear();
        output.clear(&mut wire).unwrap();
        assert!(!output.ready());
        assert_eq!(wire, kitty_delete(42).into_bytes());
    }
    #[test]
    fn probe_reply_requires_complete_ack_for_the_owned_root_frame() {
        assert_eq!(edit_reply(b"\x1b_Gi=42,r=1;OK\x1b\\", 42), Some(true));
        assert_eq!(
            edit_reply(b"\x1b_Gr=1,i=42;EINVAL bad edit\x1b\\", 42),
            Some(false)
        );
        for other in [
            b"\x1b_Gi=42,r=1;OK".as_slice(),
            b"\x1b_Gi=42;OK\x1b\\",
            b"\x1b_Gi=41,r=1;OK\x1b\\",
        ] {
            assert_eq!(edit_reply(other, 42), None);
        }
    }
}
