//! The text of `appearance.conf`: one `key=value` line per preference. Unknown
//! lines are ignored, and the last of several lines for a key wins.

use super::{Appearance, InputStyle};
use crate::art::{BackTheme, FaceTheme};
use crate::own_picture::{Fit, Showing, SHADES};
use crate::palette::{Mode, Style};
use crate::table_theme::TableTheme;
use crate::themes::Theme;
use solgame_core::{scoring::Mode as ScoringMode, DrawProfile};

impl Appearance {
    pub(super) fn parse(input: &str) -> Self {
        let mut result = Self::default();
        for line in input.lines() {
            match line {
                "style=Classic" => result.style = Style::Classic,
                // Dark was a style of its own before every style had a dark version.
                "style=Dark" | "mode=Dark" => result.mode = Mode::Dark,
                "mode=Light" => result.mode = Mode::Light,
                "draw=3" => result.draw = DrawProfile::Three,
                line if line.starts_with("face=") => {
                    if let Some(theme) = FaceTheme::from_key(&line[5..]) {
                        result.face = theme;
                    }
                }
                line if line.starts_with("table=") => {
                    if let Some(theme) = TableTheme::from_key(&line[6..]) {
                        result.table = theme;
                    }
                }
                line if line.starts_with("back=") => {
                    if let Some(theme) = BackTheme::from_key(&line[5..]) {
                        result.back = theme;
                    }
                }
                line if line.starts_with("picture-fit=") => {
                    if let Some(fit) = Fit::from_key(&line[12..]) {
                        result.picture.fit = fit;
                    }
                }
                line if line.starts_with("picture-shade=") => {
                    let shade = line[14..].parse().ok();
                    if let Some(shade) = shade.filter(|shade| SHADES.contains(shade)) {
                        result.picture.shade = shade;
                    }
                }
                line if line.starts_with("theme-") => {
                    let own = line[6..].split_once('=').and_then(|(place, theme)| {
                        let place = place.parse::<usize>().ok()?.checked_sub(1)?;
                        Some((result.own.get_mut(place)?, Theme::parse(theme)?))
                    });
                    if let Some((place, theme)) = own {
                        *place = Some(theme);
                    }
                }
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
                _ => {}
            }
        }
        result
    }

    pub(super) fn encode(self) -> String {
        let (table, face, back) = (self.table.key(), self.face.key(), self.back.key());
        let motion = if self.reduced_motion {
            "reduced"
        } else {
            "full"
        };
        let on = |v: bool| if v { "on" } else { "off" };
        let mut text = format!(
            "table={table}\nface={face}\nback={back}\nmotion={motion}\nauto-move={}\nforced-reveals={}\nright-foundation={}\ndouble-foundation={}\ndouble-tableau={}\nright-tableau={}\ndrop-hints={}\nconfirm-abandon={}\ntimer={}\nstuck={}\nklondike-score={}\nstyle={}\nmode={}\ndraw={}\nsuits={}\ninput={}\nsingle={}\n",
            on(self.auto_move),on(self.forced_reveals),
            self.right_foundation.map(on).unwrap_or("native"),self.double_foundation.map(on).unwrap_or("native"),on(self.double_tableau),on(self.right_tableau),on(self.drop_hints),
            on(self.confirm_abandon),on(self.show_timer),on(self.show_stuck),match self.scoring { ScoringMode::None => "none", ScoringMode::Standard => "standard", ScoringMode::Vegas => "vegas" },self.style.name(),self.mode.name(),if self.draw==DrawProfile::Three{3}else{1},if self.four_colour{"four-colour"}else{"two-colour"},match self.input{InputStyle::Click=>"click",InputStyle::Both=>"both",InputStyle::Drag=>"drag"},on(self.single)
        );
        text += &format!("warn-lost={}\n", on(self.warn_lost));
        let Showing { fit, shade } = self.picture;
        text += &format!("picture-fit={}\npicture-shade={shade}\n", fit.key());
        for (place, theme) in self.own.iter().enumerate() {
            if let Some(theme) = theme {
                text += &format!("theme-{}={}\n", place + 1, theme.encode());
            }
        }
        text
    }
}

/// Whether the file still holds the retired 'Contrast' window style.
pub(super) fn uses_legacy_contrast(input: &str) -> bool {
    input.lines().any(|line| line.trim() == "style=Contrast")
}
