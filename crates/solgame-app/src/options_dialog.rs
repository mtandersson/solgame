//! The Options dialog, with the choosers that open on top of it.
use crate::appearance::Appearance;
use crate::appearance_panel::{self, Page, Target, PAGES, THEME};
use crate::look_picker::{self, Kind, LookPicker};
use crate::own_picture::Place;
use crate::themes::Theme;
use crate::toolkit::*;
use crate::{
    art, chrome, faces_dialog, own_faces, own_picture, persist_appearance, picture_dialog,
    preview_choice, shortcut, table_theme,
};
use solgame_app::generic_table::GenericTable;

pub(crate) enum Outcome {
    Open,
    /// Keep what was chosen.
    Accept,
    /// Back to the look from before the dialog.
    Cancel,
}

pub(crate) struct Options {
    /// The look when the dialog opened.
    pub(crate) original: Appearance,
    page: Page,
    focus: usize,
    /// Whether the keyboard was used last, and where the pointer was then.
    keys: (bool, Vec2),
    look: Option<LookPicker>,
    /// These two open from the look picker, and lie on top of it.
    picture: Option<picture_dialog::Dialog>,
    faces: Option<faces_dialog::Dialog>,
}

impl Options {
    pub(crate) fn open(look: Appearance) -> Self {
        Self {
            original: look,
            page: Page::default(),
            focus: THEME,
            keys: (true, appearance_panel::cursor()),
            look: None,
            picture: None,
            faces: None,
        }
    }

