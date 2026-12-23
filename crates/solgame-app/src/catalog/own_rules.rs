//! The library's dialog for the player's own rules, and the file that keeps them.
use super::Variant;
use crate::{
    appearance::{atomic_save, user_config},
    art::{plate, rgb, strong, text_width, words},
    dialog_style,
    palette::palette,
    viewport::ModalFrame,
};
use macroquad::prelude::*;
use solgame_app::{
    own_rules::{self, Named, MAX_NAME},
    platform,
    spec_game::SpecGame,
};
use solgame_core::engine::{
    house_rules::{self, Build, EmptyColumns, HouseRules, Together},
    registry::{self, Entry},
    Redeals,
};
use std::io::{self, Read};
use std::path::Path;

const FILE: &str = "own-rules.conf";
const MAX_BYTES: u64 = 256 * 1024;

/// Read the saved rules at startup. An unreadable file is left alone.
pub fn load() {
    match user_config(FILE).map(|path| read(&path)) {
        Some(Ok((list, _))) => own_rules::publish(list),
        Some(Err(error)) => eprintln!("Could not read your own rules: {error}"),
        None => (),
    }
}

fn read(path: &Path) -> io::Result<(Vec<Named>, Vec<String>)> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid own-rules list");
    let file = match solgame_app::files::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Default::default()),
        Err(error) => return Err(error),
    };
    let mut text = String::new();
    if file.take(MAX_BYTES + 1).read_to_string(&mut text)? as u64 > MAX_BYTES {
        return Err(invalid());
    }
    own_rules::decode(&text).ok_or_else(invalid)
}

/// Replace `old` (if any) with `new` (if any) in the file, and return the list.
/// Starts from the file, so what another window saved is kept.
fn change(path: &Path, old: Option<SpecGame>, new: Option<Named>) -> io::Result<Vec<Named>> {
    let (mut list, unknown) = read(path)?;
    let at = old.and_then(|old| list.iter().position(|named| named.game == old));
    list.retain(|named| Some(named.game) != old && new.is_none_or(|new| new.game != named.game));
    if let Some(new) = new {
        list.insert(at.unwrap_or(list.len()).min(list.len()), new);
    }
    let text = own_rules::encode(&list, &unknown);
    if text.len() as u64 > MAX_BYTES {
        return Err(io::Error::other("Too many saved rules"));
    }
    if let Some(parent) = path.parent() {
        solgame_app::files::create_dir_all(parent)?;
    }
    atomic_save(path, text.as_bytes())?;
    Ok(list)
}

const PANEL: Rect = Rect::new(180., 40., 640., 598.);
const NAME: Rect = Rect::new(430., 124., 360., 32.);
const DELETE: Rect = button_at(0);
const COPY: Rect = button_at(1);
const PASTE: Rect = button_at(2);
const CANCEL: Rect = button_at(3);
const SAVE: Rect = button_at(4);

const fn button_at(place: usize) -> Rect {
    Rect::new(204. + place as f32 * 120., 588., 112., 34.)
}

/// Games of different kinds that a new game may start from.
const STARTS: [&str; 6] = [
    "klondike-draw1",
    "freecell",
    "forty-thieves",
    "yukon",
    "easthaven",
    "spider-4suit",
];

fn frame() -> ModalFrame {
    ModalFrame::for_window(PANEL.size(), PANEL.h, PANEL.point())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Start,
    Name,
    Draw,
    Redeals,
    Empty,
    Build,
    Together,
    Columns,
    Cells,
    Decks,
}

impl Row {
    const fn label(self) -> &'static str {
        match self {
            Self::Start => "Start from",
            Self::Name => "Name",
            Self::Draw => "Cards drawn at a time",
            Self::Redeals => "Times through again",
            Self::Empty => "Empty columns take",
            Self::Build => "Columns build in",
            Self::Together => "Cards moved at a time",
            Self::Columns => "Columns",
            Self::Cells => "Free cells",
            Self::Decks => "Decks",
        }
    }
}

fn row(index: usize) -> Rect {
    NAME.offset(vec2(0., index as f32 * 40.))
}

/// The "less" and "more" buttons of a setting.
fn arrows(index: usize) -> [Rect; 2] {
    let r = row(index);
    [
        Rect::new(r.x, r.y, 38., r.h),
        Rect::new(r.right() - 38., r.y, 38., r.h),
    ]
}

/// What the dialog would save, or why it cannot.
enum Verdict {
    Ready(SpecGame, String),
    Refused(String),
}

