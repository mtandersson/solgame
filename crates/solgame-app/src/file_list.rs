//! A list of folders and files to choose from, for pictures and sets of cards.
use crate::screen_reader::scene;
use crate::toolkit::*;
use crate::{
    art::{plate, rgb, shortened, words},
    palette::palette,
};
use std::path::{Path, PathBuf};

pub const ROWS: usize = 13;
const ROW: f32 = 28.;

/// What the player looks for.
#[derive(Clone, Copy, Debug)]
pub struct Wanted {
    pub endings: &'static [&'static str],
    /// Says that a folder has none of them.
    pub none: &'static str,
    /// How many files a folder can be used for as a whole.
    pub whole_folder: Option<fn(&Path) -> usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Up(PathBuf),
    /// Use the folder that is shown.
    Whole(PathBuf, usize),
    Folder(PathBuf),
    File(PathBuf),
}

impl Entry {
    fn label(&self) -> String {
        let name = |path: &Path| {
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        };
        match self {
            Self::Up(_) => "Up one folder".to_owned(),
            Self::Whole(_, 1) => "Use the card in this folder".to_owned(),
            Self::Whole(_, count) => format!("Use the {count} cards in this folder"),
            Self::Folder(path) => name(path) + "/",
            Self::File(path) => name(path),
        }
    }
}

/// Folders by name, then files with the newest first.
fn list(folder: &Path, wanted: Wanted) -> std::io::Result<Vec<Entry>> {
    let (mut folders, mut files) = (Vec::new(), Vec::new());
    for entry in solgame_app::files::read_dir(folder)?.flatten() {
        let path = entry.path();
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if path.is_dir() {
            folders.push(path);
        } else if path.extension().is_some_and(|ending| {
            wanted
                .endings
                .iter()
                .any(|known| ending.eq_ignore_ascii_case(known))
        }) {
            let changed = solgame_app::files::symlink_metadata(&path).and_then(|m| m.modified());
            files.push((changed.ok(), path));
        }
    }
    folders.sort_by_key(|path| path.to_string_lossy().to_lowercase());
    files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let up = folder.parent().map(|parent| Entry::Up(parent.into()));
    let whole = wanted
        .whole_folder
        .map(|count| count(folder))
        .filter(|&count| count > 0)
        .map(|count| Entry::Whole(folder.into(), count));
    Ok(up
        .into_iter()
        .chain(whole)
        .chain(folders.into_iter().map(Entry::Folder))
        .chain(files.into_iter().map(|(_, path)| Entry::File(path)))
        .collect())
}

pub struct FileList {
    wanted: Wanted,
    /// Where the list is on screen, `ROWS` rows high.
    corner: Vec2,
    width: f32,
    folder: PathBuf,
    entries: Vec<Entry>,
    selected: usize,
    scroll: usize,
}

impl FileList {
    pub fn new(wanted: Wanted, corner: Vec2, width: f32) -> Self {
        Self {
            wanted,
            corner,
            width,
            folder: PathBuf::new(),
            entries: Vec::new(),
            selected: 0,
            scroll: 0,
        }
    }

