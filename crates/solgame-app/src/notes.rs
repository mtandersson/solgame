//! Private plain-text notes on a patience or on one numbered deal (#503).
//!
//! Notes live only in the player's own config folder (`notes/<game>.txt` for
//! every deal of a patience, `notes/<game>@<deal>.txt` for one deal). Nothing
//! else reads them, except a backup the player makes (#892): they never change a
//! deal, and no save file or history record includes them.
use crate::screen_reader::scene;
use crate::toolkit::*;
use crate::{
    appearance::{atomic_save, user_config},
    art::{longest, plate, rgb, words},
    daily, dialog_style,
    palette::palette,
};
use std::path::PathBuf;

/// Longest note, in characters. Keeps the file and the panel small.
const MAX_CHARS: usize = 2_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Every deal of the patience.
    Patience,
    /// Only this numbered deal.
    Deal,
}

fn path(key: &str, scope: Scope, seed: u64) -> Option<PathBuf> {
    // Keys are registry ids; refuse anything that could leave the notes folder.
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    user_config(&match scope {
        Scope::Patience => format!("notes/{key}.txt"),
        Scope::Deal => format!("notes/{key}@{seed}.txt"),
    })
}

/// The note of `key`; a game that earlier builds stored under another key
/// (Golf was "golf") still shows the note written there until it is saved anew.
fn load_for(key: &str, scope: Scope, seed: u64) -> String {
    let own = path(key, scope, seed);
    let found = is_saved(&own);
    if !found {
        for alias in earlier_keys(key) {
            let old = path(alias, scope, seed);
            if is_saved(&old) {
                return load(&old);
            }
        }
    }
    load(&own)
}

fn is_saved(path: &Option<PathBuf>) -> bool {
    path.as_ref()
        .is_some_and(|path| solgame_app::files::exists(path).unwrap_or(false))
}

fn load(path: &Option<PathBuf>) -> String {
    use std::io::Read;
    let Some(path) = path else {
        return String::new();
    };
    let mut bytes = Vec::new();
    let read = solgame_app::files::File::open(path)
        .and_then(|file| file.take(4 * MAX_CHARS as u64).read_to_end(&mut bytes));
    if read.is_err() {
        return String::new();
    }
    String::from_utf8_lossy(&bytes)
        .chars()
        .take(MAX_CHARS)
        .collect()
}

fn save_for(key: &str, scope: Scope, seed: u64, text: &str) -> std::io::Result<()> {
    store(&path(key, scope, seed), text)?;
    // Clearing must also remove what was written under an earlier key, or
    // that note would come back the next time.
    if text.trim().is_empty() {
        for alias in earlier_keys(key) {
            store(&path(alias, scope, seed), "")?;
        }
    }
    Ok(())
}

/// Keys earlier builds stored this game under (Golf was "golf").
fn earlier_keys(key: &str) -> impl Iterator<Item = &'static str> + '_ {
    solgame_app::spec_game::SpecGame::from_key(key)
        .into_iter()
        .flat_map(|game| game.aliases())
        .filter(move |alias| *alias != key)
}

/// An empty note removes its file, so deleting is just clearing.
fn store(path: &Option<PathBuf>, text: &str) -> std::io::Result<()> {
    let Some(path) = path else {
        return Err(std::io::Error::other("No user data directory"));
    };
    if text.trim().is_empty() {
        return match solgame_app::files::remove_file(path) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        };
    }
    atomic_save(path, text.as_bytes())
}

const ORIGIN: Vec2 = vec2(200., 120.);
const PANEL: Rect = Rect::new(200., 120., 600., 440.);
const TAB_PATIENCE: Rect = Rect::new(220., 168., 200., 30.);
const TAB_DEAL: Rect = Rect::new(430., 168., 200., 30.);
const TEXT: Rect = Rect::new(220., 208., 560., 232.);
const INSERT: Rect = Rect::new(220., 456., 190., 34.);
const DELETE: Rect = Rect::new(420., 456., 150., 34.);
const DONE: Rect = Rect::new(640., 456., 140., 34.);
const LINE: f32 = 20.;
const SIZE: f32 = 16.;

fn frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::for_window(PANEL.size(), PANEL.h, ORIGIN)
}

