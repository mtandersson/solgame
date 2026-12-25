//! Size the initial *client* area, then leave all resizing to the window manager.
//! Miniquad 0.4.11 takes physical pixels on X11 and DPI-aware Windows, but
//! points on macOS. The platform queries below return those same units.

use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc,
};

pub fn initial_size() -> (i32, i32) {
    fit(work_area())
}

fn fit(area: Option<(i32, i32)>) -> (i32, i32) {
    let Some((width, height)) = area.filter(|&(w, h)| w > 0 && h > 0) else {
        // No display metrics (e.g. a backend without monitor discovery).
        return (1000, 720);
    };
    // Preserve the table's aspect ratio. Leave room for decorations and keep
    // the window easy to move, including on small and portrait displays.
    let scale = (width as f32 / crate::W).min(height as f32 / crate::H) * 0.9;
    (
        (crate::W * scale).round().max(1.) as i32,
        (crate::H * scale).round().max(1.) as i32,
    )
}

/// The pixel density of the monitor that shows the window.
pub struct Monitor {
    /// Framebuffer pixels per millimetre as `f32` bits; zero while unknown.
    density: Arc<AtomicU32>,
}

impl Monitor {
    /// Start with the monitor the window opens on and follow the window, found
    /// by its class, when it is moved to another one.
    pub fn watch(class: &'static str) -> Self {
        let density = Arc::new(AtomicU32::new(0));
        #[cfg(target_os = "linux")]
        follow(class, density.clone());
        #[cfg(not(target_os = "linux"))]
        let _ = class;
        Self { density }
    }

    /// `dpi_scale` is Miniquad's framebuffer pixels per client pixel.
    pub fn pixels_per_mm(&self, dpi_scale: f32) -> f32 {
        density(
            f32::from_bits(self.density.load(Ordering::Relaxed)),
            dpi_scale,
        )
    }
}

/// Monitors can report no size or a made-up one (projectors, virtual screens).
/// Outside what desktop monitors have, assume 96 pixels per inch where the
/// system scales its interface. Without scaling a large window most likely
/// covers a large 4K monitor: too high a guess only makes the limit milder.
fn density(reported: f32, dpi_scale: f32) -> f32 {
    const INCH: f32 = 25.4;
    if (60. ..=400.).contains(&(reported * INCH)) {
        reported / dpi_scale.max(0.1)
    } else if dpi_scale > 1.01 {
        96. / INCH
    } else {
        138. / INCH
    }
}

#[cfg(target_os = "linux")]
fn follow(class: &'static str, density: Arc<AtomicU32>) {
    use x11rb::connection::Connection;
    let Ok((conn, index)) = x11rb::connect(None) else {
        return;
    };
    let Some(root) = conn.setup().roots.get(index).map(|screen| screen.root) else {
        return;
    };
    let store = move |monitor: x11rb::protocol::randr::MonitorInfo| {
        let mm = monitor.width_in_millimeters;
        let found = if mm > 0 {
            f32::from(monitor.width) / mm as f32
        } else {
            0.
        };
        density.store(found.to_bits(), Ordering::Relaxed);
    };
    if let Some(monitor) = monitor(&conn, root) {
        store(monitor);
    }
    // Moving a window between monitors need not resize it, and Miniquad does
    // not report moves. Look now and then, away from the frame loop.
    let watcher = std::thread::Builder::new().name("monitor".into());
    let _ = watcher.spawn(move || {
        while conn.flush().is_ok() {
            if let Some(monitor) = window_monitor(&conn, root, class) {
                store(monitor);
            }
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    });
}

/// The monitor under the middle of our window, while it is the active one.
#[cfg(target_os = "linux")]
fn window_monitor(
    conn: &impl x11rb::connection::Connection,
    root: u32,
    class: &str,
) -> Option<x11rb::protocol::randr::MonitorInfo> {
    use x11rb::protocol::{
        randr,
        xproto::{AtomEnum, ConnectionExt},
    };
    let name = b"_NET_ACTIVE_WINDOW";
    let atom = conn.intern_atom(true, name).ok()?.reply().ok()?.atom;
    let active = conn
        .get_property(false, root, atom, AtomEnum::WINDOW, 0, 1)
        .ok()?
        .reply()
        .ok()?
        .value32()?
        .next()
        .filter(|&window| window != 0)?;
    let owner = conn
        .get_property(false, active, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 64)
        .ok()?
        .reply()
        .ok()?
        .value;
    if !owner
        .split(|&b| b == 0)
        .any(|name| name == class.as_bytes())
    {
        return None;
    }
    let size = conn.get_geometry(active).ok()?.reply().ok()?;
    let (x, y) = (size.width / 2, size.height / 2);
    let middle = conn
        .translate_coordinates(active, root, x as i16, y as i16)
        .ok()?
        .reply()
        .ok()?;
    randr::get_monitors(conn, root, true)
        .ok()?
        .reply()
        .ok()?
        .monitors
        .into_iter()
        .find(|m| contains(m, middle.dst_x, middle.dst_y))
}

#[cfg(target_os = "linux")]
fn contains(m: &x11rb::protocol::randr::MonitorInfo, x: i16, y: i16) -> bool {
    let dx = i32::from(x) - i32::from(m.x);
    let dy = i32::from(y) - i32::from(m.y);
    (0..i32::from(m.width)).contains(&dx) && (0..i32::from(m.height)).contains(&dy)
}

/// RandR 1.5 can split one root desktop into multiple physical monitors.
/// Prefer the primary, otherwise use the monitor containing the pointer.
#[cfg(target_os = "linux")]
fn monitor(
    conn: &impl x11rb::connection::Connection,
    root: u32,
) -> Option<x11rb::protocol::randr::MonitorInfo> {
    use x11rb::protocol::{randr, xproto::ConnectionExt};
    let monitors = randr::get_monitors(conn, root, true)
        .ok()?
        .reply()
        .ok()?
        .monitors;
    monitors
        .iter()
        .find(|m| m.primary)
        .or_else(|| {
            let pointer = conn.query_pointer(root).ok()?.reply().ok()?;
            monitors
                .iter()
                .find(|m| contains(m, pointer.root_x, pointer.root_y))
        })
        .or_else(|| monitors.first())
        .cloned()
}

#[cfg(target_os = "linux")]
fn work_area() -> Option<(i32, i32)> {
    // Solgame uses Miniquad's default Linux backend (X11, including XWayland).
    // Use the X protocol directly: no xrandr subprocess or extra system libs.
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};

    let (conn, index) = x11rb::connect(None).ok()?;
    let screen = conn.setup().roots.get(index)?;
    let root = screen.root;
    let read = |name: &[u8], offset: u32, count: u32| -> Option<Vec<u32>> {
        let atom = conn.intern_atom(true, name).ok()?.reply().ok()?.atom;
        if atom == x11rb::NONE {
            return None;
        }
        let reply = conn
            .get_property(false, root, atom, AtomEnum::CARDINAL, offset, count)
            .ok()?
            .reply()
            .ok()?;
        let data: Vec<_> = reply.value32()?.collect();
        (data.len() == count as usize).then_some(data)
    };

    let bounds = match monitor(&conn, root) {
        Some(m) => (
            i32::from(m.x),
            i32::from(m.y),
            i32::from(m.width),
            i32::from(m.height),
        ),
        // Without RandR, the root may span several monitors. Bound the
        // fallback independently of any large virtual desktop.
        None => (
            0,
            0,
            i32::from(screen.width_in_pixels).min(1600),
            i32::from(screen.height_in_pixels).min(1000),
        ),
    };
    // EWMH work areas are per virtual desktop, not per monitor.
    let desktop = read(b"_NET_CURRENT_DESKTOP", 0, 1).map_or(0, |d| d[0]);
    let area = desktop
        .checked_mul(4)
        .and_then(|offset| read(b"_NET_WORKAREA", offset, 4));
    Some(intersect(bounds, area.as_deref()))
}

