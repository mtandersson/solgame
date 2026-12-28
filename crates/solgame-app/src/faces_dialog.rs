//! Adding a set of card faces of the player's own (#895), opened from the list
//! of card faces. A desktop shows zips and folders here; a browser asks for a
//! zip itself. Nothing is stored before the button is pressed.
use crate::toolkit::*;
use crate::{
    art::{centered, plate, rgb, shortened, words},
    dialog_style,
    file_list::{Entry, FileList, Wanted},
    file_picker::{self, FilePicker, Folder, Selection},
    own_faces::{self, card, Error, NewSet, CARDS},
    palette::palette,
    table_theme::TableTheme,
    viewport::ModalFrame,
};
use std::path::PathBuf;

const PANEL: Rect = Rect::new(152., 75., 696., 570.);
const BACK: Rect = Rect::new(168., 592., 152., 36.);
const ADD: Rect = Rect::new(651., 592., 180., 36.);
const LIST: Rect = Rect::new(168., 188., 330., 364.);
const CHOOSE: Rect = Rect::new(168., 188., 200., 38.);
const PREVIEW: Rect = Rect::new(514., 188., 317., 162.);
/// Below the preview: what is missing, then how files should be named.
const FACTS: Vec2 = vec2(514., 374.);

const SETS: Wanted = Wanted {
    endings: &["zip"],
    none: "No zip or cards in this folder.",
    whole_folder: Some(own_faces::count_in_folder),
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Open,
    Back,
    /// The set was stored in this place.
    Added(u8),
}

pub struct Dialog {
    picker: Box<dyn FilePicker>,
    files: FileList,
    /// Read after a frame that says so, since a whole deck takes a while.
    next: Option<PathBuf>,
    picked: Option<Vec<u8>>,
    shown: Option<PathBuf>,
    set: Option<NewSet>,
    message: Option<(String, bool)>,
}

/// Where a card shows in the preview, one suit in every row.
fn small_card(number: usize) -> Rect {
    let step = vec2(24., 38.);
    let at = vec2((number % 13) as f32, (number / 13) as f32);
    let corner = PREVIEW.point() + vec2(3.5, 6.) + at * step;
    Rect::new(corner.x, corner.y, 22., 22. * 134. / 96.)
}

/// The missing cards in words, such as `K♠`, as many as fit in a line.
fn missing(set: &NewSet) -> Vec<String> {
    (0..CARDS)
        .filter(|&number| !set.deck.has(number))
        .map(|number| {
            let card = card(number);
            let suit = match card.suit {
                solgame_core::Suit::Spades => "spades",
                solgame_core::Suit::Hearts => "hearts",
                solgame_core::Suit::Diamonds => "diamonds",
                solgame_core::Suit::Clubs => "clubs",
            };
            format!("{} of {suit}", crate::art::rank_label(card.rank.value()))
        })
        .collect()
}

fn frame() -> ModalFrame {
    ModalFrame::around(PANEL)
}

impl Dialog {
    pub fn open() -> Self {
        Self::with_picker(file_picker::system())
    }

    fn with_picker(picker: Box<dyn FilePicker>) -> Self {
        let mut dialog = Self {
            picker,
            files: FileList::new(SETS, LIST.point(), LIST.w),
            next: None,
            picked: None,
            shown: None,
            set: None,
            message: None,
        };
        if let Some(folder) = dialog.picker.start_folder(Folder::Downloads) {
            dialog.files.start(&folder);
        }
        dialog
    }

    fn go_to(&mut self, folder: PathBuf) {
        let opened = self.files.go_to(folder);
        self.message = (!opened).then(|| ("Could not open this folder.".to_owned(), true));
    }

    fn show(&mut self, set: Result<NewSet, Error>) {
        match set {
            Ok(set) => {
                self.set = Some(set);
                self.message = None;
            }
            Err(error) => {
                self.set = None;
                self.shown = None;
                self.message = Some((error.message(), true));
            }
        }
    }

