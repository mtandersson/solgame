//! Window settings are independent of the appearance preview and its Cancel action.
use crate::{
    appearance::{atomic_save, user_config},
    chrome::Tool,
};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub toolbar: bool,
    pub status: bool,
    pub fullscreen: bool,
}
impl Default for View {
    fn default() -> Self {
        Self {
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
            toolbar: !has("toolbar=false"),
            status: !has("status=false"),
            fullscreen: has("fullscreen=true"),
        }
    }
    fn encode(self) -> String {
        format!(
            "toolbar={}\nstatus={}\nfullscreen={}\n",
            self.toolbar, self.status, self.fullscreen
        )
    }
    fn save(self) -> std::io::Result<()> {
        let path =
            user_config("view.conf").ok_or_else(|| std::io::Error::other("no config directory"))?;
        std::fs::create_dir_all(path.parent().unwrap())?;
        atomic_save(&path, self.encode().as_bytes())
    }
}
pub fn load() {
    let view = user_config("view.conf")
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| View::parse(&s))
        .unwrap_or_default();
    if view.fullscreen {
        macroquad::window::set_fullscreen(true);
    }
    CURRENT.with(|c| c.set(view));
}
pub fn toggle(tool: Tool) {
    let mut view = current();
    match tool {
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
            toolbar: bits & 1 != 0,
            status: bits & 2 != 0,
            fullscreen: bits & 4 != 0,
        };
        assert_eq!(View::parse(&v.encode()), v);
    }
}
