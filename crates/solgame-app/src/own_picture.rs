//! The player's own pictures for the table and the card back (#893). A chosen
//! picture is copied, smaller, into Solgame's settings folder, so the original
//! may move. It waits in memory until Options is closed with OK.
use crate::{
    appearance::{atomic_save, user_config},
    art::{plate, rgb},
};
use image::{imageops::FilterType, DynamicImage, Rgb, RgbImage, RgbaImage};
use macroquad::prelude::*;
use resvg::{tiny_skia, usvg};
use solgame_app::files as fs;
use std::io::Read as _;
use std::{
    cell::{Cell, RefCell},
    io::Cursor,
    mem::ManuallyDrop,
    rc::Rc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Table,
    Back,
}

/// How the picture lies on a table of another shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fit {
    #[default]
    Fill,
    Whole,
    Tiles,
}

impl Fit {
    pub const ALL: [Self; 3] = [Self::Fill, Self::Whole, Self::Tiles];
    /// The word in the settings file and the name on screen.
    const fn metadata(self) -> (&'static str, &'static str) {
        match self {
            Self::Fill => ("fill", "Fill"),
            Self::Whole => ("whole", "Whole"),
            Self::Tiles => ("tiles", "Tiles"),
        }
    }
    pub const fn key(self) -> &'static str {
        self.metadata().0
    }
    pub const fn label(self) -> &'static str {
        self.metadata().1
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|fit| fit.key() == key)
    }
}

/// Steps of darkness over the table picture, in percent.
pub const SHADES: [u8; 5] = [0, 20, 40, 60, 80];

/// How the table picture is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Showing {
    pub fit: Fit,
    pub shade: u8,
}

impl Default for Showing {
    fn default() -> Self {
        Self {
            fit: Fit::Fill,
            shade: 40,
        }
    }
}

const MAX_BYTES: u64 = 64 * 1024 * 1024;
/// A drawing is kept as it is, so it has to stay small.
const MAX_SVG: usize = 8 * 1024 * 1024;
/// How a packed drawing (SVGZ) starts.
const GZIP: [u8; 2] = [0x1f, 0x8b];
/// Enough for the largest camera pictures, and little enough to decode.
const MAX_SIDE: u32 = 16_384;
const MAX_PIXELS: u64 = 80_000_000;
/// The longest side that is kept for a table: the width of a 4K screen.
const TABLE_SIDE: u32 = 3840;
/// Tiles are as large as on a table this many pixels wide.
const TILED_WIDTH: f32 = 2560.;
/// A card is 96 x 134.
const BACK_SIZE: (u32, u32) = (960, 1340);
/// A power of two, so that every browser can make smaller copies of it.
const BACK_TEXTURE: u32 = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Unreadable,
    NotAPicture,
    Damaged,
    TooLarge,
}

impl Error {
    pub const fn message(self) -> &'static str {
        match self {
            Self::Unreadable => "Could not read this file.",
            Self::NotAPicture => "Solgame can use SVG, PNG, JPEG, WebP and BMP pictures.",
            Self::Damaged => "This picture is damaged and cannot be used.",
            Self::TooLarge => "This picture is too large to use.",
        }
    }
}

/// File name endings of the pictures that can be read.
pub const EXTENSIONS: [&str; 7] = ["svg", "svgz", "png", "jpg", "jpeg", "webp", "bmp"];

/// Refuse what would take too much memory, before it is decoded.
fn check_size(w: u32, h: u32) -> Result<(), Error> {
    if w == 0 || h == 0 {
        Err(Error::Damaged)
    } else if w.max(h) > MAX_SIDE || u64::from(w) * u64::from(h) > MAX_PIXELS {
        Err(Error::TooLarge)
    } else {
        Ok(())
    }
}

fn is_webp(bytes: &[u8]) -> bool {
    bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP")
}

