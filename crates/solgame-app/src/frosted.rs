//! The table as through frosted glass, behind the player's own pause (#1150).
//! Colours and piles still show, but no card can be read.
use crate::{appearance::Appearance, chrome, own_picture, palette::palette, render_gl, viewport};
use image::{imageops, RgbaImage};
use macroquad::prelude::*;

/// How many points of the small picture there are across a card.
const POINTS: f32 = 10.;
/// How far each point spreads. Less leaves a spot in the middle of an ace; more
/// melts the piles together.
const SPREAD: f32 = POINTS * 0.27;

/// All that can change how the paused table looks.
#[derive(PartialEq)]
struct Key {
    window: Vec2,
    shown: Rect,
    look: Appearance,
    /// Follows the system between light and dark.
    surface: u32,
}

/// Blurs the table once, and again only when it looks different.
#[derive(Default)]
pub struct Frosted(Option<(Key, Texture2D)>);

impl Frosted {
    /// Blur what has been drawn between the toolbar and the message line.
    pub fn draw(&mut self, look: Appearance, card_width: f32) {
        let density = screen_dpi_scale();
        let window = vec2(screen_width(), screen_height()) * density;
        let v = viewport::visible();
        let table = Rect::new(
            v.x,
            chrome::HEADER,
            v.w,
            chrome::message_top() - chrome::HEADER,
        );
        let table = render_gl::in_window(table);
        // A magnified table reaches outside the window.
        let Some(table) = table.intersect(Rect::new(0., 0., window.x, window.y)) else {
            return;
        };
        let key = Key {
            window,
            shown: viewport::projected(),
            look,
            surface: palette().surface,
        };
        if self.0.as_ref().is_none_or(|(old, _)| *old != key) {
            let card = render_gl::in_window(Rect::new(0., 0., card_width, 1.)).w;
            let (x, right) = (table.x.ceil() as u32, table.right() as u32);
            let (top, bottom) = (table.y.ceil() as u32, table.bottom() as u32);
            let (width, height) = (right.saturating_sub(x), bottom.saturating_sub(top));
            if width == 0 || height == 0 {
                return;
            }
            // OpenGL counts from the lowest row.
            let pixels = render_gl::read_window(x, window.y as u32 - bottom, width, height);
            let Some(pixels) = RgbaImage::from_raw(width, height, pixels) else {
                return;
            };
            let texture = own_picture::upload(&blurred(&pixels, card));
            self.0 = Some((key, texture));
        }
        let Some((_, texture)) = &self.0 else {
            return;
        };
        push_camera_state();
        set_default_camera();
        let size = DrawTextureParams {
            dest_size: Some(table.size() / density),
            ..Default::default()
        };
        let corner = table.point() / density;
        draw_texture_ex(texture, corner.x, corner.y, WHITE, size);
        pop_camera_state();
    }
}

/// A small, blurred picture of the table, for cards this wide. The table comes
/// with its lowest row first.
fn blurred(table: &RgbaImage, card: f32) -> RgbaImage {
    let points = |side: u32| (side as f32 * POINTS / card).ceil().clamp(1., side as f32) as u32;
    let small = imageops::thumbnail(table, points(table.width()), points(table.height()));
    let mut small = imageops::blur(&imageops::flip_vertical(&small), SPREAD);
    // The window's own opacity means nothing here.
    small.pixels_mut().for_each(|pixel| pixel.0[3] = 255);
    small
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    /// A card in the upper left corner of a dark table, with a black disc this
    /// wide in its middle.
    fn paused(pip: f32) -> RgbaImage {
        let table = RgbaImage::from_fn(600, 400, |x, y| {
            let at = vec2(x as f32, 399. - y as f32);
            let shade = if at.distance(vec2(50., 70.)) < pip / 2. {
                0
            } else if at.x < 100. && at.y < 140. {
                250
            } else {
                20
            };
            Rgba([shade, shade, shade, 0])
        });
        blurred(&table, 100.)
    }

    #[test]
    fn a_paused_card_keeps_its_place_but_not_its_pip() {
        let shade = |picture: &RgbaImage, x, y| picture.get_pixel(x, y).0[0];
        let ace = paused(36.);
        assert_eq!(ace.dimensions(), (60, 40));
        assert!(shade(&ace, 4, 6) > 80, "the card is still seen");
        assert!(shade(&ace, 40, 6) < 30 && shade(&ace, 4, 35) < 30);
        // No dark spot: the middle is no darker than the card further out.
        assert!(shade(&ace, 5, 7) + 10 >= shade(&ace, 5, 11));
        assert!(ace.pixels().all(|pixel| pixel.0[3] == 255));
    }
}
