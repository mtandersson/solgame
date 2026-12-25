//! Looks that go together: a table, card faces, a card back and a window style
//! chosen in one go. Light or dark stays the player's own choice, because every
//! table and window style has both versions.
use crate::{
    appearance::Appearance,
    art::{BackTheme, FaceTheme},
    palette::Style,
    table_theme::TableTheme,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub table: TableTheme,
    pub face: FaceTheme,
    pub back: BackTheme,
    pub style: Style,
}

/// How many looks of their own the player can keep.
pub const OWN: usize = 4;
pub type Own = [Option<Theme>; OWN];

const fn theme(table: TableTheme, face: FaceTheme, back: BackTheme, style: Style) -> Theme {
    Theme {
        table,
        face,
        back,
        style,
    }
}

/// None uses Woodcut: its corner numbers are small on a full board.
pub const READY: [(&str, Theme); 18] = {
    use BackTheme as Back;
    use FaceTheme as Face;
    use Style::{Classic, Modern};
    use TableTheme as Table;
    [
        (
            "Solgame",
            theme(Table::Felt, Face::Classic, Back::Lattice, Modern),
        ),
        (
            "Card room",
            theme(
                Table::ClassicGreen,
                Face::Traditional,
                Back::RedDiagonal,
                Classic,
            ),
        ),
        (
            "Library",
            theme(Table::Walnut, Face::Ornamental, Back::Compass, Classic),
        ),
        (
            "Stargazer",
            theme(Table::Midnight, Face::LargeIndex, Back::NightSky, Modern),
        ),
        (
            "Ballroom",
            theme(Table::Burgundy, Face::Traditional, Back::Argyle, Modern),
        ),
        (
            "Harbour",
            theme(Table::Harbour, Face::Classic, Back::Waves, Modern),
        ),
        (
            "Beehive",
            theme(Table::Slate, Face::Illustrated, Back::Honeycomb, Modern),
        ),
        (
            "Arcade",
            theme(Table::Slate, Face::RetroPixel, Back::Chevron, Classic),
        ),
        (
            "Spring",
            theme(Table::Meadow, Face::Illustrated, Back::Blossom, Modern),
        ),
        (
            "Summer",
            theme(Table::Harbour, Face::Cartoon, Back::Sunburst, Modern),
        ),
        (
            "Autumn",
            theme(Table::Autumn, Face::Cartoon, Back::Leaves, Modern),
        ),
        (
            "Winter",
            theme(Table::Winter, Face::Ornamental, Back::Snowflakes, Modern),
        ),
        (
            "Regatta",
            theme(Table::Harbour, Face::English, Back::RoyalBlue, Classic),
        ),
        (
            "Garnet",
            theme(Table::ClassicGreen, Face::English, Back::RoyalRed, Classic),
        ),
        (
            "Amethyst",
            theme(Table::Midnight, Face::English, Back::RoyalPurple, Classic),
        ),
        (
            "Gilded",
            theme(Table::Walnut, Face::English, Back::RoyalGold, Classic),
        ),
        (
            "Cobalt",
            theme(Table::Slate, Face::English, Back::BlueFrame, Classic),
        ),
        (
            "Quartet",
            theme(Table::Felt, Face::English, Back::FourSuits, Classic),
        ),
    ]
};

impl Theme {
    pub fn of(look: &Appearance) -> Self {
        theme(look.table, look.face, look.back, look.style)
    }

    pub fn apply(self, look: &mut Appearance) {
        look.table = self.table;
        look.face = self.face;
        look.back = self.back;
        look.style = self.style;
    }

    pub fn encode(self) -> String {
        format!(
            "{},{},{},{}",
            self.table.key(),
            self.face.key(),
            self.back.key(),
            self.style.name()
        )
    }

    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split(',');
        let theme = Self {
            table: TableTheme::from_key(parts.next()?)?,
            face: FaceTheme::from_key(parts.next()?)?,
            back: BackTheme::from_key(parts.next()?)?,
            style: Style::from_name(parts.next()?)?,
        };
        parts.next().is_none().then_some(theme)
    }
}

pub fn own_name(slot: usize) -> String {
    format!("My theme {}", slot + 1)
}

/// Where the current look stands in the list of ready themes and the player's own.
pub fn position(look: &Appearance) -> Option<usize> {
    let now = Theme::of(look);
    READY
        .iter()
        .map(|&(_, theme)| Some(theme))
        .chain(look.own)
        .position(|theme| theme == Some(now))
}

/// The name of the theme at `position`, which may be an empty place.
pub fn name(position: usize) -> String {
    READY.get(position).map_or_else(
        || own_name(position - READY.len()),
        |(name, _)| (*name).to_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_themes_are_different_and_use_every_new_table_and_back() {
        for (i, (name, theme)) in READY.iter().enumerate() {
            assert_eq!(Theme::parse(&theme.encode()), Some(*theme));
            for (other, twin) in &READY[..i] {
                assert!(name != other && theme != twin, "{name} and {other}");
            }
        }
        // The crown of Palace is only a choice of its own.
        for back in BackTheme::ALL[6..]
            .iter()
            .filter(|b| **b != BackTheme::Crown)
        {
            assert!(READY.iter().any(|(_, theme)| theme.back == *back));
        }
        for table in TableTheme::ALL {
            assert!(READY.iter().any(|(_, theme)| theme.table == table));
        }
        assert_eq!(position(&Appearance::default()), Some(0));
    }

    #[test]
    fn a_theme_changes_the_look_and_nothing_else() {
        let before = Appearance {
            auto_move: true,
            four_colour: true,
            ..Appearance::default()
        };
        let mut look = before;
        READY[11].1.apply(&mut look);
        assert_eq!(position(&look), Some(11));
        Theme::of(&before).apply(&mut look);
        assert_eq!(look, before);
    }

    #[test]
    fn damaged_themes_are_left_out() {
        for text in [
            "",
            "felt",
            "felt,classic,lattice",
            "felt,classic,none,Modern",
        ] {
            assert_eq!(Theme::parse(text), None);
        }
        assert_eq!(Theme::parse("felt,classic,lattice,Modern,more"), None);
    }
}
