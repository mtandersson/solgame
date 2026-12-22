//! Window settings are independent of the appearance preview and its Cancel action.
use crate::{
    appearance::{atomic_save, user_config},
    chrome::Tool,
};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub autosave: bool,
    pub zoom: u16,
    pub contrast: bool,
    pub toolbar: bool,
    pub status: bool,
    pub fullscreen: bool,
}
impl Default for View {
    fn default() -> Self {
        Self {
            autosave: solgame_app::platform::PERSISTENT,
            zoom: 100,
            contrast: false,
            toolbar: true,
            status: true,
            fullscreen: false,
        }
    }
}
thread_local! { static CURRENT:Cell<View>=Cell::new(View::default()); }
pub fn current() -> View {
    CURRENT.with(Cell::get)
}

impl View {
    fn parse(text: &str) -> Self {
        let has = |value| text.lines().any(|line| line == value);
        Self {
            autosave: !has("autosave=false"),
            zoom: text
                .lines()
                .find_map(|s| s.strip_prefix("zoom=")?.parse().ok())
                .filter(|v| matches!(v, 100 | 125 | 150 | 175 | 200))
                .unwrap_or(100),
            contrast: has("contrast=true"),
            toolbar: !has("toolbar=false"),
            status: !has("status=false"),
            fullscreen: has("fullscreen=true"),
        }
    }
    fn encode(self) -> String {
        format!(
            "toolbar={}\nstatus={}\nfullscreen={}\ncontrast={}\nzoom={}\nautosave={}\n",
            self.toolbar, self.status, self.fullscreen, self.contrast, self.zoom, self.autosave
        )
    }
    fn save(self) -> std::io::Result<()> {
        let path =
            user_config("view.conf").ok_or_else(|| std::io::Error::other("no config directory"))?;
        solgame_app::files::create_dir_all(path.parent().unwrap())?;
        atomic_save(&path, self.encode().as_bytes())
    }
}
pub fn load() {
    let view = user_config("view.conf")
        .and_then(|p| solgame_app::files::read_to_string(p).ok())
        .map(|s| View::parse(&s))
        .unwrap_or_default();
    if view.fullscreen {
        macroquad::window::set_fullscreen(true);
    }
    CURRENT.with(|c| c.set(view));
}
/// Turn high contrast on, for preferences saved with the old 'Contrast' window style.
pub fn enable_contrast() {
    let mut view = current();
    view.contrast = true;
    CURRENT.with(|c| c.set(view));
    if let Err(e) = view.save() {
        eprintln!("Could not save window settings: {e}");
    }
}
/// Follow the browser when it leaves fullscreen by itself.
#[cfg(target_arch = "wasm32")]
pub fn sync_fullscreen() {
    let mut view = current();
    view.fullscreen = solgame_app::platform::fullscreen();
    CURRENT.with(|c| c.set(view));
}
pub fn toggle(tool: Tool) {
    let mut view = current();
    match tool {
        Tool::Autosave => view.autosave = !view.autosave,
        Tool::Contrast => view.contrast = !view.contrast,
        Tool::ZoomIn => view.zoom = (view.zoom + 25).min(200),
        Tool::ZoomOut => view.zoom = view.zoom.saturating_sub(25).max(100),
        Tool::ZoomReset => view.zoom = 100,
        Tool::Toolbar => view.toolbar = !view.toolbar,
        Tool::Status => view.status = !view.status,
        Tool::Fullscreen => {
            view.fullscreen = !view.fullscreen;
            macroquad::window::set_fullscreen(view.fullscreen);
        }
        _ => return,
    }
    CURRENT.with(|c| c.set(view));
    if let Err(e) = view.save() {
        eprintln!("Could not save window settings: {e}");
    }
}

#[test]
fn view_options_round_trip() {
    assert_eq!(View::parse(""), View::default());
    for bits in 0..8 {
        let v = View {
            autosave: bits & 1 != 0,
            contrast: bits & 1 != 0,
            zoom: 100 + 25 * (bits % 5),
            toolbar: bits & 1 != 0,
            status: bits & 2 != 0,
            fullscreen: bits & 4 != 0,
        };
        assert_eq!(View::parse(&v.encode()), v);
    }
}