/// Pixels of a photo or other bitmap, the right way up.
fn decode(bytes: &[u8]) -> Result<DynamicImage, Error> {
    if is_webp(bytes) {
        return decode_webp(bytes);
    }
    let reader = || {
        image::io::Reader::new(Cursor::new(bytes))
            .with_guessed_format()
            .ok()
            .filter(|reader| reader.format().is_some())
            .ok_or(Error::NotAPicture)
    };
    let refused = |error| match error {
        image::ImageError::Unsupported(_) => Error::NotAPicture,
        image::ImageError::Limits(_) => Error::TooLarge,
        _ => Error::Damaged,
    };
    let (w, h) = reader()?.into_dimensions().map_err(refused)?;
    check_size(w, h)?;
    let picture = reader()?.decode().map_err(refused)?;
    let held = exif(bytes).and_then(orientation);
    Ok(upright(picture, held))
}

/// The `image` crate decodes a WebP before it tells the size, and can panic.
fn decode_webp(bytes: &[u8]) -> Result<DynamicImage, Error> {
    let mut decoder =
        image_webp::WebPDecoder::new(Cursor::new(bytes)).map_err(|_| Error::Damaged)?;
    let (w, h) = decoder.dimensions();
    check_size(w, h)?;
    let mut pixels = vec![0; decoder.output_buffer_size().ok_or(Error::TooLarge)?];
    decoder
        .read_image(&mut pixels)
        .map_err(|_| Error::Damaged)?;
    let picture = if decoder.has_alpha() {
        RgbaImage::from_raw(w, h, pixels).map(DynamicImage::from)
    } else {
        RgbImage::from_raw(w, h, pixels).map(DynamicImage::from)
    };
    let held = decoder.exif_metadata().ok().flatten();
    let held = held.and_then(|exif| orientation(&exif));
    Ok(upright(picture.ok_or(Error::Damaged)?, held))
}

/// What the camera wrote about a JPEG.
fn exif(jpeg: &[u8]) -> Option<&[u8]> {
    let word = |at: usize| Some(u16::from_be_bytes(jpeg.get(at..at + 2)?.try_into().ok()?));
    if word(0)? != 0xffd8 {
        return None;
    }
    let mut at = 2;
    loop {
        let (marker, len) = (word(at)?, usize::from(word(at + 2)?));
        // The picture itself starts here, or this is not a list of segments.
        if marker == 0xffda || marker < 0xff00 || len < 2 {
            return None;
        }
        let segment = jpeg.get(at + 4..at + 2 + len)?;
        match segment.strip_prefix(b"Exif\0\0") {
            Some(tiff) if marker == 0xffe1 => return Some(tiff),
            _ => at += 2 + len,
        }
    }
}

/// How the camera was held, as EXIF orientation 1 to 8.
fn orientation(tiff: &[u8]) -> Option<u16> {
    let little = tiff.starts_with(b"II");
    let number = |at: usize, len: usize| {
        let bytes = tiff.get(at..at.checked_add(len)?)?.iter();
        let add = |sum: usize, byte: &u8| sum << 8 | usize::from(*byte);
        Some(if little {
            bytes.rev().fold(0, add)
        } else {
            bytes.fold(0, add)
        })
    };
    let list = number(4, 4)?;
    (0..number(list, 2)?).find_map(|i| {
        let entry = list.checked_add(2 + 12 * i)?;
        (number(entry, 2)? == 0x112)
            .then(|| number(entry + 8, 2))
            .flatten()
            .map(|value| value as u16)
    })
}

fn upright(picture: DynamicImage, orientation: Option<u16>) -> DynamicImage {
    match orientation.unwrap_or(1) {
        2 => picture.fliph(),
        3 => picture.rotate180(),
        4 => picture.flipv(),
        5 => picture.rotate90().fliph(),
        6 => picture.rotate90(),
        7 => picture.rotate270().fliph(),
        8 => picture.rotate270(),
        _ => picture,
    }
}

/// See-through parts become white, as on paper.
fn on_paper(picture: &DynamicImage) -> RgbImage {
    if !picture.color().has_alpha() {
        return picture.to_rgb8();
    }
    let picture = picture.to_rgba8();
    RgbImage::from_fn(picture.width(), picture.height(), |x, y| {
        let [r, g, b, a] = picture.get_pixel(x, y).0.map(u32::from);
        Rgb([r, g, b].map(|c| ((c * a + 255 * (255 - a)) / 255) as u8))
    })
}

