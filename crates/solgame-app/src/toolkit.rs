//! What the dialogs stand on. They use this, `art`, `dialog_style` and
//! `viewport::ModalFrame`, and never the graphics library itself (#1028).
mod adapter;
pub mod keys;

pub use adapter::*;

#[test]
fn only_the_adapter_names_the_graphics_library() {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let folders = [source.clone(), source.join("toolkit"), source.join("ui")];
    let mut dialogs = 0;
    for entry in folders.iter().flat_map(|dir| dir.read_dir().unwrap()) {
        let path = entry.unwrap().path();
        if path.is_dir() || path.ends_with("toolkit/adapter.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        if text.contains("toolkit::*") {
            dialogs += 1;
            assert!(!text.contains(&["macro", "quad"].concat()), "{path:?}");
        }
    }
    assert!(dialogs > 15);
}