pub struct Notes {
    key: String,
    title: String,
    seed: u64,
    scope: Scope,
    text: String,
    failed: bool,
    /// Edited since the last successful save, so merely looking never rewrites a file.
    dirty: bool,
}

pub enum Outcome {
    Open,
    Close,
}

impl Notes {
    pub fn open(key: &str, title: &str, seed: u64) -> Self {
        let mut notes = Self {
            key: key.to_string(),
            title: title.to_string(),
            seed,
            scope: Scope::Patience,
            text: String::new(),
            failed: false,
            dirty: false,
        };
        notes.text = load_for(&notes.key, notes.scope, notes.seed);
        notes
    }

    fn path(&self) -> Option<PathBuf> {
        path(&self.key, self.scope, self.seed)
    }

    /// Whether closing the page now would lose typed text.
    #[cfg(target_arch = "wasm32")]
    pub fn unsaved(&self) -> bool {
        self.dirty
    }

    fn save(&mut self) -> bool {
        if !self.dirty {
            return true;
        }
        match save_for(&self.key, self.scope, self.seed, &self.text) {
            Ok(()) => {
                self.failed = false;
                self.dirty = false;
                true
            }
            Err(error) => {
                self.failed = true;
                eprintln!("Could not save the note: {error}");
                false
            }
        }
    }

    /// Saves and closes. A failed save keeps the panel open with its warning;
    /// asking again after that gives up on the text.
    fn finish(&mut self) -> Outcome {
        let retry = self.failed;
        if self.save() || retry {
            Outcome::Close
        } else {
            Outcome::Open
        }
    }

    fn switch(&mut self, scope: Scope) {
        if scope != self.scope && self.save() {
            self.scope = scope;
            self.text = load_for(&self.key, self.scope, self.seed);
        }
    }

    fn insert_stamp(&mut self) {
        let (y, m, d) = daily::civil(daily::today());
        let stamp = format!(
            "{} · deal #{} · {y:04}-{m:02}-{d:02}\n",
            self.title, self.seed
        );
        if !self.text.is_empty() && !self.text.ends_with('\n') {
            self.text.push('\n');
        }
        self.push(&stamp);
    }

    fn push(&mut self, s: &str) {
        for c in s.chars() {
            if self.text.chars().count() < MAX_CHARS {
                self.text.push(c);
                self.dirty = true;
            }
        }
    }

    /// One frame of input. Closing saves the note; Delete removes it.
    pub fn input(&mut self, clicked: bool) -> Outcome {
        use KeyCode::*;
        let mouse = frame().cursor();
        self.push(&keys::typed());
        if is_key_pressed(Backspace) {
            self.dirty |= self.text.pop().is_some();
        }
        if keys::confirm() {
            self.push("\n");
        }
        if is_key_pressed(Tab) {
            self.switch(match self.scope {
                Scope::Patience => Scope::Deal,
                Scope::Deal => Scope::Patience,
            });
        }
        if is_key_pressed(Escape) || (clicked && !PANEL.contains(mouse)) {
            return self.finish();
        }
        if clicked {
            if TAB_PATIENCE.contains(mouse) {
                self.switch(Scope::Patience);
            } else if TAB_DEAL.contains(mouse) {
                self.switch(Scope::Deal);
            } else if INSERT.contains(mouse) {
                self.insert_stamp();
            } else if DELETE.contains(mouse) {
                self.dirty |= !self.text.is_empty() || is_saved(&self.path());
                self.text.clear();
                self.save();
            } else if DONE.contains(mouse) {
                return self.finish();
            }
        }
        Outcome::Open
    }

    pub fn draw(&self) {
        frame().show(|mouse| {
            self.paint(mouse);
        });
    }

