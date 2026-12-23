//! Game > Back up and restore (#892): save everything the player keeps to one
//! file, and add such a file to what is here. See `solgame_app::backup`.
use crate::{
    art::{rgb, shortened, text_width, words},
    daily, dialog_style,
    palette::palette,
    viewport::ModalFrame,
};
use macroquad::prelude::*;
use solgame_app::{
    backup::{self, Backup, Folders, Summary},
    files as fs, platform,
};
use solgame_core::engine::save::SaveGame;
use std::{
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const PANEL: Rect = Rect::new(180., 110., 640., 456.);
const SAVE: Rect = Rect::new(210., 200., 200., 38.);
const CHOOSE: Rect = Rect::new(210., 330., 200., 38.);
const CLOSE: Rect = Rect::new(660., 510., 130., 36.);
const BACK: Rect = Rect::new(210., 510., 130., 36.);
const IMPORT: Rect = Rect::new(560., 510., 230., 36.);
const ROWS: usize = 5;

fn row(index: usize) -> Rect {
    Rect::new(210., 326. + index as f32 * 32., 580., 28.)
}

fn frame() -> ModalFrame {
    ModalFrame::for_window(PANEL.size(), PANEL.h, PANEL.point())
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Open,
    Close,
    /// A checked backup waits; it is added when Solgame starts again.
    Restart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Save,
    File(usize),
    Choose,
    Close,
}

struct Found {
    path: PathBuf,
    label: String,
}

struct Chosen {
    backup: Backup,
    name: String,
    summary: Summary,
}

pub struct Dialog {
    folders: Option<Folders>,
    table: Option<SaveGame>,
    /// The deal on the table cannot be saved, so a backup lacks it.
    lacks_table: bool,
    /// The deal on the table is not kept when Solgame closes.
    loses_table: bool,
    found: Vec<Found>,
    focus: usize,
    message: Option<(String, bool)>,
    chosen: Option<Chosen>,
}

fn day(time: SystemTime) -> String {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let (y, m, d) = daily::civil((since.as_secs() / 86_400) as daily::Day);
    format!("{y:04}-{m:02}-{d:02}")
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// The folder the player expects a saved file in.
#[cfg(not(target_arch = "wasm32"))]
fn downloads() -> Option<PathBuf> {
    user_folder("DOWNLOAD", "Downloads")
}

/// One of the player's own folders, or their home folder without it. `key` names
/// it in `user-dirs.dirs`, `usual` everywhere else.
#[cfg(not(target_arch = "wasm32"))]
pub fn user_folder(key: &str, usual: &str) -> Option<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .filter(|home| home.is_absolute())?;
    let named = (cfg!(target_os = "linux"))
        .then(|| {
            let config = fs::config_dir()?.with_file_name("user-dirs.dirs");
            folder_setting(&std::fs::read_to_string(config).ok()?, key, &home)
        })
        .flatten();
    named
        .into_iter()
        .chain([home.join(usual)])
        .find(|dir| dir.is_dir())
        .or(Some(home))
}

/// The folder in `user-dirs.dirs`, where desktops name it in the player's language.
#[cfg(not(target_arch = "wasm32"))]
fn folder_setting(text: &str, key: &str, home: &Path) -> Option<PathBuf> {
    let value = text
        .lines()
        .find_map(|line| line.trim().strip_prefix(&format!("XDG_{key}_DIR=")))?
        .trim_matches('"');
    match value.strip_prefix("$HOME") {
        Some(rest) => Some(home.join(rest.trim_start_matches('/'))),
        None => Some(PathBuf::from(value)).filter(|path| path.is_absolute()),
    }
}

/// Save under a name that is not taken, and say where.
#[cfg(not(target_arch = "wasm32"))]
fn save_file(dir: &Path, date: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    use std::io::{Error, ErrorKind, Write as _};
    for n in 1..1000 {
        let suffix = if n == 1 {
            String::new()
        } else {
            format!("-{n}")
        };
        let path = dir.join(format!("solgame-{date}{suffix}.{}", backup::EXTENSION));
        let mut file = match std::fs::File::create_new(&path) {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            file => file?,
        };
        let written = file.write_all(bytes).and_then(|()| file.sync_all());
        if let Err(error) = written {
            drop(file);
            let _ = std::fs::remove_file(&path);
            return Err(error);
        }
        return Ok(path);
    }
    Err(Error::other("Too many backups of this day"))
}

/// Backups in `dir`, newest first.
#[cfg(not(target_arch = "wasm32"))]
fn find_backups(dir: &Path) -> Vec<Found> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|e| e == backup::EXTENSION)
        })
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            meta.is_file()
                .then_some((meta.modified().unwrap_or(UNIX_EPOCH), entry.path()))
        })
        .collect();
    files.sort_by(|a, b| b.cmp(a));
    files
        .into_iter()
        .map(|(_, path)| Found {
            label: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            path,
        })
        .collect()
}

