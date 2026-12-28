use super::{
    scene::{self, Item, Kind, Scene},
    Output, View,
};
// The AT-SPI thread only signals activation and commands. Game state stays on the
// render thread.
use accesskit::{
    Action, ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Live, Node,
    NodeId, Rect, Role, TreeId, TreeInfo, TreeUpdate,
};
use accesskit_unix::Adapter;
use std::sync::{
    atomic::{AtomicU64, AtomicU8, Ordering},
    Arc,
};

const WINDOW: NodeId = NodeId(0);
const STATUS: NodeId = NodeId(1);
const DIALOG: NodeId = NodeId(2);

const OFF: u8 = 0;
const START: u8 = 1;
const ON: u8 = 2;

#[derive(Clone, Default)]
struct Listener {
    state: Arc<AtomicU8>,
    /// The item to press, or 0.
    pressed: Arc<AtomicU64>,
}

impl ActivationHandler for Listener {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.state.store(START, Ordering::Release);
        // AT-SPI announces changes, not the contents of the initial tree.
        Some(tree(&View::Board(String::new()), false, &Scene::default()))
    }
}
impl DeactivationHandler for Listener {
    fn deactivate_accessibility(&mut self) {
        self.state.store(OFF, Ordering::Release);
    }
}
impl ActionHandler for Listener {
    fn do_action(&mut self, request: ActionRequest) {
        if request.action == Action::Click {
            self.pressed.store(request.target_node.0, Ordering::Release);
        }
    }
}

/// An item keeps its number while it stays in its place, so a setting that
/// changes is read out as a new name and not as a new dialog.
fn id(index: usize, item: &Item) -> NodeId {
    // The lowest numbers are taken by the window and its parts.
    NodeId((index as u64 + 1) * 8 + item.kind as u64)
}

fn node(item: &Item) -> Node {
    let mut node = Node::new(match item.kind {
        Kind::Text => Role::Label,
        Kind::Button => Role::Button,
        Kind::Row => Role::ListItem,
        Kind::Pile => Role::List,
        Kind::Card => Role::Image,
    });
    match item.kind {
        // AccessKit takes the words of a label from its value.
        Kind::Text => node.set_value(item.label.as_str()),
        _ => node.set_label(item.label.as_str()),
    }
    let r = item.rect;
    node.set_bounds(Rect::new(
        r.x.into(),
        r.y.into(),
        r.right().into(),
        r.bottom().into(),
    ));
    if !item.enabled {
        node.set_disabled();
    } else if item.tool.is_some() {
        node.add_action(Action::Click);
    }
    if item.kind == Kind::Row && item.focused {
        node.set_selected(true);
    }
    node
}