pub fn is_svg(bytes: &[u8]) -> bool {
    // SVGZ is packed with gzip. Nothing else here is.
    let head = &bytes[..bytes.len().min(64 * 1024)];
    bytes.starts_with(&GZIP) || String::from_utf8_lossy(head).contains("<svg")
}

/// Whether a picture inside a drawing is safe to decode.
fn fits_in_drawing(bytes: &[u8]) -> bool {
    if bytes.starts_with(&GZIP) {
        return false;
    }
    let size = if let Some(gif) = bytes.strip_prefix(b"GIF8") {
        let side = |at: usize| Some(u16::from_le_bytes(gif.get(at..at + 2)?.try_into().ok()?));
        side(2).zip(side(4)).map(|(w, h)| (w.into(), h.into()))
    } else if is_webp(bytes) {
        image_webp::WebPDecoder::new(Cursor::new(bytes))
            .ok()
            .map(|webp| webp.dimensions())
    } else {
        let reader = image::io::Reader::new(Cursor::new(bytes)).with_guessed_format();
        match reader.ok().and_then(|reader| reader.into_dimensions().ok()) {
            Some(size) => Some(size),
            // A drawing in the drawing comes back here for its own pictures.
            None => return is_svg(bytes),
        }
    };
    size.is_some_and(|(w, h)| check_size(w, h).is_ok())
}

/// Words in a drawing use the typeface of the game, regular or bold.
struct OwnFonts;

impl usvg::FontResolver for OwnFonts {
    fn select_font(&self, font: &usvg::Font) -> Option<usvg::FontKey> {
        Some(usvg::FontKey(u64::from(font.weight() >= 600)))
    }

    fn select_fallback(
        &self,
        _: char,
        _: &usvg::Font,
        _: &[usvg::FontKey],
    ) -> Option<usvg::FontKey> {
        None
    }

    fn load(&self, key: usvg::FontKey) -> Option<usvg::FontData> {
        let face = crate::art::TYPEFACES.get(key.0 as usize)?;
        Some(usvg::FontData::new(*face, 0))
    }
}

/// A drawing, which has no size of its own in pixels.
struct Drawing(usvg::Tree);

impl Drawing {
    fn read(bytes: &[u8]) -> Result<Self, Error> {
        let mut unpacked = Vec::new();
        let text = if bytes.starts_with(&GZIP) {
            flate2::read::GzDecoder::new(bytes)
                .take(MAX_SVG as u64 + 1)
                .read_to_end(&mut unpacked)
                .map_err(|_| Error::Damaged)?;
            &unpacked
        } else {
            bytes
        };
        if text.len() > MAX_SVG {
            return Err(Error::TooLarge);
        }
        let mut resolvers = usvg::Resolvers {
            font: &OwnFonts,
            ..Default::default()
        };
        // A drawing may hold pictures but never fetch files of the player's.
        resolvers.image_href.resolve_string = Box::new(|_, _, _| None);
        // Those it holds have the same limits as any other picture.
        let usual = usvg::ImageHrefResolver::default_data_resolver();
        resolvers.image_href.resolve_data = Box::new(move |mime, data, options, resolvers| {
            fits_in_drawing(&data)
                .then(|| usual(mime, data, options, resolvers))
                .flatten()
        });
        let options = usvg::Options {
            max_depth: 200,
            ..Default::default()
        };
        let tree = usvg::Tree::from_data(text, &options, &resolvers).map_err(|_| Error::Damaged)?;
        Ok(Self(tree))
    }

    fn size(&self) -> Vec2 {
        vec2(self.0.size().width(), self.0.size().height())
    }

    /// Cover `w` x `h` pixels, cropping what does not fit.
    fn paint(&self, w: u32, h: u32) -> Result<RgbImage, Error> {
        let scale = vec2(w as f32, h as f32) / self.size();
        self.paint_scaled(w, h, Vec2::splat(scale.max_element()))
    }

