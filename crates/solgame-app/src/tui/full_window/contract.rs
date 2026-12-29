//! Shared full-GUI terminal contracts, independent of OS window handles,
//! sockets, native keycodes and the game's own logic. This first slice keeps
//! the existing Linux adapter and MQFP1 transport; direct event injection and
//! further native backends are separate platform work.
use ratatui::crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers, MouseEventKind};
use ratatui::layout::Rect;
use ratatui_image::FontSize;
use std::{io, process::ExitStatus};
use terminal_image::RgbaImage;

pub(super) type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub(super) const MAX_W: u16 = solgame_app::platform::PRIVATE_GUI_MAX_WIDTH;
pub(super) const MAX_H: u16 = solgame_app::platform::PRIVATE_GUI_MAX_HEIGHT;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Projection {
    pub(super) cells: Rect,
    pub(super) pixels: (u16, u16),
}
impl Projection {
    pub(super) fn initial(area: Rect, font: FontSize) -> Option<Self> {
        if area.width < 48
            || area.height < 12
            || !(4..=256).contains(&font.width)
            || !(6..=256).contains(&font.height)
        {
            return None;
        }
        let width = f64::from(area.width) * f64::from(font.width);
        let height = f64::from(area.height) * f64::from(font.height);
        let scale = (f64::from(MAX_W) / width)
            .min(f64::from(MAX_H) / height)
            .min(1.0);
        let pixels = (
            (width * scale).floor().max(1.0) as u16,
            (height * scale).floor().max(1.0) as u16,
        );
        // Pixel/cell boundaries must permit nonempty dirty rectangles.
        // On very large terminal grids, clamp resolution rather than silently
        // discard pane area. Extremely narrow/short virtual windows cannot
        // support readable Solgame chrome and instead get resize guidance.
        if pixels.0 < area.width || pixels.1 < area.height || pixels.0 < 192 || pixels.1 < 72 {
            return None;
        }
        Some(Self {
            cells: area,
            pixels,
        })
    }
    /// Reproduce the original 1280×960 centered, Unicode-placeholder
    /// full frame; intentionally smaller but known working on large terminals.
    pub(super) fn baseline(area: Rect, font: FontSize) -> Option<Self> {
        const MAX_CELLS: u16 = 200; // below Kitty's finite placeholder table
        if !(4..=256).contains(&font.width) || !(6..=256).contains(&font.height) {
            return None;
        }
        let w = area.width.min(1280 / font.width).min(MAX_CELLS);
        let h = area.height.min(960 / font.height).min(MAX_CELLS);
        if w < 48 || h < 12 {
            return None;
        }
        let cells = Rect::new(
            area.x + (area.width - w) / 2,
            area.y + (area.height - h) / 2,
            w,
            h,
        );
        Some(Self {
            cells,
            pixels: (cells.width * font.width, cells.height * font.height),
        })
    }
    pub(super) fn point(self, x: u16, y: u16) -> Option<(i16, i16)> {
        if !self.cells.contains((x, y).into()) {
            return None;
        }
        let project = |at: u16, start: u16, cells: u16, pixels: u16| {
            ((u32::from(at - start) * 2 + 1) * u32::from(pixels) / (2 * u32::from(cells))) as i16
        };
        Some((
            project(x, self.cells.x, self.cells.width, self.pixels.0),
            project(y, self.cells.y, self.cells.height, self.pixels.1),
        ))
    }
}

/// Four-byte packed pixel layouts, defined by channel and row order rather
/// than their producer. Keep native bytes unchanged until a tile changes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PixelLayout {
    BgrxTopDown,
    XrgbTopDown,
    RgbaBottomUp,
}