pub(super) struct Editor {
    base: &'static Entry,
    /// The saved rules being changed; `None` when adding new ones.
    original: Option<Named>,
    name: String,
    rules: HouseRules,
    rows: Vec<Row>,
    focus: usize,
    deleting: bool,
    failed: bool,
    /// What came of copying or pasting rules.
    note: Option<String>,
    /// The browser has yet to hand over the clipboard.
    pasting: bool,
}

pub(super) enum Outcome {
    Open,
    Close,
    /// The list changed; show this game.
    Show(Variant),
}

impl Editor {
    /// Whether the library can offer own rules from this game.
    pub(super) fn offered(variant: Variant) -> bool {
        Self::open(variant).is_some()
    }

    /// From a built-in game this adds rules. From saved rules it changes them.
    pub(super) fn open(variant: Variant) -> Option<Self> {
        let id = variant.spec().id.as_str();
        let base = house_rules::parts(id)
            .map(|(base, _)| base)
            .or_else(|| registry::lookup_str(id))?;
        let rules = HouseRules::in_force(id)?;
        if rules.is_empty() {
            return None;
        }
        let Variant::Spec(game) = variant;
        let original = own_rules::find(game);
        let mut editor = Self {
            base,
            original,
            name: original.map_or_else(String::new, |named| named.name.to_owned()),
            rules,
            rows: Vec::new(),
            focus: 0,
            deleting: false,
            failed: false,
            note: None,
            pasting: false,
        };
        editor.list_rows();
        // The first rule, after the rows that every game has.
        let rule = |row: &Row| !matches!(row, Row::Start | Row::Name);
        editor.focus = editor.rows.iter().position(rule).unwrap_or(0);
        Some(editor)
    }

    /// For a game made from scratch, beginning with what it starts from.
    pub(super) fn new_game() -> Option<Self> {
        let mut editor = Self::open(Variant::from_registry_id(STARTS[0])?)?;
        editor.focus = 0;
        Some(editor)
    }

    fn list_rows(&mut self) {
        let rules = self.rules;
        self.rows = [
            // Saved rules stay the rules of their game.
            self.original.is_none().then_some(Row::Start),
            Some(Row::Name),
            rules.draw.map(|_| Row::Draw),
            rules.redeals.map(|_| Row::Redeals),
            rules.empty.map(|_| Row::Empty),
            rules.build.map(|_| Row::Build),
            rules.together.map(|_| Row::Together),
            rules.columns.map(|_| Row::Columns),
            rules.cells.map(|_| Row::Cells),
            rules.decks.map(|_| Row::Decks),
        ]
        .into_iter()
        .flatten()
        .collect();
        self.focus = self.focus.min(self.rows.len() - 1);
    }

    /// Begin again from the next game in [`STARTS`].
    fn start_from(&mut self, forward: bool) {
        let id = self.base.id().as_str();
        let count = STARTS.len();
        let next = match (STARTS.iter().position(|&start| start == id), forward) {
            (Some(at), true) => (at + 1) % count,
            (Some(at), false) => (at + count - 1) % count,
            (None, true) => 0,
            (None, false) => count - 1,
        };
        if let Some(entry) = registry::lookup_str(STARTS[next]) {
            self.base = entry;
            self.rules = HouseRules::of(entry.spec());
            self.list_rows();
        }
    }

    fn copy(&mut self) {
        self.note = Some(match self.verdict() {
            Verdict::Ready(game, name) => {
                crate::clipboard::Copied::Rules.copy(&own_rules::share(game, &name))
            }
            Verdict::Refused(why) => why,
        });
    }

    /// Take over rules from another player. They are saved only when asked to.
    fn paste(&mut self, text: Option<&str>) {
        let Some(text) = text else {
            self.note = Some("Could not read text from the clipboard.".into());
            return;
        };
        let found = own_rules::received(text);
        let opened = found.and_then(|(game, name)| Some((Self::open(Variant::Spec(game))?, name)));
        let Some((mut editor, name)) = opened else {
            self.note = Some("The clipboard has no Solgame rules. Copy them first.".into());
            return;
        };
        if editor.original.is_none() {
            editor.name = name;
        }
        // Say why if the rules cannot be saved as they are.
        editor.note = matches!(editor.verdict(), Verdict::Ready(..))
            .then(|| "Pasted. Save to keep these rules.".into());
        *self = editor;
    }

