//! The icon of the window, painted from the same drawing as the desktop entry
//! and the browser version use. Wayland takes it from the desktop entry.
use macroquad::miniquad::conf::Icon;
use resvg::{tiny_skia, usvg};

const DRAWING: &[u8] = include_bytes!("../../../artwork/icon/solgame.svg");

/// Rows of RGBA pixels, `side` by `side`.
fn paint(tree: &usvg::Tree, side: u32) -> Vec<u8> {
    let mut pixels = tiny_skia::Pixmap::new(side, side).expect("a small picture");
    let scale = side as f32 / tree.size().width();
    let place = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(tree, place, &mut pixels.as_mut());
    pixels.take_demultiplied()
}

fn drawing() -> usvg::Tree {
    usvg::Tree::from_data(DRAWING, &Default::default(), &Default::default())
        .expect("the icon is a valid drawing")
}

/// For Windows and macOS. Miniquad ignores it on Linux; see [`show`].
pub fn for_window() -> Icon {
    let tree = drawing();
    fn sized<const N: usize>(tree: &usvg::Tree, side: u32) -> [u8; N] {
        paint(tree, side).try_into().expect("four bytes a pixel")
    }
    Icon {
        small: sized(&tree, 16),
        medium: sized(&tree, 32),
        big: sized(&tree, 64),
    }
}

/// Give the open window its icon on X11. Waits for the X server many times, so
/// call it away from the frame loop.
#[cfg(target_os = "linux")]
pub fn show(class: &str) {
    use x11rb::{
        connection::Connection,
        protocol::xproto::{AtomEnum, ConnectionExt as _, PropMode},
        wrapper::ConnectionExt as _,
    };
    let set = || -> Result<(), Box<dyn std::error::Error>> {
        let (conn, screen) = x11rb::connect(None)?;
        let name = conn.intern_atom(false, b"_NET_WM_ICON")?.reply()?.atom;
        let tree = drawing();
        // Each size is its width, its height and then its pixels as ARGB.
        let mut icon = Vec::new();
        for side in [16, 32, 48, 64, 128] {
            icon.extend([side, side]);
            let pixels = paint(&tree, side);
            let argb = pixels.as_chunks().0.iter();
            icon.extend(argb.map(|&[r, g, b, a]| u32::from_be_bytes([a, r, g, b])));
        }
        // A window manager may have put a frame around the window. Another
        // Solgame that is open has the same icon, so it may get it again.
        let mut windows = vec![conn.setup().roots[screen].root];
        while let Some(window) = windows.pop() {
            // Any window but ours may close while we look.
            if let Ok(found) = conn.query_tree(window)?.reply() {
                windows.extend(found.children);
            }
            let owner = conn
                .get_property(false, window, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 64)?
                .reply();
            let ours = |owner: &[u8]| owner.split(|&b| b == 0).any(|n| n == class.as_bytes());
            if owner.is_ok_and(|owner| ours(&owner.value)) {
                let kind = AtomEnum::CARDINAL;
                conn.change_property32(PropMode::REPLACE, window, name, kind, &icon)?
                    .check()?;
            }
        }
        Ok(())
    };
    // Without an X server there is nobody to ask.
    let _ = set();
}
