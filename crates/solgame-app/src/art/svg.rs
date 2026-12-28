//! Above the PNG's native size, rasterize the original vectors at display
//! resolution. Each card keeps its largest drawing, which has smaller copies of
//! itself for smaller cards, so zooming back and forth draws nothing again.
use super::FaceTheme;
use flate2::read::GzDecoder;
use macroquad::prelude::*;
use resvg::{tiny_skia, usvg};
use solgame_core::{Card, Suit};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{
    mpsc::{channel, Receiver, Sender},
    Arc, Mutex,
};
use std::{
    cell::{Cell, RefCell},
    io::Read as _,
    mem::ManuallyDrop,
};

const SOURCES: [&[u8]; 58] = include!(concat!(env!("OUT_DIR"), "/cards.rs"));

struct Entry {
    width: u16,
    tinted: bool,
    texture: Texture2D,
    /// When it was last on screen.
    shown: Cell<f64>,
}

/// Seconds of play that a drawing is kept without being on screen. A deck of them takes
/// 150 MB on the graphics card, and they are soon made again.
const KEPT: f64 = 30.;

/// One design to draw: its place in `SOURCES`, its width, and the card if it gets
/// one of four suit colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Job {
    index: usize,
    width: u16,
    tint: Option<Card>,
}

thread_local! {
    static CACHE: ManuallyDrop<RefCell<[Option<Entry>; 58]>> =
        const { ManuallyDrop::new(RefCell::new([const { None }; 58])) };
    /// Seconds of play. It stands still while the window is hidden and shows no frames.
    static CLOCK: Cell<f64> = const { Cell::new(0.) };
    static STUDIO: RefCell<Studio> = RefCell::new(Studio::open());
}

// A court takes up to 50 ms to draw, which would show as a jerk, so drawings are
// made beside the game. Until one is ready the atlas shows the card.
#[cfg(not(target_arch = "wasm32"))]
struct Studio {
    /// None if the system gave us no thread: then the atlas stays.
    orders: Option<Sender<usize>>,
    /// What to draw next for each design. A newer order takes the place of one
    /// that has not been started.
    next: Arc<Mutex<[Option<Job>; 58]>>,
    ready: Receiver<(Job, Option<Image>)>,
    /// The last order for each design.
    wanted: [Option<Job>; 58],
}

#[cfg(not(target_arch = "wasm32"))]
impl Studio {
    fn open() -> Self {
        let (orders, indices) = channel::<usize>();
        let (done, ready) = channel();
        let next = Arc::new(Mutex::new([None::<Job>; 58]));
        let list = next.clone();
        let work = move || {
            for index in indices {
                let job = list.lock().ok().and_then(|mut list| list[index].take());
                if job.is_some_and(|job| done.send((job, raster(job))).is_err()) {
                    break;
                }
            }
        };
        let thread = std::thread::Builder::new().name("card drawings".into());
        Self {
            orders: thread.spawn(work).is_ok().then_some(orders),
            next,
            ready,
            wanted: [None; 58],
        }
    }

    fn order(&mut self, job: Job) {
        let wanted = self.wanted[job.index];
        if wanted.is_some_and(|last| last.tint == job.tint && last.width >= job.width) {
            return;
        }
        let (Some(orders), Ok(mut next)) = (&self.orders, self.next.lock()) else {
            return;
        };
        self.wanted[job.index] = Some(job);
        if next[job.index].replace(job).is_none() {
            // A failure means that the thread is gone, and the atlas stays.
            let _ = orders.send(job.index);
        }
    }

    /// The card is shown in these colours already: forget an order for others.
    fn keep(&mut self, index: usize, tint: Option<Card>) {
        if self.wanted[index].take_if(|job| job.tint != tint).is_some() {
            if let Ok(mut next) = self.next.lock() {
                next[index] = None;
            }
        }
    }

    fn see(&mut self, _: &[f32]) {}

    fn begin_frame(&mut self) {}

    /// A drawing that is done and still wanted.
    fn collect(&mut self) -> Option<(Job, Image)> {
        loop {
            let (job, image) = self.ready.try_recv().ok()?;
            let wanted = &mut self.wanted[job.index];
            if let Some(image) = image.filter(|_| *wanted == Some(job)) {
                *wanted = None;
                return Some((job, image));
            }
        }
    }
}

/// A browser gives us one thread, and a court takes longer than a frame. So a card
/// is drawn only once all cards have lain still for a while, and one at a time.
#[cfg(target_arch = "wasm32")]
struct Studio {
    /// Where the cards of this frame and of the last one are, in one number each.
    places: [u64; 2],
    /// When a card last moved or a button was held.
    busy: f64,
    free: bool,
    ready: Option<(Job, Image)>,
}

