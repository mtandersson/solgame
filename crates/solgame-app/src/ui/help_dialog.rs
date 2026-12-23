//! The Help panel with its Rules and Shortcuts tabs, and the rules preview that
//! the game library shows in the same frame.

use crate::appearance_panel::{self, Panel};
use crate::art::{self, frame, rgb, words};
use crate::palette::palette;
use crate::rules_help::{self, RulesScroll, Tab};
use crate::variant::Variant as CatalogVariant;
use crate::{dialog_style, shortcut_button, viewport};
use macroquad::prelude::*;
use solgame_core::scoring::Mode as ScoringMode;

pub(crate) const HELP_BODY: Rect = Rect::new(102., 114., 796., 468.);
pub(crate) const HELP_CLOSE: Rect = Rect::new(798., 596., 100., 35.);
pub(crate) const HELP_RULES: Rect = Rect::new(660., 58., 102., 37.);
pub(crate) const HELP_SHORTCUTS: Rect = Rect::new(774., 58., 124., 37.);
pub(crate) const PICKER_RULES_CLOSE: Rect = Rect::new(738., 596., 160., 35.);

pub(crate) fn help_panel_route(
    panel: Option<Panel>,
    help: bool,
    appearance: bool,
    escape: bool,
    eligible: bool,
    question: bool,
) -> (Option<Panel>, Option<Tab>) {
    let shortcuts = question && eligible && !escape && !help && panel != Some(Panel::Appearance);
    let next = appearance_panel::route(
        panel,
        help || (shortcuts && panel.is_none()),
        appearance,
        escape,
        eligible,
    );
    (next, shortcuts.then_some(Tab::Shortcuts))
}

pub(crate) fn help_clock_transition(current: Option<Panel>, next: Option<Panel>) -> Option<bool> {
    let was_help = current == Some(Panel::Help);
    let show_help = next == Some(Panel::Help);
    (was_help != show_help).then_some(show_help)
}

pub(crate) fn active_rules(
    variant: CatalogVariant,
    mode: ScoringMode,
) -> solgame_core::engine::registry::RuleText {
    let mut rules = variant.metadata().rules;
    if mode == ScoringMode::Vegas {
        let stock = match variant {
            CatalogVariant::DRAW_ONE => Some("Turn one card at a time. Vegas allows one pass through the stock, with no recycling."),
            CatalogVariant::DRAW_THREE => Some("Turn up to three cards at a time. Vegas allows three passes through the stock, including the first pass."),
            _ => None,
        };
        if let Some(stock) = stock {
            rules.stock = stock;
            rules.tip = "Vegas uses simulated points. Each deal starts at −52; each card in a foundation earns 5 points.";
        }
    }
    rules
}