    /// Start in `folder`. An unreadable one still leaves a way to the others.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start(&mut self, folder: &Path) {
        for folder in folder.ancestors() {
            if self.go_to(folder.to_owned()) && !self.entries.is_empty() {
                break;
            }
        }
    }

    fn row(&self, index: usize) -> Rect {
        let y = self.corner.y + ROW * index as f32;
        Rect::new(self.corner.x, y, self.width, ROW - 2.)
    }

    /// `false` when the folder cannot be opened.
    pub fn go_to(&mut self, folder: PathBuf) -> bool {
        let Ok(entries) = list(&folder, self.wanted) else {
            return false;
        };
        // Coming up from a folder, stand on it. Otherwise on what can be used.
        self.selected = entries
            .iter()
            .position(|entry| matches!(entry, Entry::Folder(path) if *path == self.folder))
            .or_else(|| entries.iter().position(|e| matches!(e, Entry::Whole(..))))
            .unwrap_or(0);
        self.scroll = 0;
        self.entries = entries;
        self.folder = folder;
        self.follow();
        true
    }

    fn follow(&mut self) {
        self.scroll = self
            .scroll
            .clamp((self.selected + 1).saturating_sub(ROWS), self.selected);
    }

    pub fn selected(&self) -> Option<Entry> {
        self.entries.get(self.selected).cloned()
    }

    /// Select the row at `mouse`.
    pub fn point(&mut self, mouse: Vec2) -> bool {
        let at = (0..ROWS).find(|&index| self.row(index).contains(mouse));
        let index = at
            .map(|index| index + self.scroll)
            .filter(|&index| index < self.entries.len());
        self.selected = index.unwrap_or(self.selected);
        index.is_some()
    }

    /// Arrow keys and the wheel move about; Backspace gives the folder above.
    pub fn keys(&mut self) -> Option<PathBuf> {
        use KeyCode::*;
        let last = self.entries.len().saturating_sub(1);
        let step = |down, up, by: isize| {
            by * (is_key_pressed(down) as isize - is_key_pressed(up) as isize)
        };
        let moved = step(Down, Up, 1) + step(PageDown, PageUp, ROWS as isize - 1);
        if is_key_pressed(Home) {
            self.selected = 0;
        } else if is_key_pressed(End) {
            self.selected = last;
        }
        if moved != 0 || is_key_pressed(Home) || is_key_pressed(End) {
            self.selected = self.selected.saturating_add_signed(moved).min(last);
            self.follow();
        }
        let wheel = mouse_wheel().1;
        if wheel != 0. {
            let by = if wheel > 0. { -3 } else { 3 };
            let most = self.entries.len().saturating_sub(ROWS);
            self.scroll = self.scroll.saturating_add_signed(by).min(most);
        }
        match self.entries.first() {
            Some(Entry::Up(parent)) if is_key_pressed(Backspace) => Some(parent.clone()),
            _ => None,
        }
    }

    pub fn paint(&self, mouse: Vec2) {
        let p = palette();
        let whole = Rect::new(self.corner.x, self.corner.y, self.width, ROW * ROWS as f32);
        let path = self.folder.display().to_string();
        let path = shortened(&path, 14., whole.w);
        words(&path, whole.x + 2., whole.y - 12., 14., rgb(p.muted));
        let shown = self.entries.iter().enumerate().skip(self.scroll).take(ROWS);
        for (at, (index, entry)) in shown.enumerate() {
            let r = self.row(at);
            let selected = index == self.selected;
            scene::row(r, selected);
            if selected || r.contains(mouse) {
                plate(r, 4., rgb(if selected { p.button } else { p.selected }));
            }
            let ink = match (selected, entry) {
                (true, _) => 0xffffff,
                (_, Entry::File(_)) => p.ink,
                _ => p.accent,
            };
            let label = shortened(&entry.label(), 16., r.w - 24.).into_owned();
            words(&label, r.x + 8., r.y + 18., 16., rgb(ink));
        }
        let usable = |entry: &Entry| matches!(entry, Entry::File(_) | Entry::Whole(..));
        if !self.entries.iter().any(usable) {
            let y = self.row(self.entries.len().min(ROWS - 1)).y + 40.;
            if y < whole.bottom() {
                words(self.wanted.none, whole.x + 8., y, 15., rgb(p.muted));
            }
        }
        // How far down the list this is.
        let count = self.entries.len();
        if count > ROWS {
            let bar = Rect::new(whole.right() - 5., whole.y, 4., whole.h);
            plate(bar, 2., rgb(p.bar));
            let part = |rows: usize| bar.h * rows as f32 / count as f32;
            let thumb = Rect::new(bar.x, bar.y + part(self.scroll), bar.w, part(ROWS));
            plate(thumb, 2., rgb(p.muted));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_lists_folders_and_then_the_newest_files() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-pictures-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Trips"))?;
        std::fs::create_dir_all(dir.join(".hidden"))?;
        for (name, age) in [("old.JPG", 100), ("new.png", 0), ("notes.txt", 0)] {
            let time = std::time::SystemTime::now() - std::time::Duration::from_secs(age);
            std::fs::File::create(dir.join(name))?.set_modified(time)?;
        }
        let mut wanted = Wanted {
            endings: &["png", "jpg"],
            none: "",
            whole_folder: None,
        };
        let labels = |wanted| -> std::io::Result<Vec<_>> {
            Ok(list(&dir, wanted)?.iter().map(Entry::label).collect())
        };
        let usual = ["Up one folder", "Trips/", "new.png", "old.JPG"];
        assert_eq!(labels(wanted)?, usual);
        wanted.whole_folder = Some(|_| 52);
        assert_eq!(labels(wanted)?[1], "Use the 52 cards in this folder");
        std::fs::remove_dir_all(dir)
    }
}