/// `new` is a dialog's new title or question, or a repeated result on the board.
fn tree(view: &View, new: bool, scene: &Scene) -> TreeUpdate {
    let mut window = Node::new(Role::Window);
    window.set_label("Solgame");
    let mut dialog = None;
    let mut focus = WINDOW;
    // A dialog that has just opened is drawn after this frame begins.
    let mut items: &[Item] = &scene.items;
    let said = match view {
        View::Board(text) => {
            if scene.covered {
                items = &[];
            }
            text.as_str()
        }
        View::Dialog(title) => {
            if !scene.covered {
                items = &[];
            }
            let heading = items.iter().find(|item| item.kind == Kind::Text);
            let control = items.iter().position(|item| item.focused);
            let mut node = Node::new(Role::Dialog);
            let mut said = "";
            if let Some(at) = control {
                focus = id(at, &items[at]);
                node.set_label(heading.map_or(*title, |item| &item.label));
                if new {
                    said = title;
                }
            } else {
                focus = DIALOG;
                node.set_label(*title);
            }
            dialog = Some(node);
            said
        }
    };
    let mut status = Node::new(Role::Status);
    status.set_live(Live::Polite);
    if new && dialog.is_none() {
        status.set_label(format!("{said}\u{2060}"));
    } else if !said.is_empty() {
        status.set_label(said);
    }
    let mut nodes: Vec<(NodeId, Node)> = Vec::new();
    let mut pile = None;
    let parent = dialog.as_mut().unwrap_or(&mut window);
    for (index, item) in items.iter().enumerate() {
        let id = id(index, item);
        match (item.kind, pile) {
            (Kind::Card, Some(at)) => {
                let (_, holder): &mut (NodeId, Node) = &mut nodes[at];
                holder.push_child(id);
            }
            _ => parent.push_child(id),
        }
        if item.kind == Kind::Pile {
            pile = Some(nodes.len());
        }
        nodes.push((id, node(item)));
    }
    if let Some(dialog) = dialog {
        window.push_child(DIALOG);
        nodes.push((DIALOG, dialog));
    }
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

pub struct Reader {
    adapter: Option<Adapter>,
    listener: Listener,
    focused: Option<bool>,
    output: Output,
    scene: Scene,
    /// The open dialog has asked something since it opened.
    asked: bool,
}

impl Reader {
    pub fn new() -> Self {
        let listener = Listener::default();
        Self {
            adapter: (!solgame_app::platform::offscreen_child())
                .then(|| Adapter::new(listener.clone(), listener.clone(), listener.clone())),
            listener,
            focused: None,
            output: Output::default(),
            scene: Scene::default(),
            asked: false,
        }
    }

    pub fn update(&mut self, focused: bool, repeat: bool, view: impl FnOnce() -> View) {
        let Some(adapter) = &mut self.adapter else {
            return;
        };
        if self.focused != Some(focused) {
            adapter.update_window_focus_state(focused);
            self.focused = Some(focused);
        }
        let state = self.listener.state.load(Ordering::Acquire);
        let scene = scene::take(state != OFF);
        // A press that cannot be answered now must not come as a surprise later.
        let pressed = self.listener.pressed.swap(0, Ordering::AcqRel);
        if !focused || state == OFF {
            return;
        }
        if pressed != 0 {
            let mut items = self.scene.items.iter().enumerate();
            let item = items.find(|&(index, item)| id(index, item).0 == pressed);
            if let Some(tool) = item.and_then(|(_, item)| item.tool) {
                crate::chrome::press(tool);
            }
        }
        if state == START {
            self.output = Output::default();
        }
        let view = view();
        match (&self.output.previous, &view) {
            (Some(View::Dialog(old)), View::Dialog(title)) if old == title => {}
            // In an open dialog, such as "press Enter again to confirm". The
            // library's title is the game in focus, which is read out anyway.
            (Some(View::Dialog(_)), View::Dialog(title)) => {
                let mut items = scene.items.iter();
                self.asked = !items.any(|item| item.focused && item.label.starts_with(title));
            }
            // A whole sentence, such as a failure at the start, is not a name.
            (_, View::Dialog(title)) => self.asked = title.ends_with('.'),
            _ => self.asked = false,
        }
        let changed = self.output.changed(view, repeat).is_some() || self.scene != scene;
        self.scene = scene;
        if let (true, Some(view)) = (changed, &self.output.previous) {
            let (scene, new) = (&self.scene, self.asked || self.output.suffix);
            adapter.update_if_active(|| {
                self.listener.state.store(ON, Ordering::Release);
                tree(view, new, scene)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::Rect as Area;

    fn find(tree: &TreeUpdate, id: NodeId) -> &Node {
        &tree.nodes.iter().find(|(at, _)| *at == id).unwrap().1
    }

    fn after(output: &mut Output, view: View, repeat: bool) -> Option<TreeUpdate> {
        output.changed(view, repeat)?;
        let view = output.previous.as_ref().unwrap();
        Some(tree(view, output.suffix, &Scene::default()))
    }

    #[test]
    fn only_a_new_command_repeats_identical_text() {
        let mut output = Output::default();
        let board = || View::Board("Nothing to undo.".into());
        let first = after(&mut output, board(), false).unwrap();
        let label = |tree: &TreeUpdate| find(tree, STATUS).label().map(str::to_owned);
        assert_eq!(find(&first, STATUS).live(), Some(Live::Polite));
        assert!(after(&mut output, board(), false).is_none());
        let repeated = after(&mut output, board(), true).unwrap();
        assert_ne!(label(&first), label(&repeated));
        assert!(after(&mut output, board(), false).is_none());
        assert_eq!(
            label(&first),
            label(&after(&mut output, board(), true).unwrap())
        );
    }

    #[test]
    fn dialog_hides_board_and_restores_announcement() {
        let mut output = Output::default();
        let board = || View::Board("Stock, 24 cards".into());
        after(&mut output, board(), false).unwrap();
        let dialog = after(&mut output, View::Dialog("Help"), false).unwrap();
        assert_eq!(dialog.focus, DIALOG);
        assert!(find(&dialog, STATUS).label().is_none());
        let restored = after(&mut output, board(), false).unwrap();
        assert_eq!(restored.focus, WINDOW);
        assert_eq!(find(&restored, STATUS).label(), Some("Stock, 24 cards"));
    }

    fn item(kind: Kind, label: &str, focused: bool) -> Item {
        let mut item = Item::new(kind, Area::new(0., 0., 1., 1.), label.into());
        item.focused = focused;
        item
    }

    #[test]
    fn a_dialog_focuses_its_control_and_can_ask_something_more() {
        let scene = Scene {
            items: vec![
                item(Kind::Text, "Game library", false),
                item(Kind::Row, "Klondike, saved deal", true),
            ],
            covered: true,
        };
        let said = |title, new| {
            let tree = tree(&View::Dialog(title), new, &scene);
            assert_eq!(tree.focus, id(1, &scene.items[1]));
            assert_eq!(find(&tree, DIALOG).label(), Some("Game library"));
            find(&tree, STATUS).label().map(str::to_owned)
        };
        assert_eq!(said("Klondike", false), None);
        let again = "Press again to confirm.";
        assert_eq!(said(again, true).as_deref(), Some(again));
    }

    #[test]
    fn cards_belong_to_their_pile_and_a_covered_table_is_not_listed() {
        let mut scene = Scene {
            items: vec![
                item(Kind::Pile, "Column 1, 1 card", false),
                item(Kind::Card, "Ace of hearts", false),
            ],
            covered: false,
        };
        let ids = [0, 1].map(|index| id(index, &scene.items[index]));
        let board = View::Board("Stock".into());
        let shown = tree(&board, false, &scene);
        assert_eq!(find(&shown, WINDOW).children(), [ids[0], STATUS]);
        assert_eq!(find(&shown, ids[0]).children(), [ids[1]]);
        scene.covered = true;
        let covered = tree(&board, false, &scene);
        assert_eq!(find(&covered, WINDOW).children(), [STATUS]);
    }
}