    fn paint_scaled(&self, w: u32, h: u32, scale: Vec2) -> Result<RgbImage, Error> {
        let mut pixels = tiny_skia::Pixmap::new(w, h).ok_or(Error::TooLarge)?;
        pixels.fill(tiny_skia::Color::WHITE);
        let area = vec2(w as f32, h as f32);
        let corner = (area - self.size() * scale) / 2.;
        let place = tiny_skia::Transform::from_row(scale.x, 0., 0., scale.y, corner.x, corner.y);
        resvg::render(&self.0, place, &mut pixels.as_mut());
        let rgb = pixels
            .data()
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]]);
        RgbImage::from_raw(w, h, rgb.collect()).ok_or(Error::Damaged)
    }

    /// The whole drawing with this longest side.
    fn paint_whole(&self, side: f32) -> Result<RgbImage, Error> {
        let size = self.size();
        let size = (size * side / size.max_element()).round().max(Vec2::ONE);
        self.paint(size.x as u32, size.y as u32)
    }
}

/// A picture made ready for its place.
struct Ready {
    /// What Solgame keeps: a drawing as it is, anything else as a JPEG.
    kept: Vec<u8>,
    pixels: RgbImage,
    /// A drawing in the size it has as a tile.
    tile: Option<RgbImage>,
    /// The size of a tile, in pixels.
    size: Vec2,
}

fn prepare(bytes: &[u8], place: Place) -> Result<Ready, Error> {
    if bytes.len() as u64 > MAX_BYTES {
        return Err(Error::TooLarge);
    }
    let (w, h) = BACK_SIZE;
    if is_svg(bytes) {
        let drawing = Drawing::read(bytes)?;
        let size = drawing.size();
        let (pixels, tile) = match place {
            Place::Table => {
                let side = (size.max_element() * 2.).clamp(16., 2048.);
                let tile = drawing.paint_whole(side)?;
                (drawing.paint_whole(TABLE_SIDE as f32)?, Some(tile))
            }
            Place::Back => (drawing.paint(w, h)?, None),
        };
        return Ok(Ready {
            kept: bytes.to_vec(),
            pixels,
            tile,
            size,
        });
    }
    // On paper first, or the hidden colour of clear parts would show at edges.
    let picture = DynamicImage::from(on_paper(&decode(bytes)?));
    let picture = match place {
        Place::Table if picture.width().max(picture.height()) > TABLE_SIDE => {
            picture.resize(TABLE_SIDE, TABLE_SIDE, FilterType::Triangle)
        }
        Place::Table => picture,
        Place::Back if (picture.width(), picture.height()) == BACK_SIZE => picture,
        Place::Back => {
            // Cropped before it grows, or a long strip would need gigabytes.
            let (across, down) = (u64::from(picture.width()), u64::from(picture.height()));
            let (w64, h64) = (u64::from(w), u64::from(h));
            let across_kept = across.min((down * w64 / h64).max(1)) as u32;
            let down_kept = down.min((across * h64 / w64).max(1)) as u32;
            let left = (picture.width() - across_kept) / 2;
            let top = (picture.height() - down_kept) / 2;
            picture
                .crop_imm(left, top, across_kept, down_kept)
                .resize_exact(w, h, FilterType::Triangle)
        }
    };
    let pixels = picture.into_rgb8();
    let mut kept = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut kept, 90)
        .encode_image(&pixels)
        .map_err(|_| Error::Damaged)?;
    Ok(Ready {
        kept,
        size: vec2(pixels.width() as f32, pixels.height() as f32),
        pixels,
        tile: None,
    })
}

/// The lightest shade that keeps words and cards clear on this picture.
fn fitting_shade(picture: &RgbImage) -> u8 {
    let light: u64 = picture
        .pixels()
        .map(|p| {
            let [r, g, b] = p.0.map(u64::from);
            (3 * r + 6 * g + b) / 10
        })
        .sum();
    let light = light / u64::from(picture.width() * picture.height()).max(1);
    SHADES
        .into_iter()
        .find(|&shade| light * u64::from(100 - shade) / 100 <= 110)
        .unwrap_or(60)
}