pub(super) struct RawFrame {
    size: (u16, u16),
    layout: PixelLayout,
    bytes: Vec<u8>,
}
impl RawFrame {
    /// One colour all over, as before the window has drawn anything.
    pub fn is_blank(&self) -> bool {
        let first = self.bytes.get(..4);
        self.bytes.chunks(4).all(|pixel| Some(pixel) == first)
    }
    pub fn new(size: (u16, u16), layout: PixelLayout, bytes: Vec<u8>) -> Result<Self> {
        let length = packed_length(u32::from(size.0), u32::from(size.1));
        if length != Some(bytes.len()) {
            return Err("unexpected private frame dimensions or pixel stride".into());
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
    #[cfg(test)]
    pub(super) fn bytes_mut(&mut self) -> &mut [u8] {
        &mut self.bytes
    }
    fn row(&self, tile: Rect, y: u16) -> &[u8] {
        // GL reads bottom-up; BGRX/XRGB rows are top-down. Keep both
        // raw without a full-frame conversion or copying/flipping.
        let y = if self.layout == PixelLayout::RgbaBottomUp {
            self.size.1 - 1 - y
        } else {
            y
        };
        let start = (usize::from(y) * usize::from(self.size.0) + usize::from(tile.x)) * 4;
        &self.bytes[start..start + usize::from(tile.width) * 4]
    }
    fn rgb(&self, p: [u8; 4]) -> [u8; 3] {
        match self.layout {
            PixelLayout::BgrxTopDown => [p[2], p[1], p[0]],
            PixelLayout::XrgbTopDown => [p[1], p[2], p[3]],
            PixelLayout::RgbaBottomUp => [p[0], p[1], p[2]],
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
        RgbaImage::from_raw(tile.width.into(), tile.height.into(), bytes).unwrap_or_default()
    }
}

/// Portable semantic input. Crossterm's key/button enums describe the
/// terminal vocabulary, not a platform keycode or a serialised wire format.
/// Native backends choose their own delivery, key mapping and pacing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct KeyStroke {
    pub(super) code: KeyCode,
    pub(super) modifiers: KeyModifiers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PointerInput {
    pub(super) kind: MouseEventKind,
    pub(super) at: (i16, i16),
    pub(super) modifiers: KeyModifiers,
}

/// Inputs which must retain their order until the native backend dispatches
/// them. Pointer positions are already in the current virtual framebuffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum QueuedInput {
    Key(KeyStroke),
    Pointer(PointerInput),
}
impl QueuedInput {
    /// Whether the same again soon is a held key or a wheel. Not digits: a
    /// pasted deal number may have three alike.
    pub(super) fn repeats(&self) -> bool {
        match self {
            Self::Key(key) => !matches!(key.code, KeyCode::Char('0'..='9')),
            Self::Pointer(pointer) => matches!(
                pointer.kind,
                MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum VirtualInput {
    Action(QueuedInput),
    Focus(bool),
    ProjectionChanged,
    Outside,
}
impl VirtualInput {
    pub(super) fn project(event: Event, projection: Projection) -> Option<Self> {
        Some(match event {
            Event::FocusLost => Self::Focus(false),
            Event::FocusGained => Self::Focus(true),
            Event::Resize(..) => Self::ProjectionChanged,
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                Self::Action(QueuedInput::Key(KeyStroke {
                    code: key.code,
                    modifiers: key.modifiers,
                }))
            }
            Event::Mouse(mouse) => match projection.point(mouse.column, mouse.row) {
                Some(at) => Self::Action(QueuedInput::Pointer(PointerInput {
                    kind: mouse.kind,
                    at,
                    modifiers: mouse.modifiers,
                })),
                None => Self::Outside,
            },
            _ => return None,
        })
    }
}

/// A full GUI session owns rendering and input state; the terminal only
/// projects, forwards events and presents frames. No game/controller methods.
pub(super) trait FrameSource {
    /// None when the window has not drawn a new frame yet.
    fn capture(&self) -> Result<Option<RawFrame>>;
}
pub(super) trait InputSink {
    fn event(&mut self, input: VirtualInput) -> Result<()>;
    fn tick(&mut self) -> Result<()>;
    fn cancel(&mut self) -> Result<()>;
}
pub(super) trait OffscreenSession: FrameSource + InputSink {
    fn resize(&mut self, pixels: (u16, u16)) -> Result<()>;
    fn focus(&mut self, focused: bool) -> Result<()>;
    fn exit_status(&mut self) -> io::Result<Option<ExitStatus>>;
    fn shutdown(&mut self);
}
pub(super) trait FrameOutput {
    fn present(&mut self, image: RawFrame, projection: Projection) -> Result<()>;
}

/// V1's RGBA frame header, shared independently of the transport. The
/// authenticated Linux socket continues using the exact same MQFP1 wire.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct FrameHeader {
    pub(super) size: (u16, u16),
    pub(super) length: usize,
}

fn packed_length(width: u32, height: u32) -> Option<usize> {
    if width == 0 || height == 0 || width > u32::from(MAX_W) || height > u32::from(MAX_H) {
        return None;
    }
    usize::try_from(width.checked_mul(height)?.checked_mul(4)?).ok()
}

impl FrameHeader {
    pub(super) fn decode(header: [u8; 16]) -> Result<Self> {
        if &header[..4] != b"RGBA" {
            return Err("private GPU pixel protocol mismatch".into());
        }
        let (words, _) = header.as_chunks::<4>();
        let [_, width, height, length] = [0, 1, 2, 3].map(|at| u32::from_le_bytes(words[at]));
        let expected = packed_length(width, height)
            .filter(|&n| n == length as usize)
            .ok_or("private GPU frame exceeds bounded dimensions")?;
        Ok(Self {
            size: (width as u16, height as u16),
            length: expected,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::crossterm::event::{KeyEvent, MouseButton, MouseEvent};

    #[test]
    fn v1_header_rejects_bad_dimensions_or_length_before_allocation() {
        let header = |magic: &[u8; 4], w: u32, h: u32, len: u32| {
            let mut wire = [0; 16];
            wire[..4].copy_from_slice(magic);
            wire[4..8].copy_from_slice(&w.to_le_bytes());
            wire[8..12].copy_from_slice(&h.to_le_bytes());
            wire[12..].copy_from_slice(&len.to_le_bytes());
            wire
        };
        let largest = u32::from(MAX_W) * u32::from(MAX_H) * 4;
        assert_eq!(
            FrameHeader::decode(header(b"RGBA", MAX_W.into(), MAX_H.into(), largest)).unwrap(),
            FrameHeader {
                size: (MAX_W, MAX_H),
                length: largest as usize,
            }
        );
        for malformed in [
            header(b"BGRA", 2, 1, 8),
            header(b"RGBA", 0, 1, 0),
            header(b"RGBA", 1, 0, 0),
            header(b"RGBA", 2, 1, 7),
            header(b"RGBA", u32::from(MAX_W) + 1, 1, 4 * (u32::from(MAX_W) + 1)),
            header(b"RGBA", 1, u32::from(MAX_H) + 1, 4 * (u32::from(MAX_H) + 1)),
            header(b"RGBA", u32::MAX, u32::MAX, 4),
        ] {
            assert!(FrameHeader::decode(malformed).is_err());
        }
        assert!(RawFrame::new((0, 1), PixelLayout::RgbaBottomUp, vec![]).is_err());
        assert!(RawFrame::new((MAX_W + 1, 1), PixelLayout::RgbaBottomUp, vec![]).is_err());
    }

    #[test]
    fn input_projection_retains_drag_edges_and_their_distinct_pixel_positions() {
        let projection = Projection {
            cells: Rect::new(4, 3, 10, 4),
            pixels: (100, 80),
        };
        let mouse = |kind, column, row| {
            Event::Mouse(MouseEvent {
                kind,
                column,
                row,
                modifiers: KeyModifiers::SHIFT,
            })
        };
        let button = MouseButton::Left;
        let events = [
            mouse(MouseEventKind::Down(button), 4, 3),
            mouse(MouseEventKind::Drag(button), 8, 5),
            mouse(MouseEventKind::Drag(button), 4, 3),
            mouse(MouseEventKind::Up(button), 5, 4),
        ];
        let mapped: Vec<_> = events
            .into_iter()
            .filter_map(|input| VirtualInput::project(input, projection))
            .collect();
        let pointer = |kind, at| {
            VirtualInput::Action(QueuedInput::Pointer(PointerInput {
                kind,
                at,
                modifiers: KeyModifiers::SHIFT,
            }))
        };
        assert_eq!(
            mapped,
            [
                pointer(MouseEventKind::Down(button), (5, 10)),
                pointer(MouseEventKind::Drag(button), (45, 50)),
                pointer(MouseEventKind::Drag(button), (5, 10)),
                pointer(MouseEventKind::Up(button), (15, 30)),
            ]
        );
        assert_eq!(
            VirtualInput::project(mouse(MouseEventKind::Up(button), 3, 3), projection),
            Some(VirtualInput::Outside)
        );
    }

    #[test]
    fn key_repeat_and_focus_keep_existing_semantics() {
        let projection = Projection {
            cells: Rect::new(0, 0, 10, 4),
            pixels: (100, 80),
        };
        let modifiers = KeyModifiers::CONTROL | KeyModifiers::ALT;
        let code = KeyCode::Char('q');
        let stroke = Some(VirtualInput::Action(QueuedInput::Key(KeyStroke {
            code,
            modifiers,
        })));
        for kind in [KeyEventKind::Press, KeyEventKind::Repeat] {
            assert_eq!(
                VirtualInput::project(
                    Event::Key(KeyEvent::new_with_kind(code, modifiers, kind)),
                    projection,
                ),
                stroke
            );
        }
        assert_eq!(
            VirtualInput::project(
                Event::Key(KeyEvent::new_with_kind(
                    code,
                    modifiers,
                    KeyEventKind::Release
                )),
                projection,
            ),
            None
        );
        assert_eq!(
            VirtualInput::project(Event::FocusLost, projection),
            Some(VirtualInput::Focus(false))
        );
        assert_eq!(
            VirtualInput::project(Event::FocusGained, projection),
            Some(VirtualInput::Focus(true))
        );
        assert_eq!(
            VirtualInput::project(Event::Resize(20, 10), projection),
            Some(VirtualInput::ProjectionChanged)
        );
    }
}