#[cfg(target_arch = "wasm32")]
impl Studio {
    fn open() -> Self {
        Self {
            places: [0; 2],
            busy: 0.,
            free: false,
            ready: None,
        }
    }

    fn order(&mut self, job: Job) {
        if std::mem::take(&mut self.free) {
            self.ready = raster(job).map(|image| (job, image));
        }
    }

    fn keep(&mut self, _: usize, _: Option<Card>) {}

    /// Remember where a card is drawn or how it is turned.
    fn see(&mut self, place: &[f32]) {
        let [here, _] = &mut self.places;
        for part in place {
            let part = u64::from(part.to_bits());
            *here = (here.rotate_left(5) ^ part).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }

    fn begin_frame(&mut self) {
        const REST: f64 = 0.4;
        let pressed = [MouseButton::Left, MouseButton::Right, MouseButton::Middle]
            .into_iter()
            .any(is_mouse_button_down);
        let now = CLOCK.get();
        let [here, before] = self.places;
        if pressed || here != before {
            self.busy = now;
        }
        self.places = [0, here];
        self.free = now - self.busy > REST;
    }

    fn collect(&mut self) -> Option<(Job, Image)> {
        self.ready.take()
    }
}

/// Take note of a card on screen, of any deck, so that drawing can wait while cards move.
pub(super) fn see_card(r: Rect) {
    let view = crate::viewport::projected();
    let place = [r.x, r.y, r.w, r.h, view.x, view.y, view.w];
    STUDIO.with_borrow_mut(|studio| studio.see(&place));
}

/// Take note of a turn or a flip.
pub(crate) fn see_turn(matrix: &Mat4) {
    STUDIO.with_borrow_mut(|studio| studio.see(&matrix.to_cols_array()));
}

/// Put the drawings that are done on the graphics card, and let go of old ones.
pub(crate) fn begin_frame() -> bool {
    let now = CLOCK.get() + f64::from(crate::ui_time::delta().min(0.1));
    CLOCK.set(now);
    CACHE.with(|cache| {
        for entry in cache.borrow_mut().iter_mut() {
            entry.take_if(|entry| now - entry.shown.get() > KEPT);
        }
    });
    STUDIO.with_borrow_mut(|studio| {
        let mut changed = false;
        studio.begin_frame();
        while let Some((job, image)) = studio.collect() {
            changed = true;
            crate::render_gl::prepare_upload();
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Linear);
            crate::render_gl::enable_mipmaps(&texture);
            let entry = Entry {
                width: job.width,
                tinted: job.tint.is_some(),
                texture,
                shown: Cell::new(now),
            };
            CACHE.with(|cache| cache.borrow_mut()[job.index] = Some(entry));
        }
        changed
    })
}

/// A face, in the order of `SOURCES`.
fn place(card: Card) -> usize {
    let row = match card.suit {
        Suit::Spades => 0,
        Suit::Hearts => 1,
        Suit::Diamonds => 2,
        Suit::Clubs => 3,
    };
    row * 13 + usize::from(card.rank.value() - 1)
}

/// Draw one design from its vectors.
fn raster(job: Job) -> Option<Image> {
    let Job { index, width, tint } = job;
    let height = card_height(width);
    let mut drawing = Vec::new();
    GzDecoder::new(SOURCES[index])
        .read_to_end(&mut drawing)
        .ok()?;
    let tree = usvg::Tree::from_data(
        &drawing,
        &usvg::Options::default(),
        &usvg::Resolvers::default(),
    )
    .ok()?;
    // Faces occupy fixed cells in the original sheet (without the parent
    // layer translation). The Jack of diamonds has stray geometry outside
    // its cell, so measuring the path bounds would shrink the entire card.
    let bounds = if index < 52 {
        tiny_skia::Rect::from_xywh(
            29. + (index % 13) as f32 * 390.,
            29. + (index / 13) as f32 * 570.,
            362.,
            542.,
        )?
    } else {
        tree.root().abs_stroke_bounding_box()?
    };
    let mut image = tiny_skia::Pixmap::new(width.into(), height.into())?;
    let sx = f32::from(width) / bounds.width();
    let sy = f32::from(height) / bounds.height();
    let transform =
        tiny_skia::Transform::from_row(sx, 0., 0., sy, -bounds.x() * sx, -bounds.y() * sy);
    resvg::render(&tree, transform, &mut image.as_mut());
    // tiny-skia stores premultiplied colours. Macroquad blends straight alpha.
    let mut bytes = image.take();
    for pixel in bytes.as_chunks_mut::<4>().0 {
        let a = pixel[3];
        if a == 0 {
            continue;
        }
        if a < 255 {
            for c in &mut pixel[..3] {
                *c = (u16::from(*c) * 255 / u16::from(a)) as u8;
            }
        }
    }
    let mut image = Image {
        bytes,
        width,
        height,
    };
    if let Some(card) = tint {
        super::illustrated::tint_drawing(&mut image, card, FaceTheme::English);
    }
    on_canvas(&mut image);
    Some(image)
}