/// How far a point of a 96 x 134 card lies inside a rounded frame.
fn inside(p: Vec2, margin: f32, radius: f32) -> f32 {
    let half = vec2(48., 67.) - margin;
    let out = (p - vec2(48., 67.)).abs() - (half - radius);
    radius - out.max(Vec2::ZERO).length() - out.max_element().min(0.)
}

/// `picture` inside a frame of one colour, see-through outside the round corners.
fn framed(picture: &RgbImage, frame: f32, margin: f32, radius: f32) -> RgbaImage {
    let size = vec2(picture.width() as f32, picture.height() as f32);
    let pixel = 96. / size.x;
    RgbaImage::from_fn(picture.width(), picture.height(), |x, y| {
        let p = (vec2(x as f32, y as f32) + 0.5) / size * vec2(96., 134.);
        let part = |distance: f32| (distance / pixel + 0.5).clamp(0., 1.);
        let paper = part(inside(p, 0., 5.5));
        let ink = part(inside(p, margin, radius));
        let [r, g, b] = picture
            .get_pixel(x, y)
            .0
            .map(|c| (f32::from(c) * ink + frame * (1. - ink)) as u8);
        image::Rgba([r, g, b, (255. * paper) as u8])
    })
}

/// The back as a card: a white edge, round corners, see-through outside them.
fn card(picture: &RgbImage) -> RgbaImage {
    let side = BACK_TEXTURE;
    let art = image::imageops::resize(picture, side, side, FilterType::Triangle);
    framed(&art, 250., 4., 3.)
}

/// A face as a card: a thin grey edge and round corners.
pub fn card_shape(face: &RgbImage) -> RgbaImage {
    framed(face, 140., 0.8, 4.9)
}

/// The size at which a picture shows whole on a card. One that has nearly the
/// shape of a card is stretched to it.
fn whole_on_card(size: Vec2, w: u32, h: u32) -> (u32, u32) {
    let card = vec2(w as f32, h as f32);
    let ratio = card / size;
    if (0.85..1.18).contains(&(ratio.x / ratio.y)) {
        return (w, h);
    }
    let shown = (size * ratio.min_element()).round().clamp(Vec2::ONE, card);
    (shown.x as u32, shown.y as u32)
}

/// A picture of a card face, whole, on white paper of `w` x `h` pixels.
pub fn painted_card(bytes: &[u8], w: u32, h: u32) -> Result<RgbImage, Error> {
    let picture = if is_svg(bytes) {
        let drawing = Drawing::read(bytes)?;
        let (w, h) = whole_on_card(drawing.size(), w, h);
        let scale = vec2(w as f32, h as f32) / drawing.size();
        drawing.paint_scaled(w, h, scale)?
    } else {
        let picture = on_paper(&decode(bytes)?);
        let size = vec2(picture.width() as f32, picture.height() as f32);
        let (w, h) = whole_on_card(size, w, h);
        if picture.dimensions() == (w, h) {
            picture
        } else {
            image::imageops::resize(&picture, w, h, FilterType::Triangle)
        }
    };
    if picture.dimensions() == (w, h) {
        return Ok(picture);
    }
    let mut paper = RgbImage::from_pixel(w, h, Rgb([255; 3]));
    let (x, y) = ((w - picture.width()) / 2, (h - picture.height()) / 2);
    image::imageops::replace(&mut paper, &picture, x.into(), y.into());
    Ok(paper)
}

/// A picture that is ready to draw.
#[derive(Clone)]
pub struct Picture {
    kept: Rc<[u8]>,
    texture: Texture2D,
    tile: Option<Texture2D>,
    size: Vec2,
    pub shade: u8,
}