    fn paint(&self, mouse: Vec2) {
        let p = palette();
        dialog_style::panel(PANEL);
        words(
            &format!("Notes · {}", self.title),
            220.,
            152.,
            22.,
            rgb(p.ink),
        );
        for (rect, label, scope) in [
            (TAB_PATIENCE, "Every deal (Tab)", Scope::Patience),
            (
                TAB_DEAL,
                &format!("This deal #{}", self.seed)[..],
                Scope::Deal,
            ),
        ] {
            let on = self.scope == scope;
            plate(
                rect,
                4.,
                rgb(if on {
                    p.button
                } else if rect.contains(mouse) {
                    p.selected
                } else {
                    p.bar
                }),
            );
            scene::button(rect, false);
            let ink = if on { WHITE } else { rgb(p.ink) };
            words(label, rect.x + 10., rect.y + 21., 15., ink);
        }
        plate(TEXT, 5., rgb(p.bar));
        let rows = (TEXT.h / LINE) as usize - 1;
        let lines = wrap(&self.text, TEXT.w - 20., |line| {
            crate::art::text_width(line, SIZE)
        });
        let first = lines.len().saturating_sub(rows);
        for (i, line) in lines[first..].iter().enumerate() {
            words(
                line,
                TEXT.x + 10.,
                TEXT.y + 22. + i as f32 * LINE,
                SIZE,
                rgb(p.ink),
            );
        }
        scene::named(TEXT, true, || "Note".into());
        if self.text.is_empty() {
            words(
                "Type a note. It stays on this computer.",
                TEXT.x + 10.,
                TEXT.y + 22.,
                SIZE,
                rgb(p.muted),
            );
        } else if ((crate::ui_time::seconds() * 2.) as u64).is_multiple_of(2) {
            // A caret after the last character.
            let last = lines.last().map_or("", String::as_str);
            let x = TEXT.x + 10. + crate::art::text_end(last, SIZE) + 1.;
            let y = TEXT.y + 22. + (lines.len() - 1 - first) as f32 * LINE;
            draw_line(x, y - 14., x, y + 3., 2., rgb(p.ink));
        }
        let note = if self.failed {
            "Could not save the note. Check the local files.".to_string()
        } else {
            let scope = match self.scope {
                Scope::Patience => "Saved for every deal of this patience.",
                Scope::Deal => "Saved for this numbered deal only.",
            };
            format!(
                "{scope} {} of {MAX_CHARS} characters.",
                self.text.chars().count()
            )
        };
        words(
            &note,
            220.,
            446.,
            12.,
            rgb(if self.failed {
                dialog_style::red(p)
            } else {
                p.muted
            }),
        );
        dialog_style::button(INSERT, "Insert deal and date", 16., false, false, mouse);
        dialog_style::button(DELETE, "Delete note", 16., false, false, mouse);
        dialog_style::button(DONE, "Done (Esc)", 16., true, false, mouse);
    }
}

