//! Lossless cell-aligned dirty tiles for the full GUI. Compare the native
//! X11 BGRX bytes before converting/compressing, keep each unchanged image
//! resident, and edit all changed rectangles of the stable bounded root bands in one
//! synchronized batch. There is no image-ID or placement swap during play.
use super::{ImageOrder, Projection, Result};
use crate::tui::graphics::{
    drag::{put_with_quiet, upload, upload_with_quiet, Placement},
    kitty_delete,
};
use ratatui::layout::Rect;
use std::io::{self, Write};
use terminal_image::RgbaImage;

const TILE_PX: u16 = 384;
// Herdr 0.9.5 limits native exports to 16 MiB per image, and its inline
// transaction budget can reject an otherwise ACKed single near-4K image.
// Keep each root under 8 MiB raw, leaving ample headroom. Multiple roots
// preserve the full native pixel dimensions and remain independently editable.
const MAX_ROOT_PIXELS: u32 = 1_900_000;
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
#[derive(Clone, Copy, PartialEq, Eq)]
enum PixelLayout {
    X11(ImageOrder),
    GpuRgbaBottomUp,
}

pub(super) struct RawFrame {
    size: (u16, u16),
    layout: PixelLayout,
    bytes: Vec<u8>,
}
impl RawFrame {
    pub fn new(size: (u16, u16), order: ImageOrder, bytes: Vec<u8>) -> Result<Self> {
        Self::with_layout(size, PixelLayout::X11(order), bytes)
    }
    pub fn new_gpu(size: (u16, u16), bytes: Vec<u8>) -> Result<Self> {
        Self::with_layout(size, PixelLayout::GpuRgbaBottomUp, bytes)
    }
    fn with_layout(size: (u16, u16), layout: PixelLayout, bytes: Vec<u8>) -> Result<Self> {
        if bytes.len() != usize::from(size.0) * usize::from(size.1) * 4 {
            return Err("unexpected private X11 pixel stride".into());
        }
        Ok(Self {
            size,
            layout,
            bytes,
        })
    }
    pub(super) fn size(&self) -> (u16, u16) {
        self.size
    }
    fn row(&self, tile: Rect, y: u16) -> &[u8] {
        // OpenGL reads bottom-up; native X11 rows are top-down. Keep both
        // raw without a full-frame conversion or copying/flipping.
        let y = if self.layout == PixelLayout::GpuRgbaBottomUp {
            self.size.1 - 1 - y
        } else {
            y
        };
        let start = (usize::from(y) * usize::from(self.size.0) + usize::from(tile.x)) * 4;
        &self.bytes[start..start + usize::from(tile.width) * 4]
    }
    fn rgb(&self, p: [u8; 4]) -> [u8; 3] {
        match self.layout {
            PixelLayout::X11(ImageOrder::LSB_FIRST) => [p[2], p[1], p[0]],
            PixelLayout::X11(_) => [p[1], p[2], p[3]],
            PixelLayout::GpuRgbaBottomUp => [p[0], p[1], p[2]],
        }
    }
    pub fn differs(&self, old: &Self, tile: Rect) -> bool {
        if self.size != old.size || self.layout != old.layout {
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
    pub(super) fn rgba(&self, tile: Rect) -> RgbaImage {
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

/// Partition into horizontal root bands at exact cell boundaries. Each
/// band is a separate image, but their pixels tile the same GUI framebuffer.
fn root_bands(p: Projection) -> Vec<Tile> {
    let (w, h) = p.pixels;
    let max_height = MAX_ROOT_PIXELS / u32::from(w);
    let at = |r: u16| (u32::from(r) * u32::from(h) / u32::from(p.cells.height)) as u16;
    let mut bands = Vec::new();
    let mut start = 0;
    while start < p.cells.height {
        let mut end = start + 1;
        while end < p.cells.height && u32::from(at(end + 1) - at(start)) <= max_height {
            end += 1;
        }
        let y = at(start);
        let height = at(end) - y;
        bands.push(Tile {
            cells: Rect::new(p.cells.x, p.cells.y + start, p.cells.width, end - start),
            pixels: Rect::new(0, y, w, height),
        });
        start = end;
    }
    bands
}
fn owned_id(base: u32, index: usize) -> u32 {
    ((u64::from(base.max(1)) - 1 + index as u64) % u64::from(u32::MAX) + 1) as u32
}
struct RootBand {
    id: u32,
    bounds: Tile,
    live: bool,
    tiles: Vec<Tile>,
}
impl RootBand {
    fn new(id: u32, bounds: Tile) -> Self {
        let mut tiles = grid(Projection {
            cells: bounds.cells,
            pixels: (bounds.pixels.width, bounds.pixels.height),
        });
        for tile in &mut tiles {
            tile.pixels.x += bounds.pixels.x;
            tile.pixels.y += bounds.pixels.y;
        }
        Self {
            id,
            bounds,
            live: false,
            tiles,
        }
    }
    fn local(&self, rect: Rect) -> Rect {
        Rect::new(
            rect.x - self.bounds.pixels.x,
            rect.y - self.bounds.pixels.y,
            rect.width,
            rect.height,
        )
    }
}

/// All root images remain stable while drawing. Geometry changes are the
/// only operations that invalidate their placements.
pub(super) struct TiledOutput {
    base: u32,
    roots: Vec<RootBand>,
    previous: Option<(Projection, RawFrame)>,
}
impl TiledOutput {
    pub fn new(id: u32) -> Self {
        Self {
            base: id.max(1),
            roots: Vec::new(),
            previous: None,
        }
    }
    pub fn ready(&self) -> bool {
        self.previous.is_some()
    }
    pub fn present_checked(
        &mut self,
        out: &mut impl Write,
        frame: RawFrame,
        projection: Projection,
    ) -> Result<Update> {
        self.initial(out, frame, projection, true)
    }
    fn initial(
        &mut self,
        out: &mut impl Write,
        frame: RawFrame,
        projection: Projection,
        checked: bool,
    ) -> Result<Update> {
        if frame.size != projection.pixels {
            return Err("GUI frame dimensions differ from input projection".into());
        }
        self.clear(out)?;
        self.roots = root_bands(projection)
            .into_iter()
            .enumerate()
            .map(|(i, bounds)| RootBand::new(owned_id(self.base, i), bounds))
            .collect();
        let quiet = if checked { 0 } else { 2 };
        let mut bytes = 0;
        for band in &mut self.roots {
            let rect = band.bounds.pixels;
            if u32::from(rect.width) * u32::from(rect.height) > MAX_ROOT_PIXELS {
                return Err("GUI root band exceeds the bounded native export size".into());
            }
            let encoded = upload_with_quiet(&frame.rgba(rect), band.id, true, quiet)?;
            // Each band is bounded by the raw native file budget even if the
            // terminal's exporter decompresses it; never send a single huge root.
            band.live = true;
            out.write_all(&encoded)?;
            out.flush()?;
            bytes += encoded.len();
            if checked && !wait_reply(band.id, ReplyKind::Upload)? {
                return Err("terminal rejected GUI root upload".into());
            }
            let mut batch = BEGIN_SYNC.to_vec();
            put_with_quiet(
                &mut batch,
                band.id,
                1,
                0,
                Placement {
                    area: band.bounds.cells,
                    offset: (0, 0),
                    pixels: (u32::from(rect.width), u32::from(rect.height)),
                },
                quiet,
            )?;
            batch.extend(END_SYNC);
            Self::send_batch(out, &batch)?;
            bytes += batch.len();
            if checked && !wait_reply(band.id, ReplyKind::Placement)? {
                return Err("terminal rejected GUI root placement".into());
            }
        }
        let total = self.roots.iter().map(|b| b.tiles.len()).sum();
        self.previous = Some((projection, frame));
        Ok(Update {
            tiles: total,
            total_tiles: total,
            bytes,
        })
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
            return self.initial(out, frame, projection, false);
        }
        let total = self.roots.iter().map(|b| b.tiles.len()).sum();
        let mut batch = BEGIN_SYNC.to_vec();
        let mut changed = 0;
        for band in &self.roots {
            for tile in &band.tiles {
                if self
                    .previous
                    .as_ref()
                    .is_some_and(|(_, old)| !frame.differs(old, tile.pixels))
                {
                    continue;
                }
                let encoded = edit(
                    &frame.rgba(tile.pixels),
                    band.id,
                    band.local(tile.pixels),
                    2,
                )?;
                if encoded.len() > MAX_TILE_WIRE {
                    return Err("one dirty GUI tile exceeds the bounded wire size".into());
                }
                changed += 1;
                batch.extend(encoded);
            }
        }
        if changed == 0 {
            return Ok(Update {
                tiles: 0,
                total_tiles: total,
                bytes: 0,
            });
        }
        batch.extend(END_SYNC);
        Self::send_batch(out, &batch)?;
        self.previous = Some((projection, frame));
        Ok(Update {
            tiles: changed,
            total_tiles: total,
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
        for band in &mut self.roots {
            if band.live {
                out.write_all(kitty_delete(band.id).as_bytes())?;
                band.live = false;
            }
        }
        out.flush()?;
        self.roots.clear();
        Ok(())
    }
}
impl Drop for TiledOutput {
    fn drop(&mut self) {
        let _ = self.clear(&mut io::stdout().lock());
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReplyKind {
    Edit,
    Upload,
    Placement,
}
fn wait_reply(id: u32, kind: ReplyKind) -> io::Result<bool> {
    use rustix::event::{poll, PollFd, PollFlags};
    use std::{
        os::fd::AsFd,
        time::{Duration, Instant},
    };
    let stdin = io::stdin();
    let fd = stdin.as_fd();
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut received = Vec::new();
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() || received.len() >= 8192 {
            return Ok(false);
        }
        let mut fds = [PollFd::new(&fd, PollFlags::IN)];
        if poll(&mut fds, remaining.as_millis().max(1) as i32)? == 0
            || !fds[0].revents().contains(PollFlags::IN)
        {
            return Ok(false);
        }
        let mut bytes = [0u8; 256];
        let count = rustix::io::read(fd, &mut bytes)?;
        if count == 0 {
            return Ok(false);
        }
        received.extend_from_slice(&bytes[..count]);
        if let Some(ok) = reply(&received, id, kind) {
            return Ok(ok);
        }
    }
}
// Probe with a distinct ID before any terminal event reader or GUI startup.
pub(super) fn probe(base: u32) -> io::Result<bool> {
    let id = base.checked_sub(1).filter(|v| *v != 0).unwrap_or(u32::MAX);
    struct Clear(u32);
    impl Drop for Clear {
        fn drop(&mut self) {
            let mut out = io::stdout().lock();
            let _ = out.write_all(kitty_delete(self.0).as_bytes());
            let _ = out.flush();
        }
    }
    let _owned = Clear(id);
    let root = RgbaImage::from_pixel(2, 2, terminal_image::Rgba([1, 2, 3, 255]));
    {
        let mut out = io::stdout().lock();
        out.write_all(&upload(&root, id, true)?)?;
        let patch = RgbaImage::from_pixel(1, 1, terminal_image::Rgba([4, 5, 6, 255]));
        out.write_all(&edit(&patch, id, Rect::new(0, 0, 1, 1), 0)?)?;
        out.flush()?;
    }
    wait_reply(id, ReplyKind::Edit)
}
fn reply(mut bytes: &[u8], id: u32, kind: ReplyKind) -> Option<bool> {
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
        if !has_id {
            continue;
        }
        let ok = &payload[separator + 1..] == b"OK";
        if !ok {
            return Some(false);
        }
        let correct = match kind {
            ReplyKind::Edit => header.split(',').any(|kv| kv == "r=1"),
            ReplyKind::Placement => header.split(',').any(|kv| kv == "p=1"),
            ReplyKind::Upload => !header
                .split(',')
                .any(|kv| kv.starts_with("r=") || kv.starts_with("p=")),
        };
        if correct {
            return Some(true);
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
    fn large_native_pane_is_split_into_safe_cell_aligned_roots() {
        let p = Projection {
            cells: Rect::new(0, 0, 259, 76),
            pixels: (3624, 2160),
        };
        let bands = root_bands(p);
        assert!(bands.len() >= 4 && bands.len() <= 6);
        let mut y = 0;
        let mut row = 0;
        for band in bands {
            assert_eq!(band.pixels.y, y);
            assert_eq!(band.cells.y, row);
            assert_eq!(band.pixels.width, p.pixels.0);
            assert_eq!(band.cells.width, p.cells.width);
            assert!(
                u32::from(band.pixels.width) * u32::from(band.pixels.height) <= MAX_ROOT_PIXELS
            );
            let root = RootBand::new(7, band);
            for tile in root.tiles.iter() {
                let local = root.local(tile.pixels);
                assert!(local.right() <= band.pixels.width && local.bottom() <= band.pixels.height);
            }
            y += band.pixels.height;
            row += band.cells.height;
        }
        assert_eq!((y, row), (p.pixels.1, p.cells.height));
        assert_eq!(owned_id(u32::MAX, 0), u32::MAX);
        assert_eq!(owned_id(u32::MAX, 1), 1);
    }
    #[test]
    fn dirty_patch_after_band_boundary_targets_that_root_only() {
        let p = Projection {
            cells: Rect::new(0, 0, 190, 55),
            pixels: (1900, 1100),
        };
        let bands = root_bands(p);
        assert_eq!(bands.len(), 2);
        let mut output = TiledOutput::new(100);
        let mut wire = Vec::new();
        let initial = frame(1900, 1100, ImageOrder::LSB_FIRST, [0, 0, 1, 0]);
        output.present(&mut wire, initial, p).unwrap();
        let text = String::from_utf8_lossy(&wire);
        assert!(text.contains("a=p,q=2,i=100,") && text.contains("a=p,q=2,i=101,"));
        let mut changed = frame(1900, 1100, ImageOrder::LSB_FIRST, [0, 0, 1, 0]);
        changed.bytes[usize::from(bands[1].pixels.y) * 1900 * 4] = 255;
        wire.clear();
        assert_eq!(output.present(&mut wire, changed, p).unwrap().tiles, 1);
        let text = String::from_utf8_lossy(&wire);
        assert!(text.contains("a=f,q=2,i=101,r=1,X=1,f=32,t=d,o=z,x=0,y=0,"));
        assert!(!text.contains("i=100,"));
        wire.clear();
        output.clear(&mut wire).unwrap();
        assert_eq!(
            wire,
            [kitty_delete(100).as_bytes(), kitty_delete(101).as_bytes()].concat()
        );
    }
    #[test]
    fn gpu_rgba_rows_are_read_top_down_without_full_frame_flip() {
        // GPU row 0 is bottom, row 1 is top; alpha does not affect output.
        let frame = RawFrame::new_gpu((1, 2), vec![10, 20, 30, 0, 40, 50, 60, 128]).unwrap();
        assert_eq!(
            frame.rgba(Rect::new(0, 0, 1, 2)).as_raw(),
            &[40, 50, 60, 255, 10, 20, 30, 255]
        );
        let changed = RawFrame::new_gpu((1, 2), vec![10, 20, 31, 255, 40, 50, 60, 0]).unwrap();
        assert!(!frame.differs(&changed, Rect::new(0, 0, 1, 1)));
        assert!(frame.differs(&changed, Rect::new(0, 1, 1, 1)));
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
        assert_eq!(
            reply(b"\x1b_Gi=42;OK\x1b\\", 42, ReplyKind::Upload),
            Some(true)
        );
        assert_eq!(
            reply(b"\x1b_Gi=42,p=1;OK\x1b\\", 42, ReplyKind::Placement),
            Some(true)
        );
        assert_eq!(
            reply(b"\x1b_Gi=42;OK\x1b\\", 42, ReplyKind::Placement),
            None
        );
        assert_eq!(
            reply(b"\x1b_Gi=42,r=1;OK\x1b\\", 42, ReplyKind::Edit),
            Some(true)
        );
        assert_eq!(
            reply(b"\x1b_Gr=1,i=42;EINVAL bad edit\x1b\\", 42, ReplyKind::Edit),
            Some(false)
        );
        for other in [
            b"\x1b_Gi=42,r=1;OK".as_slice(),
            b"\x1b_Gi=42;OK\x1b\\",
            b"\x1b_Gi=41,r=1;OK\x1b\\",
        ] {
            assert_eq!(reply(other, 42, ReplyKind::Edit), None);
        }
    }
}