pub fn upload(pixels: &RgbaImage) -> Texture2D {
    crate::render_gl::prepare_upload();
    // Both sides are at most `TABLE_SIDE`.
    let (width, height) = (pixels.width() as u16, pixels.height() as u16);
    let texture = Texture2D::from_rgba8(width, height, pixels);
    texture.set_filter(FilterMode::Linear);
    texture
}

impl Picture {
    /// Read a file that the player chose, or the copy of one.
    pub fn read(bytes: &[u8], place: Place) -> Result<Self, Error> {
        // The file can come from anywhere; a decoder's bug must not end the game.
        let ready =
            std::panic::catch_unwind(|| prepare(bytes, place)).unwrap_or(Err(Error::Damaged))?;
        let shade = fitting_shade(&ready.pixels);
        let texture = match place {
            Place::Table => upload(&DynamicImage::from(ready.pixels).into_rgba8()),
            Place::Back => {
                let texture = upload(&card(&ready.pixels));
                crate::render_gl::enable_mipmaps(&texture);
                texture
            }
        };
        Ok(Self {
            kept: ready.kept.into(),
            texture,
            tile: ready
                .tile
                .map(|tile| upload(&DynamicImage::from(tile).into_rgba8())),
            size: ready.size,
            shade,
        })
    }
}

/// A picture file, unless it is far too large to be one.
pub fn read_file(path: &std::path::Path) -> Result<Vec<u8>, Error> {
    let size = fs::File::open(path)
        .and_then(|file| file.metadata())
        .map_err(|_| Error::Unreadable)?
        .len();
    if size > MAX_BYTES {
        return Err(Error::TooLarge);
    }
    fs::read(path).map_err(|_| Error::Unreadable)
}

#[derive(Clone, Default)]
struct Kept {
    /// What the settings folder holds, read when it is first needed.
    stored: Option<Option<Picture>>,
    /// A choice that Options has not saved yet.
    chosen: Option<Picture>,
}

thread_local! {
    // As for the card faces, GL may be gone before these are destroyed.
    static KEPT: ManuallyDrop<RefCell<[Kept; 2]>> =
        const { ManuallyDrop::new(RefCell::new([const { Kept { stored: None, chosen: None } }; 2])) };
    static SHOWING: Cell<Showing> = const { Cell::new(Showing { fit: Fit::Fill, shade: 40 }) };
}

fn path(place: Place) -> Option<std::path::PathBuf> {
    user_config(match place {
        Place::Table => "own-table.picture",
        Place::Back => "own-back.picture",
    })
}

fn load(place: Place) -> Option<Picture> {
    let path = path(place)?;
    if fs::symlink_metadata(&path).is_err() {
        return None;
    }
    let picture = read_file(&path).and_then(|kept| Picture::read(&kept, place));
    picture
        .inspect_err(|error| eprintln!("{}: {}", path.display(), error.message()))
        .ok()
}

/// The picture to draw now.
pub fn current(place: Place) -> Option<Picture> {
    KEPT.with(|kept| {
        let kept = &mut kept.borrow_mut()[place as usize];
        if kept.chosen.is_some() {
            return kept.chosen.clone();
        }
        kept.stored.get_or_insert_with(|| load(place)).clone()
    })
}

/// Show `picture` until `save` or `forget`; `None` shows the stored one again.
pub fn choose(place: Place, picture: Option<Picture>) {
    KEPT.with(|kept| kept.borrow_mut()[place as usize].chosen = picture);
}

/// The choice that is not saved yet.
pub fn chosen(place: Place) -> Option<Picture> {
    KEPT.with(|kept| kept.borrow()[place as usize].chosen.clone())
}

