//! The list of themes, tables, faces or backs opened from Options. Moving
//! through it shows the choice on sample cards; only Enter or the button
//! hands it back to Options, which saves on OK.
use crate::screen_reader::scene;
use crate::toolkit::*;
use crate::{
    appearance::Appearance,
    art::{card_back_themed, centered, face_themed, plate, rgb, words, BackTheme, FaceTheme},
    dialog_style,
    own_picture::Place,
    palette::palette,
    table_theme::TableTheme,
    themes::{self, Theme, OWN, READY},
    viewport::ModalFrame,
};
use solgame_core::{Card, Rank, Suit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Themes,
    Tables,
    Faces,
    Backs,
}

impl Kind {
    fn len(self) -> usize {
        match self {
            Self::Themes => READY.len() + OWN,
            Self::Tables => TableTheme::ALL.len(),
            Self::Faces => FaceTheme::choices().len(),
            Self::Backs => BackTheme::ALL.len(),
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Themes => "Choose a theme",
            Self::Tables => "Choose a table",
            Self::Faces => "Choose card faces",
            Self::Backs => "Choose card backs",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LookPicker {
    kind: Kind,
    selected: usize,
    /// Asked once whether the selected set of cards should go.
    removing: bool,
    /// Why the last removal changed nothing.
    pub failed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    KeepOpen,
    Cancel,
    Accept,
    /// Choose a picture of one's own.
    Picture(Place),
    /// Add a set of card faces of one's own.
    AddFaces,
    /// Delete the set in this place.
    RemoveFaces(u8),
}

const PANEL: Rect = Rect::new(152., 75., 696., 570.);
const BACK: Rect = Rect::new(168., 592., 152., 36.);
const REMOVE: Rect = Rect::new(405., 592., 190., 36.);
/// In the same place, for tables and backs.
const PICTURE: Rect = REMOVE;
/// Two buttons in that room, for card faces.
const ADD_FACES: Rect = Rect::new(334., 592., 150., 36.);
const REMOVE_FACES: Rect = Rect::new(494., 592., 143., 36.);
const APPLY: Rect = Rect::new(651., 592., 180., 36.);
const COLUMNS: usize = 4;

fn slot(index: usize, count: usize) -> Rect {
    let step = if count > 16 { 37. } else { 54. };
    Rect::new(
        169. + (index % COLUMNS) as f32 * 168.,
        370. + (index / COLUMNS) as f32 * step,
        157.,
        step - 6.,
    )
}

/// The same cards for every choice so that choices compare directly: a back,
/// an ace, a number card, three courts and all four suits.
const SAMPLE: [Card; 5] = [
    Card {
        suit: Suit::Spades,
        rank: Rank::Ace,
    },
    Card {
        suit: Suit::Clubs,
        rank: Rank::Ten,
    },
    Card {
        suit: Suit::Hearts,
        rank: Rank::Jack,
    },
    Card {
        suit: Suit::Spades,
        rank: Rank::Queen,
    },
    Card {
        suit: Suit::Diamonds,
        rank: Rank::King,
    },
];
const PREVIEW: Rect = Rect::new(169., 166., 662., 190.);
/// 92 x 128 keeps the 96 x 134 card shape on whole pixels.
const SAMPLE_SIZE: Vec2 = vec2(92., 128.);

/// The back first, then the sample cards.
fn sample_rect(index: usize) -> Rect {
    let step = SAMPLE_SIZE.x + 14.;
    let left = PREVIEW.center().x - (step * 6. - 14.) / 2.;
    Rect::new(
        left + step * index as f32,
        PREVIEW.center().y - SAMPLE_SIZE.y / 2.,
        SAMPLE_SIZE.x,
        SAMPLE_SIZE.y,
    )
}

/// The choice at `index`; after the built-in ones comes the player's own.
fn at<T: Copy>(all: &[T], index: usize, own: T) -> T {
    all.get(index).copied().unwrap_or(own)
}

fn frame() -> ModalFrame {
    ModalFrame::around(PANEL)
}

impl LookPicker {
    pub fn new(kind: Kind, look: &Appearance) -> Self {
        let selected = match kind {
            // A look of one's own mixing starts at the place where it can be kept.
            Kind::Themes => themes::position(look)
                .or_else(|| Some(READY.len() + look.own.iter().position(Option::is_none)?))
                .unwrap_or(0),
            Kind::Tables => look.table.index(),
            Kind::Faces => {
                let choices = FaceTheme::choices();
                let now = choices.iter().position(|&face| face == look.face);
                now.unwrap_or(choices.len())
            }
            Kind::Backs => look.back.index(),
        };
        Self {
            kind,
            selected,
            removing: false,
            failed: false,
        }
    }

    /// Which picture of the player's own could take part.
    fn place(self) -> Option<Place> {
        match self.kind {
            Kind::Tables => Some(Place::Table),
            Kind::Backs => Some(Place::Back),
            Kind::Themes | Kind::Faces => None,
        }
    }

    /// Which of the player's own places is selected.
    fn own(self) -> Option<usize> {
        (self.kind == Kind::Themes)
            .then(|| self.selected.checked_sub(READY.len()))
            .flatten()
    }

    fn theme(index: usize, look: &Appearance) -> Option<Theme> {
        READY
            .get(index)
            .map(|&(_, theme)| theme)
            .or_else(|| look.own[index.checked_sub(READY.len())?])
    }

    /// `look` with choice number `index`. An empty place changes nothing.
    fn with(self, index: usize, mut look: Appearance) -> Appearance {
        match self.kind {
            Kind::Themes => {
                if let Some(theme) = Self::theme(index, &look) {
                    theme.apply(&mut look);
                }
            }
            Kind::Tables => look.table = at(&TableTheme::ALL, index, TableTheme::Picture),
            Kind::Faces => look.face = at(&FaceTheme::choices(), index, look.face),
            Kind::Backs => look.back = at(&BackTheme::ALL, index, BackTheme::Picture),
        }
        look
    }

    fn accept(self, look: &mut Appearance) -> Action {
        *look = self.with(self.selected, *look);
        if let Some(place) = self.own() {
            look.own[place].get_or_insert(Theme::of(look));
        }
        Action::Accept
    }

    /// The place of the selected set of card faces, if the player added it.
    fn own_faces(self) -> Option<u8> {
        match FaceTheme::choices().get(self.selected) {
            Some(&FaceTheme::Own(place)) if self.kind == Kind::Faces => Some(place),
            _ => None,
        }
    }

    /// Deleting cannot be undone, so the first press only asks.
    fn remove_faces(&mut self, place: u8) -> Action {
        self.failed = false;
        self.removing = !self.removing;
        if self.removing {
            Action::KeepOpen
        } else {
            Action::RemoveFaces(place)
        }
    }

    fn removable(self, look: &Appearance) -> Option<usize> {
        self.own().filter(|&place| look.own[place].is_some())
    }

    fn remove(self, look: &mut Appearance) {
        if let Some(place) = self.removable(look) {
            look.own[place] = None;
        }
    }

    fn point(&mut self, mouse: Vec2, look: &mut Appearance) -> Action {
        if BACK.contains(mouse) {
            return Action::Cancel;
        }
        if APPLY.contains(mouse) {
            return self.accept(look);
        }
        if let Some(place) = self.place().filter(|_| PICTURE.contains(mouse)) {
            return Action::Picture(place);
        }
        if self.kind == Kind::Faces && ADD_FACES.contains(mouse) {
            return Action::AddFaces;
        }
        if let Some(place) = self.own_faces().filter(|_| REMOVE_FACES.contains(mouse)) {
            return self.remove_faces(place);
        }
        self.removing = false;
        if REMOVE.contains(mouse) {
            self.remove(look);
        } else if let Some(index) =
            (0..self.kind.len()).find(|&i| slot(i, self.kind.len()).contains(mouse))
        {
            self.selected = index;
        }
        Action::KeepOpen
    }

    fn navigate(&mut self, x: isize, y: isize) {
        // The player's own picture stands after the last choice.
        if (x, y) == (0, 0) {
            return;
        }
        self.removing = false;
        let last = self.kind.len() - 1;
        let row = (self.selected / COLUMNS)
            .saturating_add_signed(y)
            .min(last / COLUMNS);
        let column = (self.selected % COLUMNS)
            .saturating_add_signed(x)
            .min(COLUMNS - 1);
        self.selected = (COLUMNS * row + column).min(last);
    }

    pub fn input(&mut self, click: bool, look: &mut Appearance) -> Action {
        use KeyCode::*;
        if is_key_pressed(Escape) {
            return Action::Cancel;
        }
        if is_key_pressed(Enter) {
            return self.accept(look);
        }
        if click {
            return self.point(frame().cursor(), look);
        }
        if self.kind == Kind::Faces && is_key_pressed(P) {
            return Action::AddFaces;
        }
        if is_key_pressed(Delete) {
            if let Some(place) = self.own_faces() {
                return self.remove_faces(place);
            }
            self.remove(look);
        }
        if let Some(place) = self.place().filter(|_| is_key_pressed(P)) {
            return Action::Picture(place);
        }
        let x = is_key_pressed(Right) as isize - is_key_pressed(Left) as isize;
        let y = is_key_pressed(Down) as isize - is_key_pressed(Up) as isize;
        self.navigate(x, y);
        Action::KeepOpen
    }

    pub fn draw(self, look: Appearance) {
        let frame = frame();
        if self.kind == Kind::Tables {
            // Keep the full-size preview at its normal brightness.
            frame.paint(|| self.paint(look, frame.cursor()));
        } else {
            frame.show(|mouse| self.paint(look, mouse));
        }
    }

    pub(crate) fn board_look(self, look: Appearance) -> Appearance {
        if self.kind == Kind::Tables {
            self.with(self.selected, look)
        } else {
            look
        }
    }

    fn label(self, index: usize, look: &Appearance) -> String {
        match self.kind {
            Kind::Themes if Self::theme(index, look).is_none() => "Keep this look".to_owned(),
            Kind::Themes => themes::name(index),
            Kind::Tables => TableTheme::ALL[index].label().to_owned(),
            Kind::Faces => at(&FaceTheme::choices(), index, look.face).name(),
            Kind::Backs => BackTheme::ALL[index].label().to_owned(),
        }
    }

    fn paint(self, look: Appearance, mouse: Vec2) {
        scene::cover();
        plate(PANEL, 7., rgb(palette().surface));
        words(self.kind.title(), 170., 116., 28., rgb(palette().ink));
        let (text, ink) = if self.failed {
            let red = dialog_style::red(palette());
            ("Could not remove these cards. They are still there.", red)
        } else {
            let keys = "Arrow keys or click to preview · Enter to apply · Esc to go back";
            (keys, palette().muted)
        };
        words(text, 170., 148., 17., rgb(ink));
        let shown = self.with(self.selected, look);
        shown.table.draw(PREVIEW);
        card_back_themed(sample_rect(0), shown.back);
        for (index, card) in SAMPLE.into_iter().enumerate() {
            face_themed(sample_rect(index + 1), card, shown.face);
        }
        for index in 0..self.kind.len() {
            self.paint_slot(index, &look, mouse);
        }
        let empty = self.own().is_some() && self.removable(&look).is_none();
        let apply = match self.kind {
            Kind::Themes if empty => "Keep this look",
            Kind::Themes => "Use theme",
            Kind::Tables => "Use table",
            Kind::Faces => "Use deck",
            Kind::Backs => "Use back",
        };
        dialog_style::button(BACK, "Back", 19., false, false, mouse);
        if self.removable(&look).is_some() {
            dialog_style::button(REMOVE, "Remove · Del", 19., false, false, mouse);
        }
        if self.place().is_some() {
            // After the last built-in choice comes the picture in use.
            let on = self.selected == self.kind.len();
            dialog_style::button(PICTURE, "Your picture… · P", 19., false, on, mouse);
        }
        if self.kind == Kind::Faces {
            dialog_style::button(ADD_FACES, "Your cards… · P", 18., false, false, mouse);
        }
        if self.own_faces().is_some() {
            let label = ["Remove · Del", "Really remove?"][usize::from(self.removing)];
            dialog_style::button(REMOVE_FACES, label, 18., self.removing, false, mouse);
        }
        dialog_style::button(APPLY, apply, 19., true, false, mouse);
    }

    fn paint_slot(self, index: usize, look: &Appearance, mouse: Vec2) {
        let r = slot(index, self.kind.len());
        let selected = index == self.selected;
        scene::row(r, selected);
        plate(
            r,
            5.,
            rgb(if selected {
                palette().button
            } else if r.contains(mouse) {
                palette().selected
            } else {
                palette().bar
            }),
        );
        let empty = self.kind == Kind::Themes && Self::theme(index, look).is_none();
        // Only two decks of pictures are kept in memory, so faces show by name.
        let mut left = r.x + 6.;
        if self.kind != Kind::Faces && !empty {
            let choice = self.with(index, *look);
            let table = Rect::new(r.x + 5., r.y + 5., 46., r.h - 10.);
            choice.table.draw(table);
            if self.kind != Kind::Tables {
                let h = (table.h - 3.).min(31.);
                let back = Rect::new(
                    table.center().x - 0.35 * h,
                    table.center().y - h / 2.,
                    0.7 * h,
                    h,
                );
                card_back_themed(back, choice.back);
            }
            left = table.right() + 6.;
        }
        let label = self.label(index, look);
        let room = r.right() - 6. - left;
        centered(
            &label,
            left + room / 2.,
            r.center().y + 6.,
            crate::art::nearly_fitted(&label, 18., room),
            rgb(match (selected, empty) {
                (true, _) => 0xFFFFFF,
                (_, true) => palette().muted,
                _ => palette().ink,
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const KINDS: [Kind; 4] = [Kind::Themes, Kind::Tables, Kind::Faces, Kind::Backs];

    #[test]
    fn every_control_fits_every_window_shape_without_overlap() {
        let mut parts = vec![BACK, REMOVE, APPLY, PREVIEW];
        for kind in KINDS {
            parts.truncate(4);
            parts.extend((0..kind.len()).map(|i| slot(i, kind.len())));
            for (i, part) in parts.iter().enumerate() {
                assert!(PANEL.contains(part.point()) && PANEL.contains(part.point() + part.size()));
                assert!(parts[..i].iter().all(|other| !part.overlaps(other)));
            }
        }
        assert!(FaceTheme::ALL.len() + crate::own_faces::PLACES <= COLUMNS * 4);
        for index in 0..=SAMPLE.len() {
            let r = sample_rect(index);
            assert!(r.x >= PREVIEW.x && r.right() <= PREVIEW.right());
            assert!(r.y >= PREVIEW.y && r.bottom() <= PREVIEW.bottom());
        }
        for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
            assert!(SAMPLE.iter().any(|card| card.suit == suit));
        }
        for part in [ADD_FACES, REMOVE_FACES] {
            assert!([BACK, APPLY].iter().all(|other| !part.overlaps(other)));
        }
        assert!(!ADD_FACES.overlaps(&REMOVE_FACES));
        parts.push(PANEL);
        crate::viewport::assert_modal_fits(
            |client| ModalFrame::at(client, PANEL.size(), PANEL.h, PANEL.point()),
            &parts,
        );
    }

    #[test]
    fn moving_about_changes_nothing_until_it_is_accepted() {
        for kind in KINDS {
            let mut look = Appearance::default();
            let mut picker = LookPicker::new(kind, &look);
            assert_eq!(picker.selected, 0);
            for (x, y) in [(1, 1), (0, 9), (9, 0), (-1, 0)] {
                picker.navigate(x, y);
                assert!(picker.selected < kind.len());
            }
            assert_eq!(
                picker.point(slot(5, kind.len()).center(), &mut look),
                Action::KeepOpen
            );
            let preview = picker.board_look(look);
            if kind == Kind::Tables {
                assert_eq!(preview.table, TableTheme::ALL[5]);
            } else {
                assert_eq!(preview, look);
            }
            assert_eq!(picker.point(BACK.center(), &mut look), Action::Cancel);
            assert_eq!(look, Appearance::default());
            assert_eq!(picker.point(APPLY.center(), &mut look), Action::Accept);
            assert_ne!(look, Appearance::default());
            assert_eq!(LookPicker::new(kind, &look).selected, 5);
        }
    }

    #[test]
    fn a_picture_in_use_stays_chosen_until_another_is_picked() {
        let own = Appearance {
            table: TableTheme::Picture,
            back: BackTheme::Picture,
            ..Appearance::default()
        };
        for kind in [Kind::Tables, Kind::Backs] {
            let mut look = own;
            let mut picker = LookPicker::new(kind, &look);
            picker.navigate(0, 0);
            picker.accept(&mut look);
            assert_eq!(look, own);
            picker.navigate(-1, 0);
            picker.accept(&mut look);
            assert_ne!(look, own);
            let place = picker.place().unwrap();
            let action = picker.point(PICTURE.center(), &mut look);
            assert_eq!(action, Action::Picture(place));
        }
    }

    #[test]
    fn a_look_of_ones_own_can_be_kept_used_and_removed() {
        let mixed = Appearance {
            table: TableTheme::Autumn,
            ..Appearance::default()
        };
        let mut look = mixed;
        let mut picker = LookPicker::new(Kind::Themes, &look);
        assert_eq!(picker.own(), Some(0));
        picker.accept(&mut look);
        assert_eq!(look.own[0], Some(Theme::of(&mixed)));
        READY[3].1.apply(&mut look);
        // Using it later does not overwrite it with the look of the moment.
        picker.accept(&mut look);
        assert_eq!(look.table, TableTheme::Autumn);
        picker.point(REMOVE.center(), &mut look);
        assert_eq!(look, mixed);
    }
}