#[cfg(any(target_os = "linux", test))]
fn intersect(bounds: (i32, i32, i32, i32), area: Option<&[u32]>) -> (i32, i32) {
    let (x, y, w, h) = bounds;
    if let Some(&[left, top, width, height]) = area {
        let (left, top) = (left as i32, top as i32);
        let right = left.saturating_add(width as i32);
        let bottom = top.saturating_add(height as i32);
        let dx = (x + w).min(right).saturating_sub(x.max(left));
        let dy = (y + h).min(bottom).saturating_sub(y.max(top));
        if dx > 0 && dy > 0 {
            return (dx, dy);
        }
    }
    (w, h)
}

#[cfg(target_os = "windows")]
#[expect(unsafe_code)]
fn work_area() -> Option<(i32, i32)> {
    use windows_sys::Win32::{
        Foundation::RECT,
        UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETWORKAREA},
    };
    let mut r = RECT::default();
    // SAFETY: SPI_GETWORKAREA writes one RECT at the supplied valid address.
    // It reports physical pixels even before Miniquad calls SetProcessDPIAware.
    let ok = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut r).cast(), 0) };
    (ok != 0).then_some((r.right - r.left, r.bottom - r.top))
}

#[cfg(target_os = "macos")]
fn work_area() -> Option<(i32, i32)> {
    use objc2::{rc::autoreleasepool, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSScreen};
    autoreleasepool(|_| {
        let mtm = MainThreadMarker::new()?;
        // Config runs before Miniquad sets up AppKit. It will reuse this
        // singleton, installing its own delegate and activation policy.
        let _app = NSApplication::sharedApplication(mtm);
        let screen = NSScreen::mainScreen(mtm)?;
        let size = screen.visibleFrame().size;
        Some((size.width as i32, size.height as i32))
    })
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn work_area() -> Option<(i32, i32)> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_large_and_portrait_displays_fit_the_same_table() {
        for (w, h) in [(1280, 720), (1920, 1080), (3840, 2160), (1080, 1920)] {
            let (cw, ch) = fit(Some((w, h)));
            assert!(cw < w && ch < h);
            assert!(cw >= w * 89 / 100 || ch >= h * 89 / 100);
            assert!((cw as f32 * crate::H / crate::W - ch as f32).abs() < 1.);
        }
        assert_eq!(fit(Some((1920, 1080))), (1419, 972));
        assert_eq!(fit(Some((3840, 2160))), (2838, 1944));
        assert_eq!(fit(None), fit(Some((0, 0))));
    }

    #[test]
    fn desktop_panels_and_multiple_monitors() {
        let second = (1920, 0, 2560, 1440);
        assert_eq!(intersect(second, Some(&[0, 40, 4480, 1400])), (2560, 1400));
        assert_eq!(intersect(second, Some(&[0, 0, 1920, 1080])), (2560, 1440));
        assert_eq!(intersect(second, None), (2560, 1440));
    }

    #[test]
    fn pixel_density_ignores_unlikely_monitor_sizes_and_follows_the_display_scale() {
        // 32-inch 4K: 3840 pixels over 708 mm.
        let monitor = 3840. / 708.;
        assert_eq!(density(monitor, 1.), monitor);
        assert_eq!(density(monitor, 2.), monitor / 2.);
        for reported in [0., 0.5, 100., f32::NAN] {
            assert_eq!(density(reported, 2.), 96. / 25.4);
            assert_eq!(density(reported, 1.), 138. / 25.4);
        }
    }
}
