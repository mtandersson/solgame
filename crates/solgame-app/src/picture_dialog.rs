//! Choosing the player's own picture for the table or the card back (#893),
//! opened from the lists of tables and backs. A desktop shows the picture
//! folder here; a browser asks for the file itself.
use crate::{
    appearance::Appearance,
    art::{card_back_themed, centered, face_themed, plate, rgb, words, BackTheme},
    dialog_style,
    file_list::{Entry, FileList, Wanted},
    own_picture::{self, Error, Fit, Picture, Place, SHADES},
    palette::palette,
    table_theme::{self, TableTheme},
    viewport::ModalFrame,
};
use macroquad::prelude::*;
#[cfg(target_arch = "wasm32")]
use solgame_app::platform;
use solgame_core::{Card, Rank, Suit};
use std::path::PathBuf;

const PANEL: Rect = Rect::new(152., 75., 696., 570.);
const BACK: Rect = Rect::new(168., 592., 152., 36.);
const USE: Rect = Rect::new(651., 592., 180., 36.);
const LIST: Rect = Rect::new(168., 188., 330., 364.);
const CHOOSE: Rect = Rect::new(168., 188., 200., 38.);
const PREVIEW: Rect = Rect::new(514., 188., 317., 238.);
const PICTURES: Wanted = Wanted {
    endings: &own_picture::EXTENSIONS,
    none: "No pictures in this folder.",
    whole_folder: None,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Open,
    Back,
    Use,
}

pub struct Dialog {
    place: Place,
    /// What Options showed before, for the way back.
    before: (Option<Picture>, own_picture::Showing),
    files: FileList,
    /// Read after a frame that says so, since a large picture takes a while.
    next: Option<PathBuf>,
    shown: Option<PathBuf>,
    message: Option<(&'static str, bool)>,
}

fn segment(group: usize, index: usize) -> Rect {
    let count = [Fit::ALL.len(), SHADES.len()][group] as f32;
    let width = (PREVIEW.w - 74.) / count;
    Rect::new(
        PREVIEW.x + 74. + width * index as f32,
        446. + 40. * group as f32,
        width - 4.,
        28.,
    )
}

fn frame() -> ModalFrame {
    ModalFrame::for_window(PANEL.size(), PANEL.h, PANEL.point())
}

impl Dialog {
    pub fn open(place: Place, look: &Appearance) -> Self {
        #[cfg_attr(target_arch = "wasm32", allow(unused_mut))]
        let mut dialog = Self {
            place,
            before: (own_picture::chosen(place), look.picture),
            files: FileList::new(PICTURES, LIST.point(), LIST.w),
            next: None,
            shown: None,
            message: None,
        };
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(folder) = crate::backup_dialog::user_folder("PICTURES", "Pictures") {
            dialog.files.start(&folder);
        }
        dialog
    }

    fn go_to(&mut self, folder: PathBuf) {
        let opened = self.files.go_to(folder);
        self.message = (!opened).then_some(("Could not open this folder.", true));
    }

    fn show(&mut self, bytes: Result<Vec<u8>, Error>, look: &mut Appearance) {
        match bytes.and_then(|bytes| Picture::read(&bytes, self.place)) {
            Ok(picture) => {
                if self.place == Place::Table {
                    look.picture.shade = picture.shade;
                }
                own_picture::choose(self.place, Some(picture));
                self.message = None;
            }
            Err(error) => self.message = Some((error.message(), true)),
        }
    }

    fn open_selected(&mut self) -> Outcome {
        match self.files.selected() {
            Some(Entry::Up(path) | Entry::Folder(path)) => self.go_to(path),
            Some(Entry::File(path)) if self.shown.as_ref() == Some(&path) => return Outcome::Use,
            Some(Entry::File(path)) => {
                self.message = Some(("Opening the picture…", false));
                self.next = Some(path);
            }
            Some(Entry::Whole(..)) | None => (),
        }
        Outcome::Open
    }

