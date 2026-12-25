//! What stands on the screen, for a screen reader to look around in.
//!
//! Dialogs and the toolbar are noted as they are drawn, so their words cannot
//! differ from what is shown. The piles come from the rules engine. Nothing is
//! noted unless a screen reader listens.
use crate::chrome::Tool;
use macroquad::prelude::Rect;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Button,
    /// One line of a list, a setting or a text field.
    Row,
    Pile,
    Card,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub kind: Kind,
    pub label: String,
    /// In the pixels of the window.
    pub rect: Rect,
    pub focused: bool,
    pub enabled: bool,
    pub tool: Option<Tool>,
    /// The label is complete, so the words drawn on it add nothing.
    named: bool,
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Scene {
    pub items: Vec<Item>,
    /// A dialog or menu lies over the table, and only that is listed.
    pub covered: bool,
}

thread_local! {
    static SCENE: RefCell<Option<Scene>> = const { RefCell::new(None) };
}

/// The scene drawn since the last call. Starts or stops the noting.
#[cfg(all(screen_reader, target_os = "linux"))]
pub fn take(listen: bool) -> Scene {
    let mut scene = SCENE
        .replace(listen.then(Scene::default))
        .unwrap_or_default();
    scene.items.retain(|item| !item.label.is_empty());
    scene
}

fn note(change: impl FnOnce(&mut Scene)) {
    if cfg!(all(screen_reader, target_os = "linux")) {
        SCENE.with_borrow_mut(|scene| scene.as_mut().map(change));
    }
}

fn listening() -> bool {
    cfg!(all(screen_reader, target_os = "linux")) && SCENE.with_borrow(Option::is_some)
}

impl Item {
    pub fn new(kind: Kind, rect: Rect, label: String) -> Self {
        Self {
            kind,
            named: !label.is_empty(),
            label,
            rect,
            focused: false,
            enabled: true,
            tool: None,
        }
    }
}

impl Scene {
    fn cover(&mut self) {
        self.items.clear();
        self.covered = true;
    }

    fn add(&mut self, kind: Kind, rect: Rect, label: String) -> &mut Item {
        self.items.push(Item::new(kind, rect, label));
        self.items.last_mut().expect("just added")
    }

    /// Words on a control are its name. Loose words stand by themselves.
    fn write(&mut self, text: &str, rect: Rect) {
        let holds = |item: &&mut Item| item.kind != Kind::Text && item.rect.contains(rect.center());
        match self.items.iter_mut().rev().find(holds) {
            Some(item) if item.named => {}
            Some(item) if item.label.is_empty() => item.label = text.to_owned(),
            Some(item) => {
                item.label.push_str(", ");
                item.label.push_str(text);
            }
            None => {
                self.add(Kind::Text, rect, text.to_owned());
            }
        }
    }

    /// A control whose name is drawn on it afterwards.
    fn control(&mut self, kind: Kind, rect: Rect, focused: bool) {
        // A focus ring is drawn before the button inside it.
        if let Some(item) = self.items.last_mut().filter(|item| item.rect == rect) {
            item.focused |= focused;
        } else {
            self.add(kind, rect, String::new()).focused = focused;
        }
    }
}

/// A dialog or menu that hides what was drawn before it.
pub fn cover() {
    note(Scene::cover);
}

pub fn text(text: &str, x: f32, y: f32, size: f32) {
    if listening() && !text.trim().is_empty() {
        let width = crate::art::text_width(text, size);
        let rect = crate::render_gl::in_window(Rect::new(x, y - 0.8 * size, width, size));
        note(|scene| scene.write(text, rect));
    }
}

pub fn button(rect: Rect, focused: bool) {
    control(Kind::Button, rect, focused);
}

pub fn row(rect: Rect, focused: bool) {
    control(Kind::Row, rect, focused);
}

fn control(kind: Kind, rect: Rect, focused: bool) {
    if listening() {
        let rect = crate::render_gl::in_window(rect);
        note(|scene| scene.control(kind, rect, focused));
    }
}

/// A row that needs other words than those drawn on it.
pub fn named(rect: Rect, focused: bool, label: impl FnOnce() -> String) {
    if listening() {
        let rect = crate::render_gl::in_window(rect);
        let label = label();
        note(|scene| scene.add(Kind::Row, rect, label).focused = focused);
    }
}

/// A command of the toolbar or of a menu. Without a name, it has the words that
/// are drawn on it afterwards. With a tool, a screen reader can press it.
pub fn command(tool: Option<Tool>, name: &str, rect: Rect, focused: bool, enabled: bool) {
    if listening() {
        let rect = crate::render_gl::in_window(rect);
        note(|scene| {
            let item = scene.add(Kind::Button, rect, name.to_owned());
            (item.focused, item.enabled, item.tool) = (focused, enabled, tool);
        });
    }
}

/// A pile, and the cards on it that can be seen and are turned up.
pub fn pile(
    slot: Rect,
    label: impl FnOnce() -> String,
    cards: impl Iterator<Item = (solgame_core::Card, Rect)>,
) {
    if listening() {
        let slot = crate::render_gl::in_window(slot);
        let label = label();
        let cards: Vec<_> = cards
            .map(|(card, rect)| {
                let name = solgame_app::announcer::card_name(card);
                (name, crate::render_gl::in_window(rect))
            })
            .collect();
        note(|scene| {
            scene.add(Kind::Pile, slot, label);
            for (name, rect) in cards {
                scene.add(Kind::Card, rect, name);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(scene: &Scene) -> Vec<&str> {
        scene.items.iter().map(|item| &item.label[..]).collect()
    }

    #[test]
    fn words_on_a_control_name_it_and_a_dialog_hides_the_table() {
        let mut scene = Scene::default();
        let at = |x| Rect::new(x, 0., 10., 10.);
        scene.write("Behind", at(0.));
        scene.cover();
        scene.write("Heading", at(100.));
        // The ring of a focused button comes before the button.
        scene.control(Kind::Button, at(0.), true);
        scene.control(Kind::Button, at(0.), false);
        scene.write("OK", at(0.));
        scene.write("Enter", at(1.));
        scene.add(Kind::Row, at(50.), "Sound: On".into());
        scene.write("On", at(50.));
        assert_eq!(labels(&scene), ["Heading", "OK, Enter", "Sound: On"]);
        assert!(scene.covered && scene.items[1].focused);
    }
}
