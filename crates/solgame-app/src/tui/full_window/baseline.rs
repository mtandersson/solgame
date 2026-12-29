//! Known-good original Unicode-placeholder full-frame transport. Keep this
//! available for diagnosis and automatic fallback before the GUI event loop.
use super::{kitty, Projection, RawFrame, Result};
use ratatui::{
    layout::{Rect, Size},
    DefaultTerminal,
};
use ratatui_image::{
    protocol::{kitty::Kitty, Protocol},
    Image,
};
use std::io::{self, Write};
use terminal_image::DynamicImage;

pub(super) struct BaselineOutput {
    ids: [u32; 2],
    active: Option<usize>,
    live: [bool; 2],
    previous: Option<(Projection, RawFrame)>,
}
impl BaselineOutput {
    pub fn new(base: u32) -> Self {
        Self {
            ids: [
                base.max(1),
                if base == u32::MAX { 1 } else { base.max(1) + 1 },
            ],
            active: None,
            live: [false; 2],
            previous: None,
        }
    }
    pub fn ready(&self) -> bool {
        self.previous.is_some()
    }
    pub fn present(
        &mut self,
        terminal: &mut DefaultTerminal,
        frame: RawFrame,
        projection: Projection,
    ) -> Result<super::tiles::Update> {
        if frame.size() != projection.pixels {
            return Err("diagnostic frame dimensions differ from input projection".into());
        }
        let area = Rect::new(0, 0, projection.pixels.0, projection.pixels.1);
        if self
            .previous
            .as_ref()
            .is_some_and(|(p, old)| *p == projection && !frame.differs(old, area))
        {
            return Ok(super::tiles::Update {
                tiles: 0,
                total_tiles: 1,
                bytes: 0,
            });
        }
        let image = frame.rgba(area);
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        z.write_all(image.as_raw())?;
        let encoded = z.finish()?.len().div_ceil(3) * 4;
        if encoded > 8_000_000 {
            return Err("diagnostic full frame exceeds wire budget".into());
        }
        if self
            .previous
            .as_ref()
            .is_none_or(|(p, _)| p.cells != projection.cells)
        {
            self.clear()?;
            super::clear_screen(terminal)?;
        }
        let next = self.active.map_or(0, |i| 1 - i);
        let proto = Protocol::Kitty(Kitty::new(
            DynamicImage::ImageRgba8(image),
            Size::new(projection.cells.width, projection.cells.height),
            self.ids[next],
            false,
            true,
            false,
        )?);
        self.live[next] = true;
        terminal.draw(|f| f.render_widget(Image::new(&proto), projection.cells))?;
        if let Some(old) = self.active.replace(next) {
            self.delete(old)?;
        }
        self.previous = Some((projection, frame));
        Ok(super::tiles::Update {
            tiles: 1,
            total_tiles: 1,
            bytes: encoded,
        })
    }
    fn delete(&mut self, i: usize) -> io::Result<()> {
        if self.live[i] {
            let mut out = io::stdout().lock();
            out.write_all(kitty::delete(self.ids[i]).as_bytes())?;
            out.flush()?;
            self.live[i] = false;
        }
        Ok(())
    }
    pub fn clear(&mut self) -> io::Result<()> {
        self.previous = None;
        self.active = None;
        self.delete(0)?;
        self.delete(1)
    }
}
impl Drop for BaselineOutput {
    fn drop(&mut self) {
        let _ = self.clear();
    }
}