    fn reading(&mut self) {
        self.message = Some(("Reading the cards…".to_owned(), false));
    }

    fn read_next(&mut self) {
        if let Some(path) = self.next.take() {
            self.show(NewSet::open(&path));
            self.shown = self.message.is_none().then_some(path);
        }
        if let Some(bytes) = self.picked.take() {
            self.show(NewSet::from_zip(&bytes, ""));
        }
    }

    /// Files dropped on the window or picked in the browser.
    fn take_files(&mut self) {
        let Some(file) = self.picker.poll() else {
            return;
        };
        self.shown = None;
        match file {
            Selection::Local { path, .. } => self.next = Some(path),
            Selection::Bytes(bytes) => self.picked = Some(bytes),
            Selection::Unreadable => return self.show(Err(Error::Unreadable)),
            Selection::TooLarge => return self.show(Err(Error::TooLarge)),
        }
        self.reading();
    }

    /// Open a folder or read a set; `true` when the shown set was chosen again.
    fn open_selected(&mut self) -> bool {
        match self.files.selected() {
            Some(Entry::Up(path) | Entry::Folder(path)) => self.go_to(path),
            Some(Entry::Whole(path, _) | Entry::File(path)) => {
                if self.shown.as_ref() == Some(&path) {
                    return true;
                }
                self.next = Some(path);
                self.reading();
            }
            None => (),
        }
        false
    }

    fn add(&mut self) -> Outcome {
        if !own_faces::has_room() {
            let full = "There is no room for more cards. Remove a set first.";
            self.message = Some((full.to_owned(), true));
            return Outcome::Open;
        }
        let Some(set) = self.set.take() else {
            self.message = Some(("Choose some cards first.".to_owned(), true));
            return Outcome::Open;
        };
        match own_faces::add(set) {
            Ok(place) => Outcome::Added(place),
            Err(error) => {
                eprintln!("Could not save your cards: {error}");
                self.shown = None;
                self.message = Some(("Could not save these cards.".to_owned(), true));
                Outcome::Open
            }
        }
    }

    pub fn input(&mut self, clicked: bool) -> Outcome {
        use KeyCode::*;
        self.read_next();
        self.take_files();
        if is_key_pressed(Escape) {
            return Outcome::Back;
        }
        if clicked {
            return self.point(frame().cursor());
        }
        if keys::confirm() {
            if self.picker.external() || self.open_selected() {
                return self.add();
            }
            return Outcome::Open;
        }
        if self.picker.external() && is_key_pressed(C) {
            self.picker.request(SETS.endings);
        }
        if let Some(above) = self.files.keys() {
            self.go_to(above);
        }
        Outcome::Open
    }

    fn point(&mut self, mouse: Vec2) -> Outcome {
        if BACK.contains(mouse) {
            return Outcome::Back;
        }
        if ADD.contains(mouse) {
            return self.add();
        }
        if self.picker.external() && CHOOSE.contains(mouse) {
            self.picker.request(SETS.endings);
        }
        // A second click on a set does not add it.
        if self.files.point(mouse) {
            self.open_selected();
        }
        Outcome::Open
    }

    pub fn draw(&self, table: TableTheme) {
        frame().show(|mouse| {
            self.paint(table, mouse);
        });
    }

    fn paint(&self, table: TableTheme, mouse: Vec2) {
        let p = palette();
        plate(PANEL, 7., rgb(p.surface));
        words("Add your own card faces", 170., 116., 28., rgb(p.ink));
        words(
            if self.picker.external() {
                "Choose a zip with one picture for each card, or drop one here · Esc to go back"
            } else if !solgame_app::platform::CAN_DROP_FILES {
                // Files cannot be dropped on the window on Windows.
                "Choose a zip or folder with one picture for each card · Esc to go back"
            } else {
                "Choose a zip or folder with one picture for each card, or drop a zip here"
            },
            170.,
            142.,
            16.,
            rgb(p.muted),
        );
        if self.picker.external() {
            dialog_style::button(CHOOSE, "Choose a zip · C", 18., false, false, mouse);
        } else {
            self.files.paint(mouse);
        }
        self.paint_set(table);
        if let Some((text, failed)) = &self.message {
            let color = if *failed { dialog_style::red(p) } else { p.ink };
            let text = shortened(text, 16., PANEL.right() - 190.);
            words(&text, 170., 577., 16., rgb(color));
        }
        dialog_style::button(BACK, "Back", 19., false, false, mouse);
        let some = self.set.is_some();
        dialog_style::button(ADD, "Add cards", 19., some, false, mouse);
    }