/// Greedy line wrap by characters; a newline always starts a new line.
fn wrap(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    for mut rest in text.split('\n') {
        loop {
            // A line has at least one character, however narrow it is.
            let first = rest.chars().next().map_or(0, char::len_utf8);
            let end = longest(rest, |start| measure(start) <= width).max(first);
            lines.push(rest[..end].to_owned());
            rest = &rest[end..];
            if rest.is_empty() {
                break;
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::TestFolder;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("solgame-notes-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn notes_round_trip_and_clearing_removes_the_file() -> std::io::Result<()> {
        let dir = scratch("round");
        let file = Some(dir.join("notes/golf.txt"));
        assert_eq!(load(&file), "");
        store(&file, "Try the left column first.\nSecond line")?;
        assert_eq!(load(&file), "Try the left column first.\nSecond line");
        store(&file, "  \n")?;
        assert!(!file.as_ref().unwrap().exists());
        store(&file, "")?;
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn golf_notes_written_under_the_old_key_still_open() -> std::io::Result<()> {
        let folder = TestFolder::new("golf-notes");
        std::fs::create_dir(folder.0.join("notes"))?;
        let old = folder.0.join("notes/golf.txt");
        std::fs::write(&old, "Draw early.")?;
        let mut notes = Notes::open("golf-non-wrapping", "Golf", 42);
        assert_eq!(notes.text, "Draw early.");
        // Clearing it must not bring the old note back.
        notes.text.clear();
        notes.dirty = true;
        assert!(notes.save() && !old.exists());
        assert_eq!(Notes::open("golf-non-wrapping", "Golf", 42).text, "");
        Ok(())
    }

    #[test]
    fn typed_text_is_saved_when_the_page_changes_or_closes() {
        let folder = TestFolder::new("typed-notes");
        let file = |name: &str| std::fs::read_to_string(folder.0.join("notes").join(name)).ok();
        let mut notes = Notes::open("freecell", "FreeCell", 5);
        notes.switch(Scope::Deal);
        assert_eq!(file("freecell.txt"), None, "looking writes nothing");
        notes.push("Hard");
        notes.switch(Scope::Patience);
        assert_eq!(file("freecell@5.txt").as_deref(), Some("Hard"));
        assert_eq!(notes.text, "");
        notes.push("Fun");
        assert!(matches!(notes.finish(), Outcome::Close));
        assert_eq!(file("freecell.txt").as_deref(), Some("Fun"));
        let mut other = Notes::open("freecell", "FreeCell", 6);
        assert_eq!(other.text, "Fun");
        other.switch(Scope::Deal);
        assert_eq!(other.text, "", "another deal has its own note");
    }

    #[test]
    fn a_failed_save_keeps_the_text_until_it_is_given_up() {
        let folder = TestFolder::new("failed-notes");
        std::fs::write(folder.0.join("notes"), "a file in the way").unwrap();
        let mut notes = Notes::open("freecell", "FreeCell", 5);
        notes.push("Kept");
        notes.switch(Scope::Deal);
        assert!(notes.failed && notes.scope == Scope::Patience);
        assert_eq!(notes.text, "Kept");
        let mut notes = Notes::open("freecell", "FreeCell", 5);
        notes.push("Kept");
        assert!(matches!(notes.finish(), Outcome::Open));
        assert!(matches!(notes.finish(), Outcome::Close));
    }

    #[test]
    fn a_pyramid_note_is_also_looked_for_under_its_old_key() {
        assert_eq!(
            earlier_keys("pyramid-single-pass").collect::<Vec<_>>(),
            ["pyramid", "pyramid-1"]
        );
        assert_eq!(earlier_keys("double-klondike").count(), 0);
    }

    #[test]
    fn long_files_are_cut_to_the_cap() -> std::io::Result<()> {
        let dir = scratch("cap");
        let file = Some(dir.join("n.txt"));
        std::fs::create_dir_all(&dir)?;
        std::fs::write(file.as_ref().unwrap(), "x".repeat(MAX_CHARS * 3))?;
        assert_eq!(load(&file).chars().count(), MAX_CHARS);
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn scopes_use_separate_files_and_unsafe_keys_are_refused() {
        let _folder = TestFolder::new("note-paths");
        let patience = path("double-klondike", Scope::Patience, 7);
        let deal = path("double-klondike", Scope::Deal, 7);
        assert!(patience.unwrap().ends_with("notes/double-klondike.txt"));
        assert!(deal.unwrap().ends_with("notes/double-klondike@7.txt"));
        for bad in ["", "../x", "a/b", "a.b", "a b"] {
            assert_eq!(path(bad, Scope::Patience, 1), None, "{bad:?}");
        }
    }

    #[test]
    fn editing_respects_the_cap_and_the_date_stamp_names_the_deal() {
        let mut notes = Notes {
            key: "golf".into(),
            title: "Golf".into(),
            seed: 42,
            scope: Scope::Patience,
            text: String::new(),
            failed: false,
            dirty: false,
        };
        notes.insert_stamp();
        assert!(notes.text.starts_with("Golf · deal #42 · "));
        assert!(notes.text.ends_with('\n'));
        notes.push(&"y".repeat(MAX_CHARS * 2));
        assert_eq!(notes.text.chars().count(), MAX_CHARS);
    }

    #[test]
    fn wrap_breaks_on_newlines_and_never_loses_text() {
        let text = "one\ntwo three four five six seven eight nine ten eleven twelve thirteen";
        let lines = wrap(text, 120., |line| line.chars().count() as f32 * 10.);
        assert!(lines.len() > 2);
        assert_eq!(lines[0], "one");
        assert_eq!(lines[1..].concat(), text[4..]);
    }

    #[test]
    fn panel_and_controls_fit_every_window_shape() {
        let parts = [TAB_PATIENCE, TAB_DEAL, TEXT, INSERT, DELETE, DONE];
        for part in parts {
            assert!(PANEL.contains(part.point()) && PANEL.contains(part.point() + part.size()));
        }
        crate::viewport::assert_modal_fits(
            |client| crate::viewport::ModalFrame::at(client, PANEL.size(), PANEL.h, ORIGIN),
            &[&[PANEL][..], &parts[..]].concat(),
        );
    }
}