    fn verdict(&self) -> Verdict {
        let entry = match self.rules.apply(self.base.id().as_str()) {
            Ok(entry) => entry,
            Err(house_rules::HouseRuleError::Unchanged) => {
                return Verdict::Refused("Change at least one rule to save.".into())
            }
            Err(error) => return Verdict::Refused(error.to_string()),
        };
        if let Some(same) = house_rules::equal_built_in(entry.spec()) {
            let name = same.metadata().name;
            return Verdict::Refused(format!("{name} already plays by these rules."));
        }
        let game = SpecGame::from_id(entry.id().as_str()).expect("validated own rules");
        let others = own_rules::saved()
            .into_iter()
            .filter(|named| self.original.is_none_or(|own| own.game != named.game));
        let name = own_rules::clean(&self.name);
        for other in others {
            if other.game == game {
                return Verdict::Refused(format!("Already saved as “{}”.", other.game.title()));
            }
            if !name.is_empty() && other.name == name {
                return Verdict::Refused("You already use this name.".into());
            }
        }
        Verdict::Ready(game, name)
    }

    fn step(&mut self, row: Row, forward: bool) {
        fn turn<T: Copy + PartialEq>(value: &mut Option<T>, choices: &[T], forward: bool) {
            let at = value
                .and_then(|value| choices.iter().position(|&choice| choice == value))
                .unwrap_or(0);
            let next = if forward {
                at + 1
            } else {
                at + choices.len() - 1
            };
            *value = Some(choices[next % choices.len()]);
        }
        let spec = self.base.spec();
        match row {
            Row::Name => (),
            Row::Start => self.start_from(forward),
            Row::Draw => {
                let choices: Vec<_> = (1..=house_rules::max_draw(spec)).collect();
                turn(&mut self.rules.draw, &choices, forward);
            }
            Row::Redeals => {
                let choices: Vec<_> = (0..=house_rules::MAX_REDEALS)
                    .map(Redeals::Limited)
                    .chain([Redeals::Unlimited])
                    // Only for games that have it themselves.
                    .chain(
                        HouseRules::of(spec)
                            .redeals
                            .filter(|own| *own == Redeals::OneFewerEachPass),
                    )
                    .collect();
                turn(&mut self.rules.redeals, &choices, forward);
            }
            Row::Empty => turn(
                &mut self.rules.empty,
                &house_rules::empty_choices(spec),
                forward,
            ),
            Row::Build => turn(
                &mut self.rules.build,
                &house_rules::build_choices(spec),
                forward,
            ),
            Row::Together => {
                let choices = house_rules::together_choices(spec, self.rules);
                turn(&mut self.rules.together, &choices, forward);
            }
            Row::Columns => {
                let choices: Vec<_> = house_rules::COLUMNS.collect();
                turn(&mut self.rules.columns, &choices, forward);
            }
            Row::Cells => {
                let choices: Vec<_> = (0..=house_rules::MAX_CELLS).collect();
                turn(&mut self.rules.cells, &choices, forward);
            }
            Row::Decks => {
                let choices: Vec<_> = (1..=house_rules::MAX_DECKS).collect();
                turn(&mut self.rules.decks, &choices, forward);
            }
        }
        self.failed = false;
        self.deleting = false;
        self.note = None;
    }

    fn value(&self, row: Row) -> String {
        let number = |n: Option<u8>| n.map_or_else(String::new, |n| n.to_string());
        match row {
            Row::Start => self.base.metadata().name.into(),
            Row::Name => self.name.clone(),
            Row::Draw => number(self.rules.draw),
            Row::Columns => number(self.rules.columns),
            Row::Cells => number(self.rules.cells),
            Row::Decks => number(self.rules.decks),
            Row::Redeals => match self.rules.redeals {
                Some(Redeals::Limited(0)) => "No redeals".into(),
                Some(Redeals::Limited(limit)) => limit.to_string(),
                Some(Redeals::Unlimited) => "Unlimited".into(),
                Some(Redeals::OneFewerEachPass) => "One card fewer each time".into(),
                None => String::new(),
            },
            Row::Empty => match self.rules.empty {
                Some(EmptyColumns::Any) => "Any card",
                Some(EmptyColumns::Kings) => "Only kings",
                Some(EmptyColumns::Nothing) => "Nothing",
                None => "",
            }
            .into(),
            Row::Build => match self.rules.build {
                Some(Build::SameSuit) => "The same suit",
                Some(Build::Alternating) => "Alternating colours",
                Some(Build::SameColour) => "The same colour",
                Some(Build::OtherSuit) => "Any suit but the card’s own",
                Some(Build::AnySuit) => "Any suit",
                None => "",
            }
            .into(),
            Row::Together => match self.rules.together {
                Some(Together::One) => "One",
                Some(Together::Spaces) => "As many as spaces allow",
                Some(Together::Runs) => "A whole run",
                None => "",
            }
            .into(),
        }
    }

