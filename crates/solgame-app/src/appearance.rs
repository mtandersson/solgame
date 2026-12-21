use crate::{
    art::{BackTheme, FaceTheme},
    table_theme::TableTheme,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::palette::Style;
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
        self.style.publish();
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
    pub style: Style,
    pub draw: DrawProfile,
    pub table: TableTheme,
    pub face: FaceTheme,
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
    /// Tell suits apart by hue: green clubs, blue diamonds (not only red and black).
    pub four_colour: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            style: Style::Light,
            draw: DrawProfile::One,
            table: TableTheme::default(),
            face: FaceTheme::default(),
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
            four_colour: false,
        }
    }
}

impl Appearance {
    fn parse(input: &str) -> Self {
        let mut result = Self::default();
        for line in input.lines() {
            match line {
                "style=Classic" => result.style = Style::Classic,
                "style=Dark" => result.style = Style::Dark,
                "draw=3" => result.draw = DrawProfile::Three,
                "table=felt" => result.table = TableTheme::Felt,
                "table=midnight" => result.table = TableTheme::Midnight,
                "table=walnut" => result.table = TableTheme::Walnut,
                "table=classic-green" => result.table = TableTheme::ClassicGreen,
                line if line.starts_with("face=") => {
                    if let Some(theme) = FaceTheme::from_key(&line[5..]) {
                        result.face = theme;
                    }
                }
                "back=crown" => result.back = BackTheme::Crown,
                "back=lattice" => result.back = BackTheme::Lattice,
                "back=beacon" => result.back = BackTheme::Beacon,
                "back=blue-diagonal" => result.back = BackTheme::BlueDiagonal,
                "back=red-diagonal" => result.back = BackTheme::RedDiagonal,
                "back=green-dots" => result.back = BackTheme::GreenDots,
                "back=violet-plaid" => result.back = BackTheme::VioletPlaid,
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
                "timer=off" => result.show_timer = false,
                "klondike-score=none" => result.scoring = ScoringMode::None,
                "klondike-score=standard" => result.scoring = ScoringMode::Standard,
                "klondike-score=vegas" => result.scoring = ScoringMode::Vegas,
                "confirm-abandon=off" => result.confirm_abandon = false,
                _ => {}
            }
        }
        result
    }

    fn encode(self) -> String {
        let table = match self.table {
            TableTheme::Felt => "felt",
            TableTheme::Midnight => "midnight",
            TableTheme::Walnut => "walnut",
            TableTheme::ClassicGreen => "classic-green",
        };
        let face = self.face.key();
        let back = match self.back {
            BackTheme::Lattice => "lattice",
            BackTheme::Crown => "crown",
            BackTheme::Beacon => "beacon",
            BackTheme::BlueDiagonal => "blue-diagonal",
            BackTheme::RedDiagonal => "red-diagonal",
            BackTheme::GreenDots => "green-dots",
            BackTheme::VioletPlaid => "violet-plaid",
        };
        let motion = if self.reduced_motion {
            "reduced"
        } else {
            "full"
        };
        let on = |v: bool| if v { "on" } else { "off" };
        format!(
            "table={table}\nface={face}\nback={back}\nmotion={motion}\nauto-move={}\nforced-reveals={}\nright-foundation={}\ndouble-foundation={}\ndouble-tableau={}\nright-tableau={}\ndrop-hints={}\nconfirm-abandon={}\ntimer={}\nstuck={}\nklondike-score={}\nstyle={}\ndraw={}\nsuits={}\ninput={}\nsingle={}\n",
            on(self.auto_move),on(self.forced_reveals),
            self.right_foundation.map(on).unwrap_or("native"),self.double_foundation.map(on).unwrap_or("native"),on(self.double_tableau),on(self.right_tableau),on(self.drop_hints),
            on(self.confirm_abandon),on(self.show_timer),on(self.show_stuck),match self.scoring { ScoringMode::None => "none", ScoringMode::Standard => "standard", ScoringMode::Vegas => "vegas" },self.style.name(),if self.draw==DrawProfile::Three{3}else{1},if self.four_colour{"four-colour"}else{"two-colour"},match self.input{InputStyle::Click=>"click",InputStyle::Both=>"both",InputStyle::Drag=>"drag"},on(self.single)
        )
    }

    pub fn load() -> Self {
        use std::io::Read;
        let mut input = String::new();
        if path()
            .and_then(|path| std::fs::File::open(path).ok())
            .is_some_and(|file| file.take(1024).read_to_string(&mut input).is_ok())
        {
            // The old 'Contrast' window style is now the High contrast setting.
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

    pub fn save(self) -> std::io::Result<()> {
        let path = path().ok_or_else(|| std::io::Error::other("No user data directory"))?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        atomic_save(&path, self.encode().as_bytes())
    }
}

/// Whether the file still holds the retired 'Contrast' window style.
fn uses_legacy_contrast(input: &str) -> bool {
    input.lines().any(|line| line.trim() == "style=Contrast")
}

pub(crate) fn atomic_save(path: &std::path::Path, contents: &[u8]) -> std::io::Result<()> {
    use std::{fs, io::Write, time::SystemTime};

    let nonce = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let scratch = path.with_extension(format!("{}.{}.tmp", std::process::id(), nonce));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&scratch)?;
    let result = file.write_all(contents).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&scratch, path));
    if result.is_err() {
        let _ = fs::remove_file(scratch);
    }
    result
}

fn absolute_env(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

fn path() -> Option<PathBuf> {
    user_config("appearance.conf")
}

pub(crate) fn user_config(name: &str) -> Option<PathBuf> {
    let dir = if cfg!(target_os = "windows") {
        absolute_env("APPDATA")
    } else if cfg!(target_os = "macos") {
        absolute_env("HOME").map(|p| p.join("Library/Application Support"))
    } else {
        absolute_env("XDG_CONFIG_HOME").or_else(|| absolute_env("HOME").map(|p| p.join(".config")))
    }?;
    Some(dir.join("solgame").join(name))
}

#[cfg(test)]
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
            Style::Light
        );
        assert!(Style::ALL.iter().all(|s| s.name() != "Contrast"));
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
            style: Style::Dark,
            draw: DrawProfile::Three,
            table: TableTheme::Walnut,
            face: FaceTheme::LargeIndex,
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
            four_colour: true,
        };
        assert_eq!(Appearance::parse(&appearance.encode()), appearance);
        for style in Style::ALL {
            let styled = Appearance {
                style,
                ..appearance
            };
            assert_eq!(Appearance::parse(&styled.encode()), styled);
        }
        let all = Appearance {
            table: TableTheme::ClassicGreen,
            face: FaceTheme::Traditional,
            back: BackTheme::VioletPlaid,
            ..Appearance::default()
        };
        assert_eq!(Appearance::parse(&all.encode()), all);
        let crown = Appearance {
            back: BackTheme::Crown,
            ..all
        };
        assert_eq!(Appearance::parse(&crown.encode()), crown);
        for face in FaceTheme::ALL {
            let themed = Appearance { face, ..all };
            assert_eq!(Appearance::parse(&themed.encode()), themed);
        }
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
                "cartoon"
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