    /// Save the chosen look. The answer is what went wrong.
    pub(crate) fn keep(
        &self,
        look: &mut Appearance,
        table: &mut GenericTable,
    ) -> Option<&'static str> {
        let saved = self.save_pictures(look);
        table.set_next_scoring(look.scoring);
        persist_appearance(*look);
        (!saved).then_some("Could not save your picture. The look is as before.")
    }

    /// Give up the choices. The answer is the look from before.
    pub(crate) fn discard(&self) -> Appearance {
        own_picture::forget();
        self.original
    }

    pub(crate) fn input(&mut self, look: &mut Appearance, pressed: bool) -> Outcome {
        if self.look.is_some() {
            self.chooser_input(look, pressed);
            Outcome::Open
        } else if is_key_pressed(KeyCode::Escape) {
            Outcome::Cancel
        } else if shortcut(
            is_key_pressed(chrome::Tool::Look.code()),
            pressed,
            appearance_panel::cursor(),
            appearance_panel::CLOSE,
        ) {
            Outcome::Accept
        } else {
            self.panel_input(look, pressed)
        }
    }

    fn chooser_input(&mut self, look: &mut Appearance, pressed: bool) {
        if let Some(open) = &mut self.picture {
            match open.input(pressed, look) {
                picture_dialog::Outcome::Open => (),
                picture_dialog::Outcome::Back => self.picture = None,
                picture_dialog::Outcome::Use => (self.picture, self.look) = (None, None),
            }
        } else if let Some(open) = &mut self.faces {
            match open.input(pressed) {
                faces_dialog::Outcome::Open => (),
                faces_dialog::Outcome::Back => self.faces = None,
                faces_dialog::Outcome::Added(place) => {
                    look.visual.face = art::FaceTheme::Own(place);
                    (self.faces, self.look) = (None, None);
                }
            }
        } else if let Some(open) = &mut self.look {
            match open.input(pressed, look) {
                look_picker::Action::KeepOpen => (),
                look_picker::Action::Picture(place) => {
                    self.picture = Some(picture_dialog::Dialog::open(place, look));
                }
                look_picker::Action::AddFaces => self.faces = Some(faces_dialog::Dialog::open()),
                look_picker::Action::RemoveFaces(place) => {
                    let removed = own_faces::remove(place);
                    if let Err(error) = &removed {
                        eprintln!("Could not remove your cards: {error}");
                    } else {
                        // They are gone whether Options is saved or not.
                        let before = self.original;
                        self.original.forget_faces(place);
                        look.forget_faces(place);
                        if self.original != before {
                            persist_appearance(self.original);
                        }
                    }
                    let mut picker = LookPicker::new(Kind::Faces, look);
                    picker.failed = removed.is_err();
                    self.look = Some(picker);
                }
                look_picker::Action::Cancel | look_picker::Action::Accept => self.look = None,
            }
        }
    }

    fn panel_input(&mut self, look: &mut Appearance, clicked: bool) -> Outcome {
        let pressed = is_key_pressed;
        use KeyCode::*;
        let click = clicked
            .then(|| appearance_panel::target(self.page, look))
            .flatten();
        if !get_keys_pressed().is_empty() {
            self.keys = (true, appearance_panel::cursor());
        } else if clicked || appearance_panel::cursor() != self.keys.1 {
            self.keys.0 = false;
        }
        let control = keys::modifiers(Tab).ctrl;
        let back = pressed(Left) || pressed(Up) || (pressed(Tab) && keys::shift());
        let sideways = pressed(Left) || pressed(Right);
        // Not M, which is Super hint on the table. Ctrl+J is the animation speed.
        let direct = |key| pressed(key) && !(key == J && keys::modifiers(J).ctrl);
        if let Some(index) = [F2, F3, F4, J].into_iter().position(direct) {
            self.page = Page::of(index);
            self.focus = index;
            preview_choice(look, index, false);
        } else if control && pressed(Tab) || sideways && self.focus == PAGES {
            self.page = self.page.change(back);
            self.focus = PAGES;
        } else if sideways && appearance_panel::step(look, self.focus, back) {
            // The setting shows its next choice.
        } else if pressed(Tab) || sideways || pressed(Up) || pressed(Down) {
            self.focus = appearance_panel::tab_step(self.page, self.focus, back);
        } else if let Some(Target::Page(page)) = click {
            self.page = page;
            self.focus = PAGES;
        } else if let Some(Target::Choice(id, choice)) = click {
            self.focus = id;
            appearance_panel::set(look, id, choice);
        } else if let Some(index) = if pressed(Enter) || pressed(Space) {
            Some(self.focus)
        } else if pressed(T) {
            self.page = Page::Look;
            Some(THEME)
        } else if let Some(Target::Control(index)) = click {
            Some(index)
        } else {
            None
        } {
            self.focus = index;
            let mut pick = |kind| self.look = Some(LookPicker::new(kind, look));
            match index {
                PAGES => self.page = self.page.change(false),
                THEME => pick(Kind::Themes),
                0 => pick(Kind::Tables),
                1 => pick(Kind::Faces),
                2 => pick(Kind::Backs),
                12 => return Outcome::Cancel,
                13 => return Outcome::Accept,
                _ => preview_choice(look, index, false),
            }
        }
        Outcome::Open
    }

    /// Store the pictures that the accepted look uses. False if that failed, and
    /// the pictures are as before.
    pub(crate) fn save_pictures(&self, look: &mut Appearance) -> bool {
        let original = &self.original;
        // A picture tried and left again must not replace the stored one.
        let theme = Theme::of(look);
        let mixes = look.visual.own.into_iter().chain([Some(theme)]).flatten();
        let new: Vec<_> = mixes
            .filter(|mix| *mix == theme || !original.visual.own.contains(&Some(*mix)))
            .collect();
        let used = |place| {
            new.iter().any(|mix| match place {
                Place::Table => mix.table == table_theme::TableTheme::Picture,
                Place::Back => mix.back == art::BackTheme::Picture,
            })
        };
        if own_picture::chosen(Place::Table).is_some() && !used(Place::Table) {
            // The shade was for the picture that is dropped now.
            look.visual.picture = original.visual.picture;
        }
        let saved = own_picture::save(used);
        if let Err(error) = &saved {
            eprintln!("Could not save your picture: {error}");
            own_picture::forget();
            (look.visual.table, look.visual.back) = (original.visual.table, original.visual.back);
            look.visual.picture = original.visual.picture;
            look.visual.own = original.visual.own;
        }
        saved.is_ok()
    }

    pub(crate) fn board_look(&self, look: Appearance) -> Appearance {
        match self.look {
            Some(picker) if self.picture.is_none() && self.faces.is_none() => {
                picker.board_look(look)
            }
            _ => look,
        }
    }

    pub(crate) fn draw(&self, look: Appearance, still: bool) {
        if let Some(dialog) = &self.picture {
            dialog.draw(look);
        } else if let Some(dialog) = &self.faces {
            dialog.draw(look.visual.table);
        } else if let Some(picker) = self.look {
            picker.draw(look);
        } else {
            appearance_panel::draw(look, self.page, self.focus, self.keys.0, still);
        }
    }
}