/// How this deal is scored, for the rules help.
pub(crate) fn score_rule(variant: CatalogVariant, mode: ScoringMode) -> &'static str {
    let classic = matches!(
        variant,
        CatalogVariant::DRAW_ONE | CatalogVariant::DRAW_THREE
    );
    match mode {
        ScoringMode::Standard if classic => {
            "Each card to a foundation earns 10 points, each card from the waste to a column 5 and each revealed card 5. Taking a card back from a foundation costs 15, every ten seconds cost 2 and extra passes through the stock cost points too."
        }
        ScoringMode::Vegas if classic => {
            "Vegas money has its own running total. It is not part of the high scores or the overall score."
        }
        _ => {
            let spec = variant.spec_game().entry().spec();
            solgame_core::scoring::Natural::of(spec).describe(spec)
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct HelpFrame(pub(crate) viewport::ModalFrame);

impl HelpFrame {
    pub(crate) fn new(client: Vec2) -> Self {
        Self(viewport::ModalFrame::new(client, vec2(860., 613.), 440.))
    }

    // Keep the existing logical content origin; hand input and painting the
    // exact same positions, independent of the board and library cameras.
    pub(crate) fn pointer(self, cursor: Vec2) -> Vec2 {
        self.0.pointer(cursor) + vec2(70., 36.)
    }

    pub(crate) fn body(self) -> Rect {
        Rect {
            h: HELP_BODY.h + self.height_delta(),
            ..HELP_BODY
        }
    }

    pub(crate) fn close(self, picker: bool) -> Rect {
        let button = if picker {
            PICKER_RULES_CLOSE
        } else {
            HELP_CLOSE
        };
        Rect {
            y: button.y + self.height_delta(),
            ..button
        }
    }

    fn wikipedia(self, picker: bool) -> Rect {
        let close = self.close(picker);
        Rect::new(close.x - 144., close.y, 132., close.h)
    }

    pub(crate) fn wikipedia_input(
        self,
        scroll: &mut RulesScroll,
        variant: CatalogVariant,
        cursor: Vec2,
        pressed: bool,
        picker: bool,
    ) {
        if crate::shortcut(
            is_key_pressed(KeyCode::W),
            pressed,
            self.pointer(cursor),
            self.wikipedia(picker),
        ) {
            if let Some(page) = crate::wikipedia::article(variant.favorite_key()) {
                // A late failure from an earlier attempt belongs to its own dialog.
                scroll.wikipedia_failed = Default::default();
                solgame_app::platform::open_wikipedia(page, scroll.wikipedia_failed.clone());
            }
        }
    }

    pub(crate) fn height_delta(self) -> f32 {
        self.0.size.y - 613.
    }

    pub(crate) fn clicked_close(self, cursor: Vec2, pressed: bool, picker: bool) -> bool {
        pressed && self.close(picker).contains(self.pointer(cursor))
    }
}

/// The open Help panel: its tab and where each tab is scrolled to.
#[derive(Default)]
pub(crate) struct HelpOverlay {
    tab: Tab,
    rules: RulesScroll,
    shortcuts: RulesScroll,
}

impl HelpOverlay {
    /// Start on the Rules tab, both tabs scrolled to the top.
    pub(crate) fn reset(&mut self, variant: CatalogVariant) {
        *self = Self {
            rules: RulesScroll::for_help(variant),
            ..Self::default()
        };
    }

    pub(crate) fn show(&mut self, tab: Tab) {
        self.tab = tab;
    }

    /// One frame of input while Help was open already.
    pub(crate) fn input(
        &mut self,
        variant: CatalogVariant,
        mode: ScoringMode,
        frame: HelpFrame,
        cursor: Vec2,
        pressed: bool,
    ) {
        let mouse = frame.pointer(cursor);
        let clicked = if pressed && HELP_RULES.contains(mouse) {
            Some(Tab::Rules)
        } else if pressed && HELP_SHORTCUTS.contains(mouse) {
            Some(Tab::Shortcuts)
        } else {
            None
        };
        self.tab.switch(is_key_pressed(KeyCode::Tab), clicked);
        if self.tab == Tab::Rules {
            frame.wikipedia_input(&mut self.rules, variant, cursor, pressed, false);
            self.rules.input(
                active_rules(variant, mode),
                score_rule(variant, mode),
                frame.body(),
            );
        } else {
            self.shortcuts.input_shortcuts(
                variant.common_shortcuts().len() + variant.specific().len(),
                frame.body(),
            );
        }
    }

    pub(crate) fn draw(
        &self,
        variant: CatalogVariant,
        mode: ScoringMode,
        cursor: Vec2,
        frame: HelpFrame,
    ) {
        render_rules_dialog(
            variant,
            mode,
            Some(self.tab),
            &self.rules,
            &self.shortcuts,
            cursor,
            frame,
        );
    }
}

pub(crate) fn render_rules_dialog(
    variant: CatalogVariant,
    mode: ScoringMode,
    help_tab: Option<Tab>,
    scroll: &RulesScroll,
    shortcuts: &RulesScroll,
    cursor: Vec2,
    projection: HelpFrame,
) {
    let mouse = projection.pointer(cursor);
    let body = projection.body();
    let origin = vec2(70., 36.);
    let mut camera = projection.0.camera();
    camera.target += origin;
    let bounds = Rect {
        x: projection.0.bounds().x + origin.x,
        y: projection.0.bounds().y + origin.y,
        ..projection.0.bounds()
    };
    push_camera_state();
    set_camera(&camera);
    draw_rectangle(bounds.x, bounds.y, bounds.w, bounds.h, dialog_style::SCRIM);
    dialog_style::panel(Rect::new(
        70.,
        36.,
        projection.0.size.x,
        projection.0.size.y,
    ));
    let (heading, title_x) = if help_tab.is_some() {
        ("Help", 184.)
    } else {
        ("Rules", 196.)
    };
    words(heading, 102., 86., 27., rgb(palette().muted));
    let title = variant.title();
    let size = (28. * (636. - title_x) / art::text_width(title, 28.))
        .min(28.)
        .floor();
    words(title, title_x, 86., size, rgb(palette().ink));
    if let Some(tab) = help_tab {
        for (candidate, label, rect) in [
            (Tab::Rules, "Rules", HELP_RULES),
            (Tab::Shortcuts, "Shortcuts", HELP_SHORTCUTS),
        ] {
            shortcut_button(rect, label, 19., mouse);
            if tab == candidate {
                frame(rect, rgb(palette().accent));
            }
        }
    }
    match help_tab.unwrap_or(Tab::Rules) {
        Tab::Rules => scroll.draw(active_rules(variant, mode), score_rule(variant, mode), body),
        Tab::Shortcuts => {
            let common = variant.common_shortcuts();
            let specific = variant.specific();
            let start = shortcuts.shortcut_start(common.len() + specific.len(), body);
            for (index, &(key, action)) in common
                .iter()
                .chain(specific)
                .skip(start)
                .take(rules_help::shortcut_capacity(body))
                .enumerate()
            {
                let y = body.y + 18. + index as f32 * rules_help::SHORTCUT_ROW;
                let key_size = (18. * 210. / art::text_width(key, 18.).max(1.))
                    .min(18.)
                    .floor();
                words(key, 102., y, key_size, rgb(palette().accent));
                let width = art::text_width(action, 18.).max(1.);
                let size = (18. * (556. / width).min(1.)).floor();
                words(action, 334., y, size, rgb(palette().ink));
            }
        }
    }
    let (hint, label) = match help_tab {
        None => (
            "Wheel or arrows: scroll · F2 or Esc: back to games",
            "Back to games",
        ),
        Some(Tab::Rules) => (
            "Tab: Shortcuts · Wheel or arrows: scroll · F1 or Esc: close",
            "Close",
        ),
        Some(Tab::Shortcuts) => (
            "Tab: Rules · Wheel or arrows: scroll · F1 or Esc: close",
            "Close",
        ),
    };
    let mut footer = hint.to_owned();
    let mut right = projection.close(help_tab.is_none()).x;
    if let Some(page) = crate::wikipedia::article(variant.favorite_key())
        .filter(|_| help_tab != Some(Tab::Shortcuts))
    {
        let button = projection.wikipedia(help_tab.is_none());
        right = button.x;
        footer = if scroll
            .wikipedia_failed
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            format!("Could not open en.wikipedia.org/wiki/{page}")
        } else if help_tab.is_none() {
            "Wheel or arrows: scroll · W: Wikipedia · F2 or Esc: back".into()
        } else {
            "Tab: Shortcuts · Arrows: scroll · W: Wikipedia · F1 or Esc: close".into()
        };
        shortcut_button(button, "Wikipedia ↗", 18., mouse);
    }
    let size = (17. * ((right - 114.) / art::text_width(&footer, 17.)).min(1.)).floor();
    words(
        &footer,
        102.,
        621. + projection.height_delta(),
        size,
        rgb(palette().muted),
    );
    shortcut_button(projection.close(help_tab.is_none()), label, 20., mouse);
    pop_camera_state();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reopening_help_starts_over_on_the_rules_tab() {
        let variant = CatalogVariant::DRAW_ONE;
        let mut help = HelpOverlay::default();
        help.reset(variant);
        help.show(Tab::Shortcuts);
        help.rules.scroll_to(4);
        help.shortcuts.scroll_to(7);
        let mut preview = RulesScroll::default();
        preview.scroll_to(3);

        help.reset(variant);
        assert!(help.tab == Tab::Rules);
        assert_eq!((help.rules.start(), help.shortcuts.start()), (0, 0));
        assert_eq!(preview.start(), 3, "the library preview scrolls on its own");
    }
}