fn find(folders: Option<&Folders>) -> Vec<Found> {
    #[cfg(not(target_arch = "wasm32"))]
    let mut found = downloads()
        .map(|dir| find_backups(&dir))
        .unwrap_or_default();
    #[cfg(target_arch = "wasm32")]
    let mut found = Vec::new();
    let before = folders
        .map(Folders::before_import)
        .filter(|path| fs::symlink_metadata(path).is_ok());
    found.truncate(ROWS - usize::from(before.is_some()));
    found.extend(before.map(|path| Found {
        path,
        label: "Settings from before the last import".into(),
    }));
    found
}

impl Dialog {
    /// `table` is the unfinished deal being played, or why it cannot be saved.
    pub fn open(table: Option<Result<SaveGame, String>>, autosave: bool) -> Self {
        let lacks_table = matches!(table, Some(Err(_)));
        let folders = Folders::for_user().ok();
        Self {
            lacks_table,
            loses_table: lacks_table || table.is_some() && !autosave,
            table: table.and_then(Result::ok),
            found: find(folders.as_ref()),
            folders,
            focus: 0,
            message: None,
            chosen: None,
        }
    }

    fn items(&self) -> Vec<(Item, Rect)> {
        let mut items = vec![(Item::Save, SAVE)];
        let first = if cfg!(target_arch = "wasm32") {
            items.push((Item::Choose, CHOOSE));
            2
        } else {
            0
        };
        items.extend((0..self.found.len()).map(|i| (Item::File(i), row(i + first))));
        items.push((Item::Close, CLOSE));
        items
    }

    fn fail(&mut self, text: impl Into<String>) {
        self.message = Some((text.into(), true));
    }

    fn save(&mut self) {
        let made = self
            .folders
            .as_ref()
            .ok_or_else(|| std::io::Error::other("No user data directory"))
            .and_then(|folders| folders.backup(self.table.as_ref()));
        // Only the desktop branch can fail.
        #[cfg_attr(target_arch = "wasm32", allow(clippy::bind_instead_of_map))]
        let saved = made.and_then(|backup| {
            let (date, bytes) = (day(backup.made()), backup.encode());
            #[cfg(target_arch = "wasm32")]
            {
                let name = format!("solgame-{date}.{}", backup::EXTENSION);
                platform::download(&name, &bytes);
                Ok(format!("{name} is in your browser's downloads"))
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let dir = downloads().ok_or_else(|| std::io::Error::other("No home folder"))?;
                save_file(&dir, &date, &bytes).map(|path| format!("Saved {}", path.display()))
            }
        });
        match saved {
            Ok(mut text) => {
                if self.lacks_table {
                    text.push_str(", without the deal on the table");
                }
                self.found = find(self.folders.as_ref());
                self.message = Some((text, false));
            }
            Err(error) => {
                eprintln!("Could not save a backup: {error}");
                self.fail("Could not save a backup. Check the free space and the folder.");
            }
        }
    }

    fn choose(&mut self, name: String, bytes: &[u8]) {
        let result = Backup::decode(bytes)
            .map_err(backup::Error::message)
            .and_then(|backup| {
                let here = self
                    .folders
                    .as_ref()
                    .and_then(|folders| folders.backup(None).ok())
                    .ok_or("Could not read what is kept here. Nothing was changed.")?;
                let summary = backup.compare(&here)?;
                Ok(Chosen {
                    backup,
                    name,
                    summary,
                })
            });
        match result {
            Ok(chosen) => {
                self.chosen = Some(chosen);
                self.message = None;
            }
            Err(text) => self.fail(text),
        }
    }

    fn open_file(&mut self, index: usize) {
        let Some(Found { path, label }) = self.found.get(index) else {
            return;
        };
        let small = fs::symlink_metadata(path).map(|m| m.len() <= backup::MAX_BYTES as u64);
        match small.and_then(|small| {
            if small {
                fs::read(path).map(Some)
            } else {
                Ok(None)
            }
        }) {
            Ok(Some(bytes)) => self.choose(label.clone(), &bytes),
            Ok(None) => self.fail(backup::Error::TooLarge.message()),
            Err(_) => self.fail("Could not read this file."),
        }
    }

    fn import(&mut self) -> Outcome {
        let (Some(chosen), Some(folders)) = (&self.chosen, &self.folders) else {
            return Outcome::Open;
        };
        if !platform::keeps_files() {
            self.chosen = None;
            self.fail("This browser is not saving Solgame, so nothing can be imported.");
            return Outcome::Open;
        }
        match folders.stage(&chosen.backup) {
            Ok(()) => Outcome::Restart,
            Err(error) => {
                eprintln!("Could not prepare the import: {error}");
                self.chosen = None;
                self.fail("Could not import. Nothing was changed.");
                Outcome::Open
            }
        }
    }