/// How high a card this wide is.
fn card_height(width: u16) -> u16 {
    (f32::from(width) * 167. / 120.).round() as u16
}

/// Make the picture twice as high as wide: powers of two, so that every browser can
/// make smaller copies of it. What the player cannot see takes the colour beside
/// it, since smaller copies would mix a black fringe into the edge of the card.
fn on_canvas(image: &mut Image) {
    let width = usize::from(image.width);
    let (pixels, _) = image.bytes.as_chunks_mut::<4>();
    let mut above = None;
    for row in pixels.chunks_mut(width) {
        let seen = |pixel: &[u8; 4]| pixel[3] > 0;
        let (first, last) = (row.iter().position(seen), row.iter().rposition(seen));
        if let (Some(first), Some(last)) = (first, last) {
            let ends = [row[first], row[last]].map(|[r, g, b, _]| [r, g, b, 0]);
            row[..first].fill(ends[0]);
            row[last + 1..].fill(ends[1]);
            above = Some(ends[0]);
        } else if let Some(colour) = above {
            row.fill(colour);
        }
    }
    let rest = 2 * width * width - pixels.len();
    let below = above.unwrap_or_default().repeat(rest);
    image.bytes.extend(below);
    image.height = 2 * image.width;
}

/// The width to draw a card at that is this many pixels wide on screen, or None if
/// the atlas is sharp enough.
fn resolution(index: usize, pixels: f32) -> Option<u16> {
    let native = if index < 52 { 120. } else { 180. };
    (pixels > native).then_some(if pixels <= 256. { 256 } else { 512 })
}

pub(super) fn draw_face(r: Rect, card: Card) -> bool {
    let coloured = matches!(card.suit, Suit::Diamonds | Suit::Clubs);
    let four = coloured && crate::appearance::four_colour_suits();
    draw(r, place(card), four.then_some(card))
}

/// One of the backs, in the order of `backs::PRINTS`.
pub(super) fn draw_back(r: Rect, back: usize) -> bool {
    draw(r, 52 + back, None)
}

