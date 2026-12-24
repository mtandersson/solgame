//! The AT-SPI thread only signals activation. Game state stays on the render thread.
use accesskit::{
    ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Live, Node, NodeId, Role,
    TreeId, TreeInfo, TreeUpdate,
};
use accesskit_unix::Adapter;
use std::sync::{
    atomic::{AtomicU8, Ordering},
    Arc,
};

const WINDOW: NodeId = NodeId(0);
const STATUS: NodeId = NodeId(1);
const DIALOG: NodeId = NodeId(2);

const OFF: u8 = 0;
const START: u8 = 1;
const ON: u8 = 2;

#[derive(Clone, Default)]
struct Listener(Arc<AtomicU8>);

impl ActivationHandler for Listener {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.0.store(START, Ordering::Release);
        // AT-SPI announces changes, not the contents of the initial tree.
        Some(View::Board(String::new()).tree_with_suffix(false))
    }
}
impl DeactivationHandler for Listener {
    fn deactivate_accessibility(&mut self) {
        self.0.store(OFF, Ordering::Release);
    }
}
impl ActionHandler for Listener {
    fn do_action(&mut self, _: ActionRequest) {} // Read-only nodes.
}

#[derive(PartialEq, Eq)]
pub enum View {
    Board(String),
    Dialog(&'static str),
}

impl View {
    fn tree_with_suffix(&self, suffix: bool) -> TreeUpdate {
        let mut window = Node::new(Role::Window);
        window.set_label("Solgame");
        let mut status = Node::new(Role::Status);
        let mut nodes = Vec::new();
        let focus = match self {
            Self::Board(text) => {
                status.set_live(Live::Polite);
                if suffix {
                    status.set_label(format!("{text}\u{2060}"));
                } else {
                    status.set_label(text.as_str());
                }
                WINDOW
            }
            Self::Dialog(title) => {
                let mut dialog = Node::new(Role::Dialog);
                dialog.set_label(*title);
                window.push_child(DIALOG);
                nodes.push((DIALOG, dialog));
                DIALOG
            }
        };
        window.push_child(STATUS);
        nodes.push((STATUS, status));
        nodes.push((WINDOW, window));
        TreeUpdate {
            nodes,
            tree: Some(TreeInfo::new(WINDOW)),
            tree_id: TreeId::ROOT,
            focus,
        }
    }
}

pub struct Reader {
    adapter: Adapter,
    listener: Listener,
    focused: Option<bool>,
    repeat: bool,
    focus_only: bool,
    output: Output,
}

#[derive(Default)]
struct Output {
    previous: Option<View>,

    suffix: bool,
}

impl Reader {
    pub fn new() -> Self {
        let listener = Listener::default();
        Self {
            adapter: Adapter::new(listener.clone(), listener.clone(), listener.clone()),
            listener,
            focused: None,
            output: Output::default(),
            repeat: false,
            focus_only: false,
        }
    }

    pub fn command(&mut self, focus_only: bool) {
        self.repeat = true;
        self.focus_only = focus_only;
    }

    pub fn update(&mut self, focused: bool, view: impl FnOnce(bool) -> View) {
        if self.focused != Some(focused) {
            self.adapter.update_window_focus_state(focused);
            self.focused = Some(focused);
        }
        if !focused || self.listener.0.load(Ordering::Acquire) == OFF {
            return;
        }
        let current = view(self.focus_only);
        let repeat = std::mem::take(&mut self.repeat);
        if self.listener.0.load(Ordering::Acquire) == START {
            self.output = Output::default();
        }
        if let Some(tree) = self.output.change(current, repeat) {
            self.adapter.update_if_active(|| {
                self.listener.0.store(ON, Ordering::Release);
                tree
            });
        }
    }
}

impl Output {
    fn change(&mut self, current: View, repeat: bool) -> Option<TreeUpdate> {
        if self.previous.as_ref() == Some(&current) {
            if !repeat || !matches!(current, View::Board(_)) {
                return None;
            }
            // Alternate an unspoken word joiner for consecutive identical results.
            self.suffix = !self.suffix;
        } else {
            self.suffix = false;
        }
        let tree = current.tree_with_suffix(self.suffix);
        self.previous = Some(current);
        Some(tree)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(tree: &TreeUpdate) -> &Node {
        &tree.nodes.iter().find(|(id, _)| *id == STATUS).unwrap().1
    }

    #[test]
    fn only_a_new_command_repeats_identical_text() {
        let mut output = Output::default();
        let board = || View::Board("Nothing to undo.".into());
        let first = output.change(board(), false).unwrap();
        assert_eq!(status(&first).live(), Some(Live::Polite));
        assert!(output.change(board(), false).is_none());
        let repeated = output.change(board(), true).unwrap();
        assert_ne!(status(&first).label(), status(&repeated).label());
        assert!(output.change(board(), false).is_none());
        assert_eq!(
            status(&first).label(),
            status(&output.change(board(), true).unwrap()).label()
        );
    }

    #[test]
    fn dialog_hides_board_and_restores_announcement() {
        let mut output = Output::default();
        let board = || View::Board("Stock, 24 cards".into());
        output.change(board(), false).unwrap();
        let dialog = output.change(View::Dialog("Help"), false).unwrap();
        assert_eq!(dialog.focus, DIALOG);
        assert!(status(&dialog).label().is_none());
        let restored = output.change(board(), false).unwrap();
        assert_eq!(restored.focus, WINDOW);
        assert_eq!(status(&restored).label(), Some("Stock, 24 cards"));
    }
}