    /// Files dropped on the window or picked in the browser.
    fn take_files(&mut self) {
        let dropped = get_dropped_files().into_iter().next().map(|file| {
            let name = file
                .path
                .as_deref()
                .and_then(Path::file_name)
                .map_or("The dropped file".into(), |n| {
                    n.to_string_lossy().into_owned()
                });
            let bytes = file
                .bytes
                .or_else(|| fs::read(file.path?).ok())
                .unwrap_or_default();
            (name, bytes)
        });
        #[cfg(target_arch = "wasm32")]
        let dropped = dropped.or_else(|| Some(("The chosen file".into(), platform::picked()?)));
        if let Some((name, bytes)) = dropped {
            self.choose(name, &bytes);
        }
    }

    pub fn input(&mut self, clicked: bool) -> Outcome {
        use KeyCode::*;
        let mouse = frame().cursor();
        let enter = is_key_pressed(Enter) || is_key_pressed(KpEnter);
        let escape = is_key_pressed(Escape) || clicked && !PANEL.contains(mouse);
        self.take_files();
        if self.chosen.is_some() {
            if escape || clicked && BACK.contains(mouse) {
                self.chosen = None;
            } else if enter || clicked && IMPORT.contains(mouse) {
                return self.import();
            }
            return Outcome::Open;
        }
        let items = self.items();
        let back = is_key_pressed(Up)
            || is_key_pressed(Tab) && (is_key_down(LeftShift) || is_key_down(RightShift));
        if back {
            self.focus = (self.focus + items.len() - 1) % items.len();
        } else if is_key_pressed(Down) || is_key_pressed(Tab) {
            self.focus = (self.focus + 1) % items.len();
        }
        self.focus = self.focus.min(items.len() - 1);
        if clicked {
            if let Some(at) = items.iter().position(|(_, r)| r.contains(mouse)) {
                self.focus = at;
            } else {
                return if escape {
                    Outcome::Close
                } else {
                    Outcome::Open
                };
            }
        }
        if escape {
            return Outcome::Close;
        }
        if enter || clicked {
            match items[self.focus].0 {
                Item::Save => self.save(),
                Item::File(index) => self.open_file(index),
                Item::Choose => {
                    #[cfg(target_arch = "wasm32")]
                    platform::pick(&format!(".{}", backup::EXTENSION));
                }
                Item::Close => return Outcome::Close,
            }
        }
        Outcome::Open
    }

    pub fn draw(&self) {
        let frame = frame();
        let mouse = frame.cursor();
        frame.paint(|| {
            frame.scrim(dialog_style::SCRIM);
            dialog_style::panel(PANEL);
            match &self.chosen {
                Some(chosen) => self.paint_chosen(chosen, mouse),
                None => self.paint_start(mouse),
            }
        });
    }

    fn paint_start(&self, mouse: Vec2) {
        let p = palette();
        let line = |text: &str, y, size, color| words(text, 210., y, size, rgb(color));
        line("Back up and restore", 150., 26., p.ink);
        line(
            "One file with your statistics, settings, favourites, notes, own rules and saved deals.",
            182.,
            14.,
            p.muted,
        );
        if let Some((text, failed)) = &self.message {
            let color = if *failed { dialog_style::red(p) } else { p.ink };
            let size = (15. * 580. / text_width(text, 15.).max(1.)).clamp(11., 15.);
            line(&shortened(text, size, 580.), 262., size, color);
        }
        dialog_style::rule(210., 276., 580.);
        line("Restore from a backup", 306., 19., p.ink);
        for (index, (item, r)) in self.items().into_iter().enumerate() {
            let focused = index == self.focus;
            match item {
                Item::Save => {
                    dialog_style::button(r, "Save a backup", 18., true, focused, mouse);
                }
                Item::Choose => {
                    dialog_style::button(r, "Choose a file…", 18., false, focused, mouse);
                }
                Item::Close => dialog_style::button(r, "Close", 18., false, focused, mouse),
                Item::File(at) => {
                    if focused || r.contains(mouse) {
                        let color = if focused { p.selected } else { p.bar };
                        crate::art::plate(r, 4., rgb(color));
                    }
                    let label = shortened(&self.found[at].label, 16., r.w - 20.);
                    words(&label, r.x + 10., r.y + 19., 16., rgb(p.ink));
                }
            }
        }
        if self.found.is_empty() && !cfg!(target_arch = "wasm32") {
            line(
                "There is no backup in your downloads folder.",
                345.,
                16.,
                p.muted,
            );
        }
        // Miniquad does not pass on what is dropped on Windows (#974).
        if !cfg!(windows) {
            line(
                "You can also drop a backup on this window.",
                533.,
                14.,
                p.muted,
            );
        }
    }