    fn paint_set(&self, table: TableTheme) {
        let p = palette();
        let mut y = FACTS.y;
        let mut line = |text: &str, size: f32, color: u32| {
            let text = shortened(text, size, PREVIEW.w);
            words(&text, FACTS.x, y, size, rgb(color));
            y += size + 7.;
        };
        if let Some(set) = &self.set {
            table.draw(PREVIEW);
            for number in 0..CARDS {
                let r = small_card(number);
                if !set.deck.draw(r, card(number)) {
                    draw_rectangle_lines(
                        r.x,
                        r.y,
                        r.w,
                        r.h,
                        2.,
                        crate::table_theme::caption_on(table),
                    );
                }
            }
            line(&set.name, 17., p.ink);
            let missing = missing(set);
            match missing.len() {
                0 => line("All 52 cards are there.", 15., p.muted),
                count => {
                    let noun = if count == 1 { "card is" } else { "cards are" };
                    line(
                        &format!("{count} {noun} missing:"),
                        15.,
                        dialog_style::red(p),
                    );
                    line(&missing.join(", "), 14., p.ink);
                    line("Solgame's own cards are used for these.", 14., p.muted);
                }
            }
        } else {
            plate(PREVIEW, 5., rgb(p.bar));
            let at = PREVIEW.center();
            centered("No cards yet", at.x, at.y, 17., rgb(p.muted));
        }
        y = FACTS.y + 98.;
        let mut line = |text: &str| {
            words(text, FACTS.x, y, 14., rgb(p.muted));
            y += 20.;
        };
        line("Name the files by rank and suit, such as");
        line("ace_of_spades.svg, 10H.svg or hearts/7.png.");
        line("SVG stays sharpest and is used before PNG,");
        line("JPEG, WebP and BMP.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelled_selection_keeps_the_message_and_read_errors_are_reported() {
        let mut dialog = Dialog::with_picker(Box::new(file_picker::MemoryPicker::default()));
        dialog.reading();
        let before = dialog.message.clone();
        dialog.take_files();
        assert_eq!(dialog.message, before);
        for (next, error) in [
            (Selection::TooLarge, Error::TooLarge),
            (Selection::Unreadable, Error::Unreadable),
        ] {
            dialog.picker = Box::new(file_picker::MemoryPicker {
                next: Some(next),
                ..Default::default()
            });
            dialog.take_files();
            assert_eq!(dialog.message, Some((error.message(), true)));
        }
    }

    #[test]
    fn everything_fits_every_window_shape_without_overlap() {
        let mut parts = vec![BACK, ADD, PREVIEW, LIST];
        for (i, part) in parts.iter().enumerate() {
            assert!(PANEL.contains(part.point()) && PANEL.contains(part.point() + part.size()));
            assert!(parts[..i].iter().all(|other| !part.overlaps(other)));
        }
        for number in 0..CARDS {
            let r = small_card(number);
            assert!(PREVIEW.contains(r.point()) && PREVIEW.contains(r.point() + r.size()));
            assert!((0..number).all(|other| !r.overlaps(&small_card(other))));
        }
        parts.push(PANEL);
        crate::viewport::assert_modal_fits(
            |client| ModalFrame::at(client, PANEL.size(), PANEL.h, PANEL.point()),
            &parts,
        );
    }
}
