//! Game > Back up and restore (#892): save everything the player keeps to one
//! file, and add such a file to what is here. See `solgame_app::backup`.
use crate::screen_reader::scene;
use crate::toolkit::*;
use crate::{
    art::{fitted, rgb, shortened, words},
    daily, dialog_style,
    file_picker::{self, FilePicker, Selection},
    palette::palette,
    viewport::ModalFrame,
};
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
    ModalFrame::around(PANEL)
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
    picker: Box<dyn FilePicker>,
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

fn find(folders: Option<&Folders>, picker: &dyn FilePicker) -> Vec<Found> {
    let mut found: Vec<_> = picker
        .downloads(backup::EXTENSION)
        .into_iter()
        .map(|path| Found {
            label: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            path,
        })
        .collect();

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
        let picker = file_picker::system();
        Self {
            lacks_table,
            loses_table: lacks_table || table.is_some() && !autosave,
            table: table.and_then(Result::ok),
            found: find(folders.as_ref(), picker.as_ref()),
            picker,
            folders,
            focus: 0,
            message: None,
            chosen: None,
        }
    }

    fn items(&self) -> Vec<(Item, Rect)> {
        let mut items = vec![(Item::Save, SAVE)];
        let first = if self.picker.external() {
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
        let saved = made.and_then(|backup| {
            let stem = format!("solgame-{}", day(backup.made()));
            let target = self
                .picker
                .export(&stem, backup::EXTENSION, &backup.encode())?;
            Ok(match target {
                Some(path) => format!("Saved {}", path.display()),
                None => format!(
                    "{stem}.{} was sent to your browser for download",
                    backup::EXTENSION
                ),
            })
        });
        match saved {
            Ok(mut text) => {
                if self.lacks_table {
                    text.push_str(", without the deal on the table");
                }
                self.found = find(self.folders.as_ref(), self.picker.as_ref());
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
        let (path, label) = (path.clone(), label.clone());
        self.open_path(&path, label);
    }

    fn open_path(&mut self, path: &Path, label: String) {
        let small = fs::symlink_metadata(path).map(|m| m.len() <= backup::MAX_BYTES as u64);
        match small.and_then(|small| {
            if small {
                fs::read(path).map(Some)
            } else {
                Ok(None)
            }
        }) {
            Ok(Some(bytes)) => self.choose(label, &bytes),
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
        match self.picker.poll() {
            Some(Selection::Local { path, bytes }) => {
                let name = path.file_name().map_or_else(
                    || "The dropped file".into(),
                    |n| n.to_string_lossy().into_owned(),
                );
                match bytes {
                    Some(bytes) => self.choose(name, &bytes),
                    None => self.open_path(&path, name),
                }
            }
            Some(Selection::Bytes(bytes)) => self.choose("The chosen file".into(), &bytes),
            Some(Selection::TooLarge) => self.fail(backup::Error::TooLarge.message()),
            Some(Selection::Unreadable) => self.fail("Could not read this file."),
            None => (),
        }
    }

    pub fn input(&mut self, clicked: bool) -> Outcome {
        use KeyCode::*;
        let mouse = frame().cursor();
        let enter = keys::confirm();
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
        let back = is_key_pressed(Up) || is_key_pressed(Tab) && keys::shift();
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
                    self.picker.request(&[backup::EXTENSION]);
                }
                Item::Close => return Outcome::Close,
            }
        }
        Outcome::Open
    }

    pub fn draw(&self) {
        frame().show(|mouse| {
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
            let size = fitted(text, 15., 580.).max(11.);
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
                    scene::row(r, focused);
                    if focused || r.contains(mouse) {
                        let color = if focused { p.selected } else { p.bar };
                        crate::art::plate(r, 4., rgb(color));
                    }
                    let label = shortened(&self.found[at].label, 16., r.w - 20.);
                    words(&label, r.x + 10., r.y + 19., 16., rgb(p.ink));
                }
            }
        }
        if self.found.is_empty() && !self.picker.external() {
            line(
                "There is no backup in your downloads folder.",
                345.,
                16.,
                p.muted,
            );
        }
        // Files cannot be dropped on the window on Windows.
        if solgame_app::platform::CAN_DROP_FILES {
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