    fn save(&mut self, path: Option<&Path>) -> Outcome {
        let Verdict::Ready(game, name) = self.verdict() else {
            // The reason shows where the note was.
            self.note = None;
            return Outcome::Open;
        };
        let named = Named::new(game, &name).expect("validated own rules");
        let old = self.original.map(|own| own.game);
        match path.map(|path| change(path, old, Some(named))) {
            Some(Ok(list)) => {
                own_rules::publish(list);
                Outcome::Show(Variant::Spec(named.game))
            }
            _ => {
                self.failed = true;
                Outcome::Open
            }
        }
    }

    /// The first request asks, the second deletes.
    fn delete(&mut self, path: Option<&Path>) -> Outcome {
        let Some(own) = self.original else {
            return Outcome::Open;
        };
        if !std::mem::replace(&mut self.deleting, true) {
            return Outcome::Open;
        }
        match path.map(|path| change(path, Some(own.game), None)) {
            Some(Ok(list)) => {
                own_rules::publish(list);
                Outcome::Show(
                    Variant::from_registry_id(self.base.id().as_str())
                        .expect("built-in games are in the library"),
                )
            }
            _ => {
                self.failed = true;
                self.deleting = false;
                Outcome::Open
            }
        }
    }

    fn type_text(&mut self, typed: &str, backspace: bool) {
        if self.rows[self.focus] != Row::Name {
            return;
        }
        if backspace {
            self.name.pop();
        }
        let room = MAX_NAME.saturating_sub(self.name.chars().count());
        self.name.extend(typed.chars().take(room));
        if backspace || !typed.is_empty() {
            self.failed = false;
            self.deleting = false;
            self.note = None;
        }
    }

    pub(super) fn input(&mut self, click: bool, typed: &str) -> Outcome {
        use KeyCode::*;
        let mouse = frame().cursor();
        let path = user_config(FILE);
        if is_key_pressed(Escape) || is_key_pressed(F10) {
            if std::mem::take(&mut self.deleting) {
                return Outcome::Open;
            }
            return Outcome::Close;
        }
        if is_key_pressed(Enter) || is_key_pressed(KpEnter) {
            return self.save(path.as_deref());
        }
        crate::clipboard::settle(&mut self.note);
        let hit = |button: Rect| click && button.contains(mouse);
        let control = [LeftControl, RightControl, LeftSuper, RightSuper]
            .into_iter()
            .any(is_key_down);
        if hit(COPY) || (control && is_key_pressed(C)) {
            self.copy();
            return Outcome::Open;
        }
        if hit(PASTE) || (control && is_key_pressed(V)) {
            platform::paste();
            self.pasting = true;
        }
        if self.pasting {
            if let Some(text) = platform::pasted() {
                self.pasting = false;
                self.paste(text.as_deref());
                return Outcome::Open;
            }
        }
        // Some systems also report the letter of a shortcut as typed.
        let typed = if control { "" } else { typed };
        let back = is_key_down(LeftShift) || is_key_down(RightShift);
        let count = self.rows.len();
        if is_key_pressed(Down) || (is_key_pressed(Tab) && !back) {
            self.focus = (self.focus + 1) % count;
        } else if is_key_pressed(Up) || is_key_pressed(Tab) {
            self.focus = (self.focus + count - 1) % count;
        }
        for (key, forward) in [(Left, false), (Right, true)] {
            if is_key_pressed(key) {
                self.step(self.rows[self.focus], forward);
            }
        }
        if is_key_pressed(Delete) {
            return self.delete(path.as_deref());
        }
        self.type_text(typed, is_key_pressed(Backspace));
        if click {
            if SAVE.contains(mouse) {
                return self.save(path.as_deref());
            }
            if CANCEL.contains(mouse) {
                return Outcome::Close;
            }
            if self.original.is_some() && DELETE.contains(mouse) {
                return self.delete(path.as_deref());
            }
            if let Some(index) = (0..count).find(|&i| row(i).contains(mouse)) {
                self.focus = index;
                if let Some(side) = arrows(index).iter().position(|r| r.contains(mouse)) {
                    self.step(self.rows[index], side == 1);
                }
            }
        }
        Outcome::Open
    }

