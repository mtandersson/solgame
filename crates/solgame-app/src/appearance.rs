mod config_fs;
#[cfg(feature = "window")]
mod preferences_codec;
#[cfg(test)]
pub(crate) use config_fs::test_folder::TestFolder;
pub(crate) use config_fs::{atomic_save, read_choice, read_game_keys, save_config, user_config};
#[cfg(feature = "window")]
use preferences_codec::uses_legacy_contrast;

#[cfg(feature = "window")]
use crate::{
    art::{BackTheme, FaceTheme},
    own_picture::Showing,
    table_theme::TableTheme,
};

const FILE: &str = "appearance.conf";
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(feature = "window")]
use crate::palette::{Mode, Style};
use solgame_core::{scoring::Mode as ScoringMode, DrawProfile};
thread_local! {static DEFAULT_DRAW:std::cell::Cell<DrawProfile>=const{std::cell::Cell::new(DrawProfile::One)};}
pub fn default_draw() -> DrawProfile {
    DEFAULT_DRAW.get()
}
static CONFIRM_ABANDON: AtomicBool = AtomicBool::new(true);
static FOUR_COLOUR: AtomicBool = AtomicBool::new(false);

/// Whether the four-colour suit option is on (read by the card artwork).
pub fn four_colour_suits() -> bool {
    FOUR_COLOUR.load(Ordering::Relaxed)
}

impl Appearance {
    /// Publish the setting that command handlers read without threading `Appearance` through.
    pub fn publish(self) {
        #[cfg(feature = "window")]
        {
            crate::palette::publish(self.style, self.mode);
            self.table.publish();
            crate::own_picture::publish(self.picture);
        }
        DEFAULT_DRAW.set(self.draw);
        CONFIRM_ABANDON.store(self.confirm_abandon, Ordering::Relaxed);
        FOUR_COLOUR.store(self.four_colour, Ordering::Relaxed);
    }
}