/// False while the atlas is sharp enough, or the drawing is not ready.
fn draw(r: Rect, index: usize, tint: Option<Card>) -> bool {
    let pixels = r.w * screen_width() * screen_dpi_scale() / crate::viewport::units_across();
    let Some(width) = resolution(index, pixels) else {
        return false;
    };
    CACHE.with(|cache| {
        let cache = cache.borrow();
        let entry = cache[index]
            .as_ref()
            .filter(|entry| entry.tinted == tint.is_some());
        if entry.is_none_or(|entry| entry.width < width) {
            STUDIO.with_borrow_mut(|studio| studio.order(Job { index, width, tint }));
        } else {
            STUDIO.with_borrow_mut(|studio| studio.keep(index, tint));
        }
        // A smaller drawing is still sharper than the atlas.
        let Some(entry) = entry else {
            return false;
        };
        let (w, h) = (entry.width, card_height(entry.width));
        let whole = DrawTextureParams {
            dest_size: Some(r.size()),
            source: Some(Rect::new(0., 0., w.into(), h.into())),
            ..Default::default()
        };
        entry.shown.set(CLOCK.get());
        draw_texture_ex(&entry.texture, r.x, r.y, WHITE, whole);
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::Rank;
    #[test]
    fn native_and_zoomed_cards_use_bounded_resolutions() {
        assert_eq!(resolution(0, 120.), None);
        assert_eq!(resolution(52, 180.), None);
        assert_eq!(resolution(51, 241.), Some(256));
        assert_eq!(resolution(51, 300.), Some(512));
        assert_eq!(resolution(57, 2000.), Some(512));
    }

    /// Beside and below a blue-edged card there is no black that could show at its edge.
    #[test]
    fn invisible_pixels_have_the_colour_of_the_edge() {
        let image = raster(Job {
            index: 52,
            width: 256,
            tint: None,
        })
        .unwrap();
        assert_eq!((image.width, image.height), (256, 512));
        for (x, y) in [(0, 0), (255, 0), (0, 355), (128, 360), (128, 511)] {
            let p = image.get_pixel(x, y);
            assert!(p.a < 0.5 && p.r + p.g + p.b > 0.3, "{x}, {y}: {p:?}");
        }
    }

    #[test]
    fn four_colours_reach_the_same_marks_when_enlarged() {
        for suit in [Suit::Diamonds, Suit::Clubs] {
            let ink = super::super::suit_ink(suit, FaceTheme::English, true);
            for rank in [Rank::ALL[0], Rank::ALL[9], Rank::ALL[11]] {
                let card = Card { suit, rank };
                let image = raster(Job {
                    index: place(card),
                    width: 512,
                    tint: Some(card),
                })
                .unwrap();
                let coloured = |x: std::ops::Range<u32>, y: std::ops::Range<u32>| {
                    y.flat_map(|y| x.clone().map(move |x| (x, y)))
                        .filter(|&(x, y)| {
                            let p = image.get_pixel(x, y);
                            (p.r - ink.r).abs() + (p.g - ink.g).abs() + (p.b - ink.b).abs() < 0.05
                        })
                        .count()
                };
                // The corner has its colour, the edge of the card does not.
                assert!(coloured(8..77, 30..192) > 300, "{card:?}");
                assert_eq!(coloured(0..512, 0..8), 0, "{card:?}");
                assert_eq!(coloured(0..8, 0..712), 0, "{card:?}");
            }
        }
    }

    /// Only the last size and colour asked for comes back.
    #[test]
    fn a_newer_order_replaces_an_older_one() {
        let mut studio = Studio::open();
        let card = Card {
            suit: Suit::Clubs,
            rank: Rank::ALL[2],
        };
        let jobs = [256, 512].map(|width| Job {
            index: place(card),
            width,
            tint: Some(card),
        });
        let last = Job {
            tint: None,
            ..jobs[0]
        };
        jobs.into_iter()
            .chain([last])
            .for_each(|job| studio.order(job));
        let mut done = Vec::new();
        for _ in 0..500 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            done.extend(studio.collect().map(|(job, _)| job));
            if studio.wanted[last.index].is_none() {
                break;
            }
        }
        assert_eq!(done, [last]);
    }

    /// Other suit colours for a moment do not replace the right drawing afterwards.
    #[test]
    fn an_order_for_other_colours_is_forgotten() {
        let mut studio = Studio::open();
        let card = Card {
            suit: Suit::Clubs,
            rank: Rank::ALL[2],
        };
        let index = place(card);
        let job = Job {
            index,
            width: 256,
            tint: Some(card),
        };
        studio.order(job);
        studio.keep(index, job.tint);
        assert_eq!(studio.wanted[index], Some(job));
        studio.keep(index, None);
        assert_eq!(studio.wanted[index], None);
        // This drawing comes after the other one, if that was started at all.
        let next = Job {
            index: 1,
            tint: None,
            ..job
        };
        studio.order(next);
        let done = (0..500).find_map(|_| {
            std::thread::sleep(std::time::Duration::from_millis(10));
            studio.collect()
        });
        assert_eq!(done.map(|(job, _)| job), Some(next));
    }

    /// Each drawing is ordered once, and comes back.
    #[test]
    fn drawings_are_made_beside_the_game() {
        let mut studio = Studio::open();
        let job = Job {
            index: 1,
            width: 256,
            tint: None,
        };
        studio.order(job);
        studio.order(job);
        let (done, image) = (0..500)
            .find_map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(20));
                studio.collect()
            })
            .expect("a drawing");
        assert_eq!((done, image.width), (job, 256));
        assert!(studio.wanted[1].is_none() && studio.collect().is_none());
    }

    #[test]
    fn zoom_preserves_the_card_in_each_atlas_slot() {
        let pages = [
            include_bytes!("../../assets/cards/english-sh.png").as_slice(),
            include_bytes!("../../assets/cards/english-dc.png").as_slice(),
            include_bytes!("../../assets/backs/commons.png").as_slice(),
        ]
        .map(|data| Image::from_file_with_format(data, None).unwrap());
        for i in 0..SOURCES.len() {
            let (page, column, row, w, h) = if i < 52 {
                (i / 26, i % 13, i / 13 % 2, 120, 167)
            } else {
                (2, i - 52, 0, 180, 251)
            };
            let image = raster(Job {
                index: i,
                width: 256,
                tint: None,
            })
            .unwrap();
            assert_eq!(image.get_pixel(128, 178).a, 1., "{i}");
            assert!(image.get_pixel(0, 0).a < 0.1, "{i}");
            let mut error = 0.;
            for y in 0..h {
                for x in 0..w {
                    let a = pages[page].get_pixel(
                        (column * (w + 4) + 2 + x) as u32,
                        (row * (h + 4) + 2 + y) as u32,
                    );
                    let b = image.get_pixel(
                        ((2 * x + 1) * 128 / w) as u32,
                        ((2 * y + 1) * 178 / h) as u32,
                    );
                    error += (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs();
                }
            }
            let mean = error / (w * h * 3) as f32;
            // The two rasterizers anti-alias fine strokes differently.
            assert!(mean < 0.13, "SVG {i} differs from its atlas cell by {mean}");
        }
    }
}