    fn accept(&mut self, look: &mut Appearance) -> Outcome {
        if own_picture::current(self.place).is_none() {
            self.message = Some(("Choose a picture first.", true));
            return Outcome::Open;
        }
        match self.place {
            Place::Table => look.table = TableTheme::Picture,
            Place::Back => look.back = BackTheme::Picture,
        }
        Outcome::Use
    }

    fn back(&self, look: &mut Appearance) -> Outcome {
        own_picture::choose(self.place, self.before.0.clone());
        look.picture = self.before.1;
        Outcome::Back
    }

    /// Files dropped on the window or picked in the browser.
    fn take_files(&mut self, look: &mut Appearance) {
        if let Some(file) = get_dropped_files().into_iter().next() {
            let bytes = match (file.bytes, file.path) {
                (Some(bytes), _) => Ok(bytes),
                (None, Some(path)) => own_picture::read_file(&path),
                (None, None) => Err(Error::Unreadable),
            };
            self.shown = None;
            self.show(bytes, look);
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(bytes) = platform::picked() {
            // The page hands over an empty file for one that is too large.
            let bytes = if bytes.is_empty() {
                Err(Error::TooLarge)
            } else {
                Ok(bytes)
            };
            self.show(bytes, look);
        }
    }

    pub fn input(&mut self, clicked: bool, look: &mut Appearance) -> Outcome {
        use KeyCode::*;
        if let Some(path) = self.next.take() {
            self.show(own_picture::read_file(&path), look);
            self.shown = self.message.is_none().then_some(path);
        }
        self.take_files(look);
        if is_key_pressed(Escape) {
            return self.back(look);
        }
        let outcome = if clicked {
            self.point(frame().cursor(), look)
        } else if is_key_pressed(Enter) || is_key_pressed(KpEnter) {
            if cfg!(target_arch = "wasm32") {
                Outcome::Use
            } else {
                self.open_selected()
            }
        } else {
            self.keys(look);
            Outcome::Open
        };
        if outcome == Outcome::Use {
            return self.accept(look);
        }
        outcome
    }

    fn keys(&mut self, look: &mut Appearance) {
        use KeyCode::*;
        if let Some(above) = self.files.keys() {
            self.go_to(above);
        }
        #[cfg(target_arch = "wasm32")]
        if is_key_pressed(C) {
            pick();
        }
        if self.place == Place::Table {
            if is_key_pressed(F) {
                look.picture.fit = after(&Fit::ALL, look.picture.fit);
            }
            if is_key_pressed(S) {
                look.picture.shade = after(&SHADES, look.picture.shade);
            }
        }
    }

    fn point(&mut self, mouse: Vec2, look: &mut Appearance) -> Outcome {
        if BACK.contains(mouse) {
            return self.back(look);
        }
        if USE.contains(mouse) {
            return Outcome::Use;
        }
        if self.place == Place::Table {
            for (index, fit) in Fit::ALL.into_iter().enumerate() {
                if segment(0, index).contains(mouse) {
                    look.picture.fit = fit;
                }
            }
            for (index, shade) in SHADES.into_iter().enumerate() {
                if segment(1, index).contains(mouse) {
                    look.picture.shade = shade;
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        if CHOOSE.contains(mouse) {
            pick();
        }
        // A second click on a picture does not close the dialog.
        if self.files.point(mouse) && self.open_selected() == Outcome::Use {
            return Outcome::Open;
        }
        Outcome::Open
    }

    pub fn draw(&self, look: Appearance) {
        let frame = frame();
        let mouse = frame.cursor();
        frame.paint(|| {
            frame.scrim(dialog_style::SCRIM);
            self.paint(look, mouse);
        });
    }

    fn paint(&self, look: Appearance, mouse: Vec2) {
        let p = palette();
        plate(PANEL, 7., rgb(p.surface));
        let title = match self.place {
            Place::Table => "Your picture on the table",
            Place::Back => "Your picture on the card backs",
        };
        words(title, 170., 116., 28., rgb(p.ink));
        words(
            if cfg!(target_arch = "wasm32") {
                "Choose a picture or drop one on the page · Esc to go back"
            } else if cfg!(windows) {
                // Miniquad does not pass on what is dropped on Windows (#974).
                "Enter opens a folder or picture · Esc to go back"
            } else {
                "Enter opens a folder or picture · or drop a picture here · Esc to go back"
            },
            170.,
            142.,
            16.,
            rgb(p.muted),
        );
        if cfg!(target_arch = "wasm32") {
            dialog_style::button(CHOOSE, "Choose a file · C", 18., false, false, mouse);
        } else {
            self.files.paint(mouse);
        }
        self.paint_preview(look);
        if self.place == Place::Table {
            paint_showing(look, mouse);
        }
        if let Some((text, failed)) = self.message {
            let color = if failed { dialog_style::red(p) } else { p.ink };
            words(text, 170., 577., 16., rgb(color));
        }
        let some = own_picture::current(self.place).is_some();
        dialog_style::button(BACK, "Back", 19., false, false, mouse);
        dialog_style::button(USE, "Use picture", 19., some, false, mouse);
    }

    fn paint_preview(&self, look: Appearance) {
        let there = own_picture::current(self.place).is_some();
        let table = match self.place {
            Place::Table => TableTheme::Picture,
            Place::Back => look.table,
        };
        if !there {
            plate(PREVIEW, 5., rgb(palette().bar));
            let (at, ink) = (PREVIEW.center(), rgb(palette().muted));
            centered("No picture yet", at.x, at.y, 17., ink);
            return;
        }
        table.draw(PREVIEW);
        let card =
            |x: f32, y: f32, h: f32| Rect::new(PREVIEW.x + x, PREVIEW.y + y, h * 96. / 134., h);
        let ace = Card {
            suit: Suit::Spades,
            rank: Rank::Ace,
        };
        match self.place {
            Place::Table => {
                card_back_themed(card(72., 60., 92.), look.back);
                face_themed(card(178., 60., 92.), ace, look.face);
                centered(
                    "24 cards",
                    card(72., 60., 92.).center().x,
                    PREVIEW.y + 170.,
                    14.,
                    table_theme::caption_on(table),
                );
            }
            Place::Back => {
                card_back_themed(card(38., 29., 180.), BackTheme::Picture);
                card_back_themed(card(208., 74., 90.), BackTheme::Picture);
            }
        }
    }
}

fn paint_showing(look: Appearance, mouse: Vec2) {
    let p = palette();
    for (group, title) in ["Fit · F", "Shade · S"].into_iter().enumerate() {
        let y = segment(group, 0).y + 19.;
        words(title, PREVIEW.x, y, 13., rgb(p.muted));
    }
    let option = |r: Rect, label: &str, on: bool| {
        dialog_style::button(r, label, 15., on, false, mouse);
    };
    for (index, fit) in Fit::ALL.into_iter().enumerate() {
        option(segment(0, index), fit.label(), fit == look.picture.fit);
    }
    for (index, shade) in SHADES.into_iter().enumerate() {
        let on = shade == look.picture.shade;
        option(segment(1, index), &format!("{shade}%"), on);
    }
}

/// The browser shows its own list of files.
#[cfg(target_arch = "wasm32")]
fn pick() {
    let endings = own_picture::EXTENSIONS.map(|ending| format!(".{ending}"));
    platform::pick(&endings.join(","));
}

fn after<T: Copy + PartialEq>(all: &[T], now: T) -> T {
    let at = all.iter().position(|&one| one == now).unwrap_or(0);
    all[(at + 1) % all.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_fits_every_window_shape_without_overlap() {
        let mut parts = vec![BACK, USE, PREVIEW, LIST];
        for (group, count) in [Fit::ALL.len(), SHADES.len()].into_iter().enumerate() {
            parts.extend((0..count).map(|index| segment(group, index)));
        }
        for (i, part) in parts.iter().enumerate() {
            assert!(PANEL.contains(part.point()) && PANEL.contains(part.point() + part.size()));
            assert!(parts[..i].iter().all(|other| !part.overlaps(other)));
        }
        assert!(LIST.bottom() < 574.);
        parts.push(PANEL);
        crate::viewport::assert_modal_fits(
            |client| ModalFrame::at(client, PANEL.size(), PANEL.h, PANEL.point()),
            &parts,
        );
    }
}
