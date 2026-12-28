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
    pub(super) fn parse_visual(&mut self, line: &str) {
        match line {
            "style=Classic" => self.visual.style = Style::Classic,
            // Dark was a style of its own before every style had a dark version.
            "style=Dark" | "mode=Dark" => self.visual.mode = Mode::Dark,
            "mode=Light" => self.visual.mode = Mode::Light,
            line if line.starts_with("face=") => {
                if let Some(theme) = FaceTheme::from_key(&line[5..]) {
                    self.visual.face = theme;
                }
            }
            line if line.starts_with("table=") => {
                if let Some(theme) = TableTheme::from_key(&line[6..]) {
                    self.visual.table = theme;
                }
            }
            line if line.starts_with("back=") => {
                if let Some(theme) = BackTheme::from_key(&line[5..]) {
                    self.visual.back = theme;
                }
            }
            line if line.starts_with("picture-fit=") => {
                if let Some(fit) = Fit::from_key(&line[12..]) {
                    self.visual.picture.fit = fit;
                }
            }
            line if line.starts_with("picture-shade=") => {
                let shade = line[14..].parse().ok();
                if let Some(shade) = shade.filter(|shade| SHADES.contains(shade)) {
                    self.visual.picture.shade = shade;
                }
            }
            line if line.starts_with("theme-") => {
                let own = line[6..].split_once('=').and_then(|(place, theme)| {
                    let place = place.parse::<usize>().ok()?.checked_sub(1)?;
                    Some((self.visual.own.get_mut(place)?, Theme::parse(theme)?))
                });
                if let Some((place, theme)) = own {
                    *place = Some(theme);
                }
            }
            _ => {}
        }
    }

    pub(super) fn encode(self) -> String {
        let (table, face, back) = (
            self.visual.table.key(),
            self.visual.face.key(),
            self.visual.back.key(),
        );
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
            on(self.confirm_abandon),on(self.show_timer),on(self.show_stuck),match self.scoring { ScoringMode::None => "none", ScoringMode::Standard => "standard", ScoringMode::Vegas => "vegas" },self.visual.style.name(),self.visual.mode.name(),if self.draw==DrawProfile::Three{3}else{1},if self.four_colour{"four-colour"}else{"two-colour"},match self.input{InputStyle::Click=>"click",InputStyle::Both=>"both",InputStyle::Drag=>"drag"},on(self.single)
        );
        text += &format!("warn-lost={}\n", on(self.warn_lost));
        let Showing { fit, shade } = self.visual.picture;
        text += &format!("picture-fit={}\npicture-shade={shade}\n", fit.key());
        for (place, theme) in self.visual.own.iter().enumerate() {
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