/// Whether replacing a deal in progress needs a second press.
pub fn confirm_abandon() -> bool {
    CONFIRM_ABANDON.load(Ordering::Relaxed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputStyle {
    Both,
    Drag,
    Click,
}
impl InputStyle {
    pub const ALL: [Self; 3] = [Self::Both, Self::Drag, Self::Click];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Appearance {
    pub input: InputStyle,
    pub single: bool,
    #[cfg(feature = "window")]
    pub style: Style,
    #[cfg(feature = "window")]
    pub mode: Mode,
    pub draw: DrawProfile,
    #[cfg(feature = "window")]
    pub table: TableTheme,
    #[cfg(feature = "window")]
    pub face: FaceTheme,
    #[cfg(feature = "window")]
    pub back: BackTheme,
    /// Skip glides and celebrations; saved so it survives relaunch.
    pub reduced_motion: bool,
    /// Play safe foundation moves automatically after each move.
    pub auto_move: bool,
    /// Opt in to a mechanically forced Auto move that turns a hidden card.
    pub forced_reveals: bool,
    /// Highlight where a dragged card can go.
    pub drop_hints: bool,
    pub right_foundation: Option<bool>,
    pub right_tableau: bool,
    pub double_foundation: Option<bool>,
    pub double_tableau: bool,
    /// Ask before replacing a deal in progress.
    pub confirm_abandon: bool,
    pub show_timer: bool,
    /// Classic Klondike only, taking effect on the next deal.
    pub scoring: ScoringMode,
    pub show_stuck: bool,
    /// With `show_stuck`, also say when the deal can no longer be won (#1041).
    pub warn_lost: bool,
    /// Tell suits apart by hue: green clubs, blue diamonds (not only red and black).
    pub four_colour: bool,
    /// How their own table picture is shown.
    #[cfg(feature = "window")]
    pub picture: Showing,
    /// Themes that the player has put together.
    #[cfg(feature = "window")]
    pub own: crate::themes::Own,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            #[cfg(feature = "window")]
            style: Style::default(),
            #[cfg(feature = "window")]
            mode: Mode::default(),
            draw: DrawProfile::One,
            #[cfg(feature = "window")]
            table: TableTheme::default(),
            #[cfg(feature = "window")]
            face: FaceTheme::default(),
            #[cfg(feature = "window")]
            back: BackTheme::default(),
            reduced_motion: false,
            auto_move: false,
            forced_reveals: false,
            drop_hints: false,
            right_foundation: None,
            right_tableau: false,
            double_foundation: None,
            double_tableau: false,
            input: InputStyle::Both,
            single: false,
            confirm_abandon: true,
            show_timer: true,
            scoring: ScoringMode::None,
            show_stuck: true,
            warn_lost: false,
            four_colour: false,
            #[cfg(feature = "window")]
            picture: Showing::default(),
            #[cfg(feature = "window")]
            own: [None; crate::themes::OWN],
        }
    }
}

impl Appearance {
    /// Use the usual faces where a set of the player's own was, since it is gone.
    #[cfg(feature = "window")]
    pub fn forget_faces(&mut self, place: u8) {
        let own = self.own.iter_mut().flatten().map(|theme| &mut theme.face);
        for face in own.chain([&mut self.face]) {
            if *face == FaceTheme::Own(place) {
                *face = FaceTheme::default();
            }
        }
    }

    fn parse(input: &str) -> Self {
        let mut result = Self::default();
        for line in input.lines() {
            match line {
                "draw=3" => result.draw = DrawProfile::Three,
                "motion=reduced" => result.reduced_motion = true,
                "suits=four-colour" => result.four_colour = true,
                "auto-move=on" => result.auto_move = true,
                "forced-reveals=on" => result.forced_reveals = true,
                "right-foundation=on" => result.right_foundation = Some(true),
                "right-foundation=off" => result.right_foundation = Some(false),
                "double-foundation=on" => result.double_foundation = Some(true),
                "double-foundation=off" => result.double_foundation = Some(false),
                "input=click" => result.input = InputStyle::Click,
                "input=drag" => result.input = InputStyle::Drag,
                "single=on" => result.single = true,
                "double-tableau=on" => result.double_tableau = true,
                "right-tableau=on" => result.right_tableau = true,
                "drop-hints=on" => result.drop_hints = true,
                "stuck=off" => result.show_stuck = false,
                "warn-lost=on" => result.warn_lost = true,
                "timer=off" => result.show_timer = false,
                "klondike-score=none" => result.scoring = ScoringMode::None,
                "klondike-score=standard" => result.scoring = ScoringMode::Standard,
                "klondike-score=vegas" => result.scoring = ScoringMode::Vegas,
                "confirm-abandon=off" => result.confirm_abandon = false,
                #[cfg(feature = "window")]
                _ => result.parse_visual(line),
                #[cfg(not(feature = "window"))]
                _ => {}
            }
        }
        result
    }

    pub fn load() -> Self {
        use std::io::Read;
        let mut input = String::new();
        if user_config(FILE)
            .and_then(|path| solgame_app::files::File::open(path).ok())
            .is_some_and(|file| file.take(4096).read_to_string(&mut input).is_ok())
        {
            // The old 'Contrast' window style is now the High contrast setting.
            #[cfg(feature = "window")]
            if uses_legacy_contrast(&input) {
                let migrated = Self::parse(&input);
                // Keep the user's high contrast choice even if the config can't be rewritten.
                let _ = migrated.save();
                crate::view_options::enable_contrast();
                return migrated;
            }
            Self::parse(&input)
        } else {
            Self::default()
        }
    }

    #[cfg(feature = "window")]
    pub fn save(self) -> std::io::Result<()> {
        save_config(FILE, &self.encode())
    }
}

#[test]
fn play_preferences_survive_window_settings() {
    let look = Appearance::parse("style=Classic\ndraw=3\nface=Classic\nklondike-score=vegas\nauto-move=on\nforced-reveals=on\nconfirm-abandon=off");
    assert_eq!(look.draw, DrawProfile::Three);
    assert_eq!(look.scoring, ScoringMode::Vegas);
    assert!(look.auto_move && look.forced_reveals);
    assert!(!look.confirm_abandon);
}

#[cfg(all(test, feature = "window"))]
mod tests {
    use super::*;
    #[test]
    fn atomic_save_replaces_existing_preferences() -> std::io::Result<()> {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("solgame-appearance-{}-{nonce}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let result = (|| {
            let path = dir.join("appearance.conf");
            atomic_save(&path, b"table=felt\n")?;
            atomic_save(&path, b"table=walnut\n")?;
            assert_eq!(std::fs::read(path)?, b"table=walnut\n");
            assert_eq!(std::fs::read_dir(&dir)?.count(), 1);
            Ok(())
        })();
        let cleanup = std::fs::remove_dir_all(dir);
        result.and(cleanup)
    }

    #[test]
    fn vegas_preference_round_trips_alongside_old_settings() {
        assert_eq!(Appearance::parse("draw=3").scoring, ScoringMode::None);
        assert_eq!(
            Appearance::parse("klondike-score=standard").scoring,
            ScoringMode::Standard
        );
        assert_eq!(
            Appearance::parse("klondike-score=vegas\nklondike-score=none").scoring,
            ScoringMode::None
        );
        let vegas = Appearance {
            scoring: ScoringMode::Vegas,
            ..Appearance::default()
        };
        assert_eq!(Appearance::parse(&vegas.encode()), vegas);
    }

    #[test]
    fn legacy_contrast_style_is_detected_and_parsed_as_the_default_style() {
        assert!(uses_legacy_contrast("table=felt\nstyle=Contrast\r\n"));
        assert!(!uses_legacy_contrast("style=Dark\n"));
        assert_eq!(
            Appearance::parse("style=Contrast\ntable=walnut").style,
            Style::Modern
        );
        assert!(Style::ALL.iter().all(|s| s.name() != "Contrast"));
    }

    #[test]
    fn styles_saved_before_there_was_a_mode_keep_a_dark_window_dark() {
        let look = |text: &str| {
            let look = Appearance::parse(text);
            (look.style, look.mode)
        };
        assert_eq!(look("style=Dark"), (Style::Modern, Mode::Dark));
        assert_eq!(look("style=Light"), (Style::Modern, Mode::System));
        assert_eq!(look("style=Classic"), (Style::Classic, Mode::System));
        assert_eq!(look(""), (Style::Modern, Mode::System));
    }

    #[test]
    fn legacy_auto_preferences_do_not_authorize_forced_reveals() {
        let old = Appearance::parse("auto-move=on\ndraw=3");
        assert!(old.auto_move && !old.forced_reveals);
        let explicit = Appearance::parse("forced-reveals=on");
        assert!(explicit.forced_reveals && !explicit.auto_move);
        assert_eq!(Appearance::parse(&explicit.encode()), explicit);
    }

    #[test]
    fn preferences_round_trip() {
        let appearance = Appearance {
            #[cfg(feature = "window")]
            style: Style::Classic,
            #[cfg(feature = "window")]
            mode: Mode::Dark,
            draw: DrawProfile::Three,
            #[cfg(feature = "window")]
            table: TableTheme::Walnut,
            #[cfg(feature = "window")]
            face: FaceTheme::LargeIndex,
            #[cfg(feature = "window")]
            back: BackTheme::Beacon,
            reduced_motion: true,
            auto_move: true,
            forced_reveals: true,
            scoring: ScoringMode::Standard,
            drop_hints: true,
            right_foundation: Some(false),
            right_tableau: true,
            double_foundation: Some(true),
            double_tableau: true,
            input: InputStyle::Click,
            single: true,
            confirm_abandon: false,
            show_timer: false,
            show_stuck: false,
            warn_lost: true,
            four_colour: true,
            #[cfg(feature = "window")]
            picture: Showing {
                fit: crate::own_picture::Fit::Tiles,
                shade: 60,
            },
            #[cfg(feature = "window")]
            own: [
                None,
                Some(crate::themes::READY[11].1),
                None,
                Some(crate::themes::READY[2].1),
            ],
        };
        assert_eq!(Appearance::parse(&appearance.encode()), appearance);
        for style in Style::ALL {
            for mode in Mode::ALL {
                let styled = Appearance {
                    style,
                    mode,
                    ..appearance
                };
                assert_eq!(Appearance::parse(&styled.encode()), styled);
            }
        }
        let all = Appearance {
            #[cfg(feature = "window")]
            table: TableTheme::ClassicGreen,
            #[cfg(feature = "window")]
            face: FaceTheme::Traditional,
            #[cfg(feature = "window")]
            back: BackTheme::VioletPlaid,
            ..Appearance::default()
        };
        assert_eq!(Appearance::parse(&all.encode()), all);
        for face in FaceTheme::ALL {
            let themed = Appearance { face, ..all };
            assert_eq!(Appearance::parse(&themed.encode()), themed);
        }
        let mut own = Appearance {
            #[cfg(feature = "window")]
            face: FaceTheme::Own(2),
            ..all
        };
        own.own[1] = Some(crate::themes::Theme::of(&own));
        assert_eq!(Appearance::parse(&own.encode()), own);
        own.forget_faces(1);
        assert_eq!(own.face, FaceTheme::Own(2));
        own.forget_faces(2);
        assert!([own.face, own.own[1].unwrap().face] == [FaceTheme::Classic; 2]);
        for back in BackTheme::ALL {
            let themed = Appearance { back, ..all };
            assert_eq!(Appearance::parse(&themed.encode()), themed);
        }
        // Names in files from older versions must keep their meaning.
        assert_eq!(
            BackTheme::ALL.map(BackTheme::key)[..6],
            [
                "lattice",
                "beacon",
                "blue-diagonal",
                "red-diagonal",
                "green-dots",
                "violet-plaid"
            ]
        );
        assert_eq!(
            FaceTheme::ALL.map(FaceTheme::key),
            [
                "classic",
                "large-index",
                "traditional",
                "illustrated",
                "woodcut",
                "ornamental",
                "retro-pixel",
                "cartoon",
                "english-pattern"
            ]
        );
        // Files from before these settings existed keep the old behaviour.
        let old = Appearance::parse("table=walnut\nmotion=full\n");
        assert!(old.confirm_abandon && !old.auto_move && !old.drop_hints);
        assert_eq!(
            Appearance::parse("table=invalid\nface=unknown"),
            Appearance::default()
        );
    }
}