/// Options was closed with OK. Store the choices that are `used` and forget the
/// others. Nothing changes if one of them cannot be written.
pub fn save(used: impl Fn(Place) -> bool) -> std::io::Result<()> {
    let mut written = Vec::new();
    for place in [Place::Table, Place::Back] {
        let Some(picture) = chosen(place).filter(|_| used(place)) else {
            choose(place, None);
            continue;
        };
        let write = |path: &std::path::Path| {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            atomic_save(path, &picture.kept)
        };
        let result = path(place)
            .ok_or_else(|| std::io::Error::other("No user data directory"))
            .and_then(|path| {
                let before = fs::read(&path).ok();
                write(&path)?;
                written.push((path, before));
                Ok(())
            });
        if let Err(error) = result {
            for (path, before) in written {
                let _ = match before {
                    Some(bytes) => atomic_save(&path, &bytes),
                    None => fs::remove_file(&path),
                };
            }
            return Err(error);
        }
    }
    KEPT.with(|kept| {
        for kept in kept.borrow_mut().iter_mut() {
            if let Some(picture) = kept.chosen.take() {
                kept.stored = Some(Some(picture));
            }
        }
    });
    Ok(())
}

/// Options was cancelled.
pub fn forget() {
    choose(Place::Table, None);
    choose(Place::Back, None);
}

pub fn publish(showing: Showing) {
    SHOWING.set(showing);
}

/// Where a picture of this `size` goes on `table`, and which part of it.
fn layout(table: Rect, size: Vec2, fit: Fit) -> Vec<(Rect, Rect)> {
    let whole = Rect::new(0., 0., size.x, size.y);
    let ratio = table.size() / size;
    match fit {
        Fit::Fill => {
            let shown = table.size() / ratio.max_element();
            let corner = (size - shown) / 2.;
            vec![(table, Rect::new(corner.x, corner.y, shown.x, shown.y))]
        }
        Fit::Whole => {
            let shown = size * ratio.min_element();
            let corner = table.point() + (table.size() - shown) / 2.;
            vec![(Rect::new(corner.x, corner.y, shown.x, shown.y), whole)]
        }
        Fit::Tiles => {
            // As large as on a wide screen, but never so small that it takes thousands.
            let scale = table.w / TILED_WIDTH;
            let tile = (size * scale).max(table.size() / 32.);
            let [across, down] = (table.size() / tile).ceil().to_array().map(|n| n as usize);
            (0..across * down)
                .map(|i| {
                    let at = vec2((i % across) as f32, (i / across) as f32) * tile;
                    let shown = tile.min(table.size() - at).max(Vec2::ZERO);
                    let part = shown / tile * size;
                    let corner = table.point() + at;
                    (
                        Rect::new(corner.x, corner.y, shown.x, shown.y),
                        Rect::new(0., 0., part.x, part.y),
                    )
                })
                .collect()
        }
    }
}

/// Lay the table picture over `table`; `false` when there is none.
pub fn draw_table(table: Rect) -> bool {
    let Some(picture) = current(Place::Table) else {
        return false;
    };
    let Showing { fit, shade } = SHOWING.get();
    let texture = match fit {
        Fit::Tiles => picture.tile.as_ref().unwrap_or(&picture.texture),
        _ => &picture.texture,
    };
    let sharper = texture.size() / picture.size;
    for (at, part) in layout(table, picture.size, fit) {
        let part = Rect::new(
            part.x * sharper.x,
            part.y * sharper.y,
            part.w * sharper.x,
            part.h * sharper.y,
        );
        draw_texture_ex(
            texture,
            at.x,
            at.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(at.size()),
                source: Some(part),
                ..Default::default()
            },
        );
    }
    let shade = Color::new(0., 0., 0., f32::from(shade) / 100.);
    draw_rectangle(table.x, table.y, table.w, table.h, shade);
    true
}

/// Draw the back picture on a card; `false` when there is none.
pub fn draw_back(card: Rect) -> bool {
    let Some(picture) = current(Place::Back) else {
        return false;
    };
    // A thin line keeps white-edged cards apart where they overlap.
    let line = card.w / 96.;
    plate(card, 5.5 * line, rgb(0x8c8c8c));
    draw_texture_ex(
        &picture.texture,
        card.x + line * 0.7,
        card.y + line * 0.7,
        WHITE,
        DrawTextureParams {
            dest_size: Some(card.size() - 1.4 * line),
            ..Default::default()
        },
    );
    true
}

#[cfg(test)]
mod tests;
