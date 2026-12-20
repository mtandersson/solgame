//! The game library draws its own layout diagrams from the rules registry.
//! They illustrate zones, not particular shuffled deals.
use super::{Catalog, Variant, VARIANTS};
use crate::art::{plate, rgb, strong, text_width, words};
use crate::palette::palette;
use macroquad::prelude::*;
use solgame_core::engine::{registry::Family, GameSpec, Layout, ZoneRole};
thread_local! {static COMPACT:std::cell::Cell<bool>=const { std::cell::Cell::new(false) };}
pub(super) fn sync_size(width: f32, height: f32) -> bool {
    let compact = width < 820. || height < 540.;
    COMPACT.with(|setting| setting.replace(compact) != compact)
}
pub(super) fn compact() -> bool {
    COMPACT.with(|setting| setting.get())
}
pub(super) fn control(r: Rect) -> Rect {
    if !compact() {
        return r;
    }
    if r == FILTER {
        Rect::new(25., 57., 430., 48.)
    } else if r == SORT {
        Rect::new(466., 57., 235., 48.)
    } else if r == SURPRISE {
        Rect::new(712., 57., 261., 48.)
    } else if r == GALLERY {
        Rect::new(25., 216., 948., 196.)
    } else if r == PREV {
        Rect::new(700., 421., 131., 47.)
    } else if r == NEXT {
        Rect::new(842., 421., 131., 47.)
    } else if r == STAR {
        Rect::new(485., 619., 136., 50.)
    } else if r == RULES_BUTTON {
        Rect::new(630., 619., 128., 50.)
    } else if r == START {
        Rect::new(767., 619., 206., 50.)
    } else if r == BACK {
        Rect::new(25., 619., 172., 50.)
    } else {
        r
    }
}
pub(super) fn columns() -> usize {
    COMPACT.with(|setting| if setting.get() { 2 } else { 3 })
}
pub(super) fn capacity() -> usize {
    if compact() {
        4
    } else {
        9
    }
}
pub(super) const PREV: Rect = Rect::new(575., 525., 70., 24.);
pub(super) const NEXT: Rect = Rect::new(652., 525., 74., 24.);
pub(super) const FILTER: Rect = Rect::new(209., 109., 325., 35.);
pub(super) const SORT: Rect = Rect::new(542., 109., 186., 35.);
pub(super) const SURPRISE: Rect = Rect::new(748., 109., 200., 35.);
pub(super) const GALLERY: Rect = Rect::new(209., 167., 520., 352.);
pub(super) const BACK: Rect = Rect::new(50., 584., 132., 36.);
pub(super) const RULES_BUTTON: Rect = Rect::new(748., 477., 200., 35.);
pub(super) const STAR: Rect = Rect::new(748., 431., 200., 35.);
pub(super) const START: Rect = Rect::new(747., 578., 201., 44.);
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Focus {
    Search,
    Rail,
    Gallery,
}
impl Focus {
    pub(super) const fn next(self, back: bool) -> Self {
        match (self, back) {
            (Self::Search, false) | (Self::Gallery, true) => Self::Rail,
            (Self::Rail, false) | (Self::Search, true) => Self::Gallery,
            _ => Self::Search,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sort {
    Catalog,
    Name,
    Family,
    Recent,
    Played,
}
impl Sort {
    pub(super) fn next(self) -> Self {
        match self {
            Self::Catalog => Self::Name,
            Self::Name => Self::Family,
            Self::Family => Self::Recent,
            Self::Recent => Self::Played,
            Self::Played => Self::Catalog,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Catalog => "Catalog order",
            Self::Name => "Name",
            Self::Family => "Family",
            Self::Recent => "Recent",
            Self::Played => "Most played",
        }
    }
}
pub(super) fn family_name(f: Family) -> &'static str {
    match f {
        Family::FreeCell => "FreeCell",
        Family::Golf => "Golf",
        Family::Klondike => "Klondike",
        Family::Pyramid => "Pyramid",
        Family::Spider => "Spider",
        Family::Other => "Other",
    }
}
pub(super) fn families() -> Vec<Family> {
    let mut list = Vec::new();
    for &v in VARIANTS.iter() {
        let f = v.metadata().family;
        if !list.contains(&f) {
            list.push(f)
        }
    }
    list.sort_by_key(|f| family_name(*f));
    list
}
pub(super) fn match_indices<'a>(
    entries: impl Iterator<Item = (usize, &'a str, bool)>,
    query: &str,
) -> Vec<usize> {
    let tokens: Vec<_> = query.split_whitespace().collect();
    entries
        .filter_map(|(id, name, enabled)| {
            if !enabled {
                return None;
            }
            if tokens.is_empty() {
                return Some(id);
            }
            let name = name.to_ascii_lowercase().replace(['’', '\''], "");
            tokens.iter().all(|word| name.contains(word)).then_some(id)
        })
        .collect()
}
pub(super) fn row(index: usize) -> Rect {
    {
        if compact() {
            return Rect::new(
                25. + (index % 2) as f32 * 478.,
                216. + (index / 2) as f32 * 100.,
                470.,
                94.,
            );
        }
        let cols = columns();
        let pitch = (GALLERY.w + 5.) / cols as f32;
        Rect::new(
            GALLERY.x + (index % cols) as f32 * pitch,
            GALLERY.y + (index / cols) as f32 * 119.,
            pitch - 6.,
            113.,
        )
    }
}
pub(super) fn rail(i: usize) -> Rect {
    if compact() {
        return Rect::new(
            25. + (i % 4) as f32 * 239.,
            113. + (i / 4) as f32 * 50.,
            231.,
            45.,
        );
    }
    Rect::new(50., 168. + i as f32 * 35., 141., 30.)
}
fn label(t: &str, x: f32, y: f32, size: f32, max: f32, ink: u32) {
    if text_width(t, size) <= max {
        words(t, x, y, size, rgb(ink));
        return;
    }
    let end = t
        .char_indices()
        .map(|(i, _)| i)
        .take_while(|i| text_width(&t[..*i], size) + text_width("…", size) <= max)
        .last()
        .unwrap_or(0);
    words(&format!("{}…", &t[..end]), x, y, size, rgb(ink));
}
fn button(r: Rect, t: &str, active: bool, focused: bool) {
    plate(
        r,
        5.,
        rgb(if active {
            palette().button
        } else {
            palette().bar
        }),
    );
    if focused {
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2., rgb(palette().accent));
    }
    label(
        t,
        r.x + 10.,
        r.center().y + if compact() { 8. } else { 5. },
        if compact() { 24. } else { 15. },
        r.w - 20.,
        if active { 0xffffff } else { palette().ink },
    );
}
fn category(c: &Catalog, i: usize) -> (&'static str, usize) {
    match i {
        0 => ("All games", VARIANTS.len()),
        1 => ("Favorites", c.favorites.iter().filter(|v| **v).count()),
        2 => ("Recent", c.recent.len()),
        _ => {
            let family = c.families[i - 3];
            (
                family_name(family),
                VARIANTS
                    .iter()
                    .filter(|v| v.metadata().family == family)
                    .count(),
            )
        }
    }
}
fn zone_rects(spec: &GameSpec, rect: Rect) -> impl Iterator<Item = (ZoneRole, Layout, Rect)> + '_ {
    let nx = spec
        .zones
        .iter()
        .map(|z| u16::from(z.grid.0) + 1)
        .max()
        .unwrap_or(1) as f32;
    let ny = spec
        .zones
        .iter()
        .map(|z| u16::from(z.grid.1) + 1)
        .max()
        .unwrap_or(1) as f32;
    let step = ((rect.w - 8.) / (nx + 0.25))
        .min((rect.h - 8.) / (ny + 0.45))
        .min(16.);
    let ox = rect.center().x - nx * step * 0.5;
    let oy = rect.center().y - (ny + 0.3) * step * 0.5;
    spec.zones.iter().map(move |z| {
        (
            z.role,
            z.layout,
            Rect::new(
                ox + f32::from(z.grid.0) * step,
                oy + f32::from(z.grid.1) * step,
                step * 0.77,
                step * 0.96,
            ),
        )
    })
}
fn diagram(v: Variant, r: Rect) {
    plate(r, 4., rgb(0x275947));
    for (role, layout, z) in zone_rects(v.spec(), r) {
        let ink = match role {
            ZoneRole::Stock => 0xba6c51,
            ZoneRole::Cell | ZoneRole::Foundation | ZoneRole::Discard => 0x77a38a,
            _ => 0xf4ead5,
        };
        let count = if matches!(layout, Layout::FanDown | Layout::FanRight) {
            3
        } else {
            1
        };
        for i in 0..count {
            let d = i as f32 * z.w * 0.14;
            let x = z.x + if layout == Layout::FanRight { d } else { 0. };
            let y = z.y + if layout == Layout::FanDown { d } else { 0. };
            draw_rectangle(x, y, z.w, z.h, rgb(ink));
            draw_rectangle_lines(x, y, z.w, z.h, 0.65, rgb(0x365745));
        }
    }
}
fn detail(c: &Catalog) {
    let x = 748.;
    let w = 200.;
    if c.matches.is_empty() {
        words("No selection", x, 203., 17., rgb(palette().muted));
        return;
    }
    let v = VARIANTS[c.selected];
    let m = v.metadata();
    label(v.title(), x, 197., 19., w, palette().ink);
    diagram(v, Rect::new(x, 210., w, 84.));
    let decks = v.spec().decks;
    label(
        &format!(
            "{} · {} deck{}",
            family_name(m.family),
            decks,
            if decks == 1 { "" } else { "s" }
        ),
        x,
        317.,
        15.,
        w,
        palette().ink,
    );
    label(
        &format!("Difficulty: {:?}", m.difficulty),
        x,
        339.,
        15.,
        w,
        palette().ink,
    );
    let stats = c
        .stats
        .as_ref()
        .and_then(|s| s.as_ref().ok())
        .map(|s| s.for_variant(v.history_variant()));
    label(
        &stats.map_or_else(
            || "Record unavailable".into(),
            |s| format!("{} played · {} won", s.played(), s.wins),
        ),
        x,
        361.,
        15.,
        w,
        palette().muted,
    );
    let mut line = String::new();
    let mut y = 385.;
    for word in v.details().split_whitespace() {
        let next = if line.is_empty() {
            word.into()
        } else {
            format!("{line} {word}")
        };
        if text_width(&next, 14.) > w && !line.is_empty() {
            words(&line, x, y, 14., rgb(palette().muted));
            line = word.into();
            y += 16.;
        } else {
            line = next
        }
        if y >= 417. {
            break;
        }
    }
    label(&line, x, y, 14., w, palette().muted);
    button(
        STAR,
        if c.favorites[c.selected] {
            "★  Favorite (F1)"
        } else {
            "☆  Add favorite (F1)"
        },
        c.favorites[c.selected],
        false,
    );
    button(RULES_BUTTON, "Read rules (F2)", false, false);
}
fn compact_draw(c: &Catalog) {
    plate(Rect::new(10., 4., 980., 676.), 10., rgb(palette().surface));
    strong("Game library", 25., 41., 35., rgb(palette().ink));
    button(
        control(FILTER),
        if c.query.is_empty() {
            "Search (F3)"
        } else {
            &c.query
        },
        false,
        c.focus == Focus::Search,
    );
    button(control(SORT), c.sort.label(), false, false);
    button(control(SURPRISE), "Surprise (F6)", false, false);
    for i in 0..3 + c.families.len() {
        let (name, n) = category(c, i);
        button(
            rail(i),
            &format!("{name} · {n}"),
            c.active(i),
            c.focus == Focus::Rail && c.rail_index == i,
        );
    }
    for (i, &id) in c.visible() {
        let r = row(i);
        let v = VARIANTS[id];
        let sel = id == c.selected;
        plate(
            r,
            5.,
            rgb(if sel {
                palette().selected
            } else {
                palette().bar
            }),
        );
        if sel {
            draw_rectangle_lines(
                r.x + 1.,
                r.y + 1.,
                r.w - 2.,
                r.h - 2.,
                3.,
                rgb(palette().accent),
            );
        }
        diagram(v, Rect::new(r.x + 6., r.y + 5., 105., r.h - 10.));
        label(
            &format!("{}{}", if c.saved[id] { "Saved · " } else { "" }, v.title()),
            r.x + 122.,
            r.y + 40.,
            26.,
            r.w - 130.,
            palette().ink,
        );
        label(
            family_name(v.metadata().family),
            r.x + 122.,
            r.y + 71.,
            23.,
            r.w - 130.,
            palette().muted,
        );
    }
    let n = c.matches.len();
    let range = if n == 0 {
        "No matching games".into()
    } else {
        format!(
            "{}–{} of {n}",
            c.first_visible + 1,
            (c.first_visible + capacity()).min(n)
        )
    };
    label(&range, 25., 453., 24., 660., palette().ink);
    button(control(PREV), "Prev", false, false);
    button(control(NEXT), "Next", false, false);
    if n > 0 {
        let v = VARIANTS[c.selected];
        let m = v.metadata();
        label(v.title(), 25., 506., 30., 940., palette().ink);
        let stats = c
            .stats
            .as_ref()
            .and_then(|s| s.as_ref().ok())
            .map(|s| s.for_variant(v.history_variant()));
        label(
            &format!(
                "{} · {:?} · {} deck(s) · {}",
                family_name(m.family),
                m.difficulty,
                v.spec().decks,
                stats.map_or_else(
                    || "Record unavailable".into(),
                    |s| format!("{} played · {} won", s.played(), s.wins)
                )
            ),
            25.,
            544.,
            24.,
            940.,
            palette().muted,
        );
        button(
            control(STAR),
            if c.favorites[c.selected] {
                "★ Saved"
            } else {
                "Favorite"
            },
            c.favorites[c.selected],
            false,
        );
        button(control(RULES_BUTTON), "Rules", false, false);
    }
    let hint = c.surprise.map(|s| s.message()).unwrap_or(if c.armed {
        c.switch_hint()
    } else if c.save_failed {
        "Favorites could not be saved."
    } else {
        "Tab: focus   Arrows: browse   Enter: play   Esc: close"
    });
    label(hint, 25., 594., 24., 945., palette().ink);
    button(control(BACK), "Back", false, false);
    button(
        control(START),
        if c.armed { "Confirm" } else { "Start deal" },
        n > 0,
        false,
    );
}
pub(super) fn draw(c: &Catalog) {
    let view = crate::viewport::visible();
    draw_rectangle(
        view.x,
        view.y,
        view.w,
        view.h,
        Color::new(0.03, 0.06, 0.05, 0.76),
    );
    if compact() {
        compact_draw(c);
        return;
    }
    plate(Rect::new(29., 50., 942., 587.), 12., rgb(palette().surface));
    strong("Game library", 50., 91., 29., rgb(palette().ink));
    label(
        &format!("Current: {}", c.current.title()),
        305.,
        89.,
        16.,
        610.,
        palette().muted,
    );
    draw_line(50., 153., 949., 153., 1., rgb(palette().border));
    strong("Browse", 50., 137., 17., rgb(palette().ink));
    button(
        FILTER,
        if c.query.is_empty() {
            "Search games (F3)"
        } else {
            &c.query
        },
        false,
        c.focus == Focus::Search,
    );
    button(
        SORT,
        &format!("Sort: {} (F7)", c.sort.label()),
        false,
        false,
    );
    button(SURPRISE, "Surprise: unwon (F6)", false, false);
    for i in 0..3 + c.families.len() {
        let (name, count) = category(c, i);
        button(
            rail(i),
            &format!("{name}    {count}"),
            c.active(i),
            c.focus == Focus::Rail && c.rail_index == i,
        )
    }
    for (i, &id) in c.visible() {
        let v = VARIANTS[id];
        let r = row(i);
        let sel = id == c.selected;
        plate(
            r,
            6.,
            rgb(if sel {
                palette().selected
            } else {
                palette().bar
            }),
        );
        if sel {
            draw_rectangle_lines(
                r.x + 1.,
                r.y + 1.,
                r.w - 2.,
                r.h - 2.,
                if c.focus == Focus::Gallery { 3. } else { 2. },
                rgb(palette().accent),
            );
        }
        diagram(v, Rect::new(r.x + 6., r.y + 5., r.w - 12., r.h - 38.));
        label(
            &format!("{}{}", if c.saved[id] { "Saved · " } else { "" }, v.title()),
            r.x + 9.,
            r.bottom() - 10.,
            16.,
            r.w - 18.,
            palette().ink,
        );
        if c.favorites[id] {
            words("★", r.right() - 19., r.y + 20., 15., rgb(palette().accent));
        }
    }
    if c.matches.is_empty() {
        words(
            "No matching games",
            GALLERY.x + 8.,
            GALLERY.y + 50.,
            21.,
            rgb(palette().ink),
        );
        words(
            "Try another search or collection.",
            GALLERY.x + 8.,
            GALLERY.y + 78.,
            16.,
            rgb(palette().muted),
        );
    }
    detail(c);
    let n = c.matches.len();
    let range = if n == 0 {
        "0 games".into()
    } else {
        format!(
            "{}–{} of {} games",
            c.first_visible + 1,
            (c.first_visible + capacity()).min(n),
            n
        )
    };
    label(&range, GALLERY.x, 542., 14., 350., palette().muted);
    button(PREV, "◀ Prev", false, false);
    button(NEXT, "Next ▶", false, false);
    draw_line(50., 554., 949., 554., 1., rgb(palette().border));
    let msg = if let Some(s) = c.surprise {
        s.message()
    } else if c.armed {
        c.switch_hint()
    } else if c.save_failed {
        "Favorites changed for now but could not be saved."
    } else {
        "Tab: change area    Arrows: browse    Enter: play    Esc: close"
    };
    label(msg, 50., 575., 15., 682., palette().ink);
    button(
        BACK,
        if c.opening { "Back" } else { "Keep playing" },
        false,
        false,
    );
    button(
        START,
        if c.armed { "Confirm" } else { "Open game" },
        !c.matches.is_empty(),
        false,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_zones_fit_within_each_thumbnail() {
        for &v in VARIANTS.iter() {
            let r = Rect::new(10., 10., 112., 62.);
            let zones: Vec<_> = zone_rects(v.spec(), r).collect();
            assert_eq!(zones.len(), v.spec().zones.len());
            assert!(!zones.is_empty());
            for (_, _, z) in zones {
                assert!(r.contains(z.point()));
                assert!(z.right() <= r.right() && z.bottom() <= r.bottom());
            }
        }
        for i in 0..capacity() {
            for j in i + 1..capacity() {
                assert!(!row(i).overlaps(&row(j)));
            }
        }
    }
    #[test]
    fn large_library_search_respects_filter_and_all_terms() {
        let names: Vec<_> = (0..1000)
            .map(|i| format!("Game group {}: {i}", i % 8))
            .collect();
        let found = match_indices(
            names
                .iter()
                .enumerate()
                .map(|(i, n)| (i, n.as_str(), i % 8 == 6)),
            "group game",
        );
        assert_eq!(found.len(), 125);
        assert!(found.iter().all(|i| i % 8 == 6));
    }
}