    fn paint_chosen(&self, chosen: &Chosen, mouse: Vec2) {
        let p = palette();
        words("Import this backup?", 210., 150., 26., rgb(p.ink));
        let from = format!("{} · made {}", chosen.name, day(chosen.backup.made()));
        words(&shortened(&from, 15., 580.), 210., 178., 15., rgb(p.muted));
        dialog_style::rule(210., 194., 580.);
        let mut y = 222.;
        for text in contents(chosen.summary) {
            words(&text, 210., y, 16., rgb(p.ink));
            y += 25.;
        }
        y += 8.;
        for text in [
            "Settings are replaced. Lists and statistics are added together.",
            "Where both have a note or another unfinished deal, the one here stays.",
        ] {
            words(text, 210., y, 15., rgb(p.muted));
            y += 22.;
        }
        if self.loses_table {
            let text = "The deal on the table is not saved automatically and will be lost.";
            words(text, 210., y, 15., rgb(dialog_style::red(p)));
        }
        dialog_style::button(BACK, "Back (Esc)", 18., false, false, mouse);
        dialog_style::button(IMPORT, "Import and restart", 18., true, false, mouse);
    }
}

/// What a backup holds, one line each; nothing is said about what it lacks.
fn contents(s: Summary) -> Vec<String> {
    let mut lines = vec![format!(
        "{} in the statistics, {} new here",
        plural(s.deals, "deal", "deals"),
        s.new_deals
    )];
    for (count, one, many) in [
        (s.unfinished, "unfinished deal", "unfinished deals"),
        (s.favourites, "favourite", "favourites"),
        (s.own_rules, "game with own rules", "games with own rules"),
        (s.notes, "note", "notes"),
    ] {
        if count > 0 {
            lines.push(plural(count, one, many));
        }
    }
    if s.outdated > 0 {
        let count = plural(s.outdated, "unfinished deal", "unfinished deals");
        lines.push(format!("{count} left out: the rules have changed"));
    }
    if s.settings {
        lines.push("Settings for looks, sound and play".into());
    }
    lines
}

/// What the player reads after the restart.
pub fn report(result: std::io::Result<Summary>) -> String {
    match result {
        Ok(summary) => format!(
            "Backup imported. {} added to the statistics.",
            plural(summary.new_deals, "deal", "deals")
        ),
        Err(error) => {
            eprintln!("Could not import the backup: {error}");
            "Could not import the whole backup.".into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backups_get_a_free_name_and_are_listed_newest_first() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-downloads-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let first = save_file(&dir, "2026-12-23", b"one")?;
        let second = save_file(&dir, "2026-12-23", b"two")?;
        assert!(second.ends_with("solgame-2026-12-23-2.solgame"));
        std::fs::write(dir.join("other.txt"), "x")?;
        std::fs::File::options()
            .write(true)
            .open(&first)?
            .set_modified(UNIX_EPOCH)?;
        let found: Vec<_> = find_backups(&dir).into_iter().map(|f| f.path).collect();
        assert_eq!(found, [second, first]);
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn the_downloads_folder_may_have_another_name() {
        let home = Path::new("/home/x");
        let text = "# c\nXDG_DOWNLOAD_DIR=\"$HOME/Hämtningar\"\n";
        assert_eq!(
            folder_setting(text, "DOWNLOAD", home),
            Some(home.join("Hämtningar"))
        );
        let absolute = "XDG_DOWNLOAD_DIR=\"/data/dl\"";
        assert_eq!(
            folder_setting(absolute, "DOWNLOAD", home),
            Some("/data/dl".into())
        );
        assert_eq!(folder_setting("", "DOWNLOAD", home), None);
    }

    #[test]
    fn everything_fits_and_nothing_overlaps() {
        assert!(row(ROWS - 1).bottom() < CLOSE.y);
        assert!(SAVE.bottom() < 262. && !BACK.overlaps(&IMPORT));
        crate::viewport::assert_modal_fits(
            |client| ModalFrame::at(client, PANEL.size(), PANEL.h, PANEL.point()),
            &[SAVE, row(ROWS - 1), CLOSE, BACK, IMPORT],
        );
        let full = Summary {
            deals: 1,
            new_deals: 1,
            unfinished: 2,
            outdated: 1,
            notes: 1,
            settings: true,
            favourites: 3,
            own_rules: 1,
        };
        let lines = contents(full);
        assert_eq!(lines[0], "1 deal in the statistics, 1 new here");
        // Three more lines of explanation follow above the buttons.
        assert!(222. + lines.len() as f32 * 25. + 8. + 3. * 22. < BACK.y);
        assert_eq!(contents(Summary::default()).len(), 1);
    }
}