    pub(super) fn draw(&self) {
        let frame = frame();
        let mouse = frame.cursor();
        frame.paint(|| self.paint(mouse));
    }

    fn paint(&self, mouse: Vec2) {
        let ink = rgb(palette().ink);
        let muted = rgb(palette().muted);
        dialog_style::panel(PANEL);
        let heading = match self.original {
            Some(_) => "Change your own rules",
            None => "Your own rules",
        };
        strong(heading, 210., 80., 24., ink);
        let based = format!("Based on {}", self.base.metadata().name);
        words(&based, 210., 106., 16., muted);
        for (index, &setting) in self.rows.iter().enumerate() {
            let r = row(index);
            let baseline = r.y + 23.;
            words(setting.label(), 210., baseline, 17., ink);
            if index == self.focus {
                dialog_style::focus_ring(r);
            }
            plate(r, 4., rgb(palette().bar));
            let value = self.value(setting);
            if setting == Row::Name {
                let (text, colour) = if value.is_empty() && index != self.focus {
                    ("Named after its rules".to_owned(), muted)
                } else {
                    (value, ink)
                };
                // Show the end of a long name, where typing happens.
                let mut shown = text.as_str();
                while text_width(shown, 17.) > r.w - 24. {
                    let mut rest = shown.chars();
                    rest.next();
                    shown = rest.as_str();
                }
                words(shown, r.x + 10., baseline, 17., colour);
                if index == self.focus {
                    let x = r.x + 12. + text_width(shown, 17.);
                    draw_line(x, r.y + 8., x, r.bottom() - 8., 1.5, ink);
                }
            } else {
                crate::art::centered(&value, r.center().x, baseline, 17., ink);
                for (area, sign) in arrows(index).into_iter().zip(["◀", "▶"]) {
                    dialog_style::button(area, sign, 15., false, false, mouse);
                }
            }
        }
        let verdict = self.verdict();
        let changed = match &verdict {
            Verdict::Ready(game, _) => self.original.is_some_and(|own| own.game != *game),
            Verdict::Refused(_) => false,
        };
        let (status, warning) = if self.failed {
            ("Your rules could not be saved.".to_owned(), true)
        } else if self.deleting {
            (
                "Delete these rules? Finished games stay in your history.".to_owned(),
                true,
            )
        } else if let Some(note) = &self.note {
            (note.clone(), false)
        } else {
            match &verdict {
                Verdict::Refused(why) => (why.clone(), false),
                Verdict::Ready(..) if changed => (
                    "Changed rules start with a record of their own.".to_owned(),
                    false,
                ),
                Verdict::Ready(..) => (
                    "Saved in the library next to the original game.".to_owned(),
                    false,
                ),
            }
        };
        let colour = if warning {
            rgb(dialog_style::red(palette()))
        } else {
            muted
        };
        words(&status, 210., 544., 16., colour);
        words(
            "Up and Down: choose a rule    Left and Right: change it    Ctrl+C, Ctrl+V: share",
            210.,
            568.,
            15.,
            muted,
        );
        if self.original.is_some() {
            let label = if self.deleting {
                "Confirm (Del)"
            } else {
                "Delete (Del)"
            };
            dialog_style::button(DELETE, label, 15., false, false, mouse);
        }
        dialog_style::button(COPY, "Copy rules", 15., false, false, mouse);
        dialog_style::button(PASTE, "Paste rules", 15., false, false, mouse);
        dialog_style::button(CANCEL, "Cancel (Esc)", 15., false, false, mouse);
        let ready = matches!(verdict, Verdict::Ready(..));
        dialog_style::button(SAVE, "Save (Enter)", 15., ready, false, mouse);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(id: &str, name: &str) -> Named {
        Named::new(SpecGame::from_id(id).unwrap(), name).unwrap()
    }

    #[test]
    fn saving_changing_and_deleting_keep_the_rest_of_the_file() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-own-list-{}", std::process::id()));
        let path = dir.join(FILE);
        let two = named("klondike-draw1--d2", "Two");
        let kings = named("freecell--ek", "Kings");
        let four = named("klondike-draw1--d4", "Four");
        assert_eq!(change(&path, None, Some(two))?, [two]);
        std::fs::write(
            &path,
            std::fs::read_to_string(&path)? + "future--z1\tLater\n",
        )?;
        assert_eq!(change(&path, None, Some(kings))?, [two, kings]);
        // Changed rules keep their place in the list.
        assert_eq!(change(&path, Some(two.game), Some(four))?, [four, kings]);
        assert_eq!(change(&path, Some(four.game), None)?, [kings]);
        assert_eq!(
            read(&path)?,
            (vec![kings], vec!["future--z1\tLater".into()])
        );
        std::fs::write(&path, "solgame-own-rules-v2\nother\n")?;
        assert!(change(&path, None, Some(two)).is_err());
        assert_eq!(
            std::fs::read_to_string(&path)?,
            "solgame-own-rules-v2\nother\n"
        );
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn the_dialog_offers_only_rules_the_game_has_and_explains_a_refusal() {
        let refused = |editor: &Editor| match editor.verdict() {
            Verdict::Refused(why) => why,
            Verdict::Ready(game, _) => panic!("{} was accepted", game.id()),
        };
        assert!(Editor::open(Variant::from_favorite_key("accordion").unwrap()).is_none());
        let cells = Editor::open(Variant::from_favorite_key("freecell").unwrap()).unwrap();
        assert_eq!(
            cells.rows,
            [
                Row::Start,
                Row::Name,
                Row::Empty,
                Row::Build,
                Row::Together,
                Row::Columns,
                Row::Cells,
                Row::Decks
            ]
        );

        let mut editor = Editor::open(Variant::DRAW_ONE).unwrap();
        assert_eq!(editor.rows.len(), 10);
        assert_eq!(refused(&editor), "Change at least one rule to save.");
        editor.step(Row::Draw, true);
        let Verdict::Ready(game, name) = editor.verdict() else {
            panic!("draw 2 is new");
        };
        assert_eq!((game.id(), name.as_str()), ("klondike-draw1--d2", ""));
        editor.step(Row::Draw, true);
        assert_eq!(
            refused(&editor),
            "Klondike · Draw 3 already plays by these rules."
        );
        // Unlimited wraps to no redeals, and back.
        editor.step(Row::Redeals, true);
        assert_eq!(editor.value(Row::Redeals), "No redeals");
        editor.step(Row::Redeals, false);
        assert_eq!(editor.value(Row::Redeals), "Unlimited");
        // Too many columns for the cards are refused at once, and a deck helps.
        editor.rules.columns = Some(10);
        assert_eq!(
            refused(&editor),
            "There are not enough cards for this many columns."
        );
        editor.step(Row::Decks, true);
        assert!(matches!(editor.verdict(), Verdict::Ready(..)));
        editor.focus = 1;
        editor.type_text(&"å".repeat(MAX_NAME + 5), false);
        assert_eq!(editor.name.chars().count(), MAX_NAME);
        editor.type_text("", true);
        assert_eq!(editor.name.chars().count(), MAX_NAME - 1);
    }

    #[test]
    fn a_new_game_can_start_from_every_kind_and_be_shared() {
        let mut editor = Editor::new_game().unwrap();
        for start in STARTS {
            assert_eq!(editor.base.id().as_str(), start);
            assert_eq!(editor.rows[editor.focus], Row::Start);
            assert!(editor.rows.len() > 3, "{start}");
            editor.step(Row::Start, true);
        }
        editor.step(Row::Start, true);
        editor.step(Row::Cells, true);
        let Verdict::Ready(game, _) = editor.verdict() else {
            panic!("FreeCell with five cells is new");
        };
        let text = own_rules::share(game, "Five");

        let mut other = Editor::new_game().unwrap();
        other.paste(Some("no rules"));
        assert_eq!(other.base.id().as_str(), STARTS[0]);
        other.paste(Some(&text));
        assert_eq!((other.name.as_str(), other.rules), ("Five", editor.rules));
        assert!(matches!(other.verdict(), Verdict::Ready(same, _) if same == game));
    }

    #[test]
    fn the_dialog_fits_every_window() {
        crate::viewport::assert_modal_fits(
            |client| ModalFrame::at(client, PANEL.size(), PANEL.h, PANEL.point()),
            &[PANEL, SAVE, CANCEL, DELETE, row(0), row(9)],
        );
        assert!(row(9).bottom() < 528. && SAVE.right() < PANEL.right() - 10.);
        for pair in [DELETE, COPY, PASTE, CANCEL, SAVE].windows(2) {
            assert!(!pair[0].overlaps(&pair[1]));
        }
        assert!(!row(0).overlaps(&row(1)));
    }
}
