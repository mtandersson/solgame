//! Copying with an honest message. A browser may refuse, and answers later. A
//! desktop is asked for the text back, and it is saved to a file if that fails.
#[cfg(target_arch = "wasm32")]
use solgame_app::platform;

#[cfg(any(test, target_os = "windows", target_os = "macos"))]
#[cfg_attr(target_os = "linux", allow(dead_code))]
mod keep;
#[cfg(not(target_arch = "wasm32"))]
mod native;

/// A request may finish immediately or wait for the browser to answer.
/// Polling never initiates a new permission request.
pub(crate) trait Clipboard {
    fn copy(&self, text: &str) -> CopyOutcome;
    /// Called each frame, including when a native clipboard needs maintenance.
    fn poll_copy(&self) -> Option<bool>;
    fn request_paste(&self);
    /// Pending, or a completed read with text (possibly empty) or no text.
    fn poll_paste(&self) -> Option<Option<String>>;
}

pub(crate) enum CopyOutcome {
    Clipboard(Option<bool>),
    #[cfg(not(target_arch = "wasm32"))]
    File(std::io::Result<String>),
}

#[cfg(target_arch = "wasm32")]
struct BrowserClipboard;

#[cfg(target_arch = "wasm32")]
impl Clipboard for BrowserClipboard {
    fn copy(&self, text: &str) -> CopyOutcome {
        platform::copy(text);
        CopyOutcome::Clipboard(self.poll_copy())
    }

    fn poll_copy(&self) -> Option<bool> {
        platform::copied()
    }

    fn request_paste(&self) {
        platform::paste();
    }

    fn poll_paste(&self) -> Option<Option<String>> {
        platform::pasted()
    }
}

pub(crate) fn system() -> &'static dyn Clipboard {
    #[cfg(target_arch = "wasm32")]
    {
        &BrowserClipboard
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        &native::NativeClipboard
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Copied {
    Deal,
    GameState,
    Rules,
}

impl Copied {
    const ALL: [Self; 3] = [Self::Deal, Self::GameState, Self::Rules];

    pub fn copy(self, text: &str) -> String {
        self.copy_with(system(), text)
    }

    pub(crate) fn copy_with(self, clipboard: &dyn Clipboard, text: &str) -> String {
        self.describe(clipboard.copy(text))
    }

    fn describe(self, outcome: CopyOutcome) -> String {
        match outcome {
            CopyOutcome::Clipboard(copied) => self.message(copied).to_owned(),
            #[cfg(not(target_arch = "wasm32"))]
            CopyOutcome::File(result) => {
                let name = match self {
                    Self::Deal => "Deal",
                    Self::GameState => "Game state",
                    Self::Rules => "Rules",
                };
                match result {
                    Ok(path) => format!("Could not confirm the copy. {name} saved in {path}"),
                    Err(error) => {
                        eprintln!("Clipboard file: {error}");
                        format!("Could not confirm the copy. {name} could not be saved to a file either.")
                    }
                }
            }
        }
    }

    fn message(self, copied: Option<bool>) -> &'static str {
        match (self, copied) {
            (Self::Deal, None) => "Copying the deal…",
            (Self::Deal, Some(true)) => "Deal copied to clipboard.",
            (Self::Deal, Some(false)) => "Could not copy the deal.",
            (Self::GameState, None) => "Copying the game state…",
            (Self::GameState, Some(true)) => "Game state copied to clipboard.",
            (Self::GameState, Some(false)) => "Could not copy the game state.",
            (Self::Rules, None) => "Copying the rules…",
            (Self::Rules, Some(true)) => "Rules copied. Another player can paste them here.",
            (Self::Rules, Some(false)) => "Could not copy the rules.",
        }
    }
}

/// Once a frame: replace a "Copying…" message when the outcome is known, and
/// keep the copied text on the clipboard.
pub fn settle(status: &mut Option<String>) {
    settle_with(status, system());
}

pub(crate) fn settle_with(status: &mut Option<String>, clipboard: &dyn Clipboard) {
    let copied = clipboard.poll_copy();
    if let Some(what) = Copied::ALL
        .into_iter()
        .find(|what| status.as_deref() == Some(what.message(None)))
    {
        *status = Some(what.message(copied).to_owned());
    }
}

#[cfg(test)]
#[derive(Default)]
pub(crate) struct MemoryClipboard {
    text: std::cell::RefCell<Option<String>>,
    pending: std::cell::RefCell<Option<String>>,
    pasting: std::cell::Cell<bool>,
    copied: std::cell::Cell<Option<bool>>,
}

#[cfg(test)]
impl MemoryClipboard {
    pub(crate) fn complete_copy(&self, worked: bool) {
        let request = self.pending.take().expect("copy requested");
        if worked {
            self.text.replace(Some(request));
        }
        self.copied.set(Some(worked));
    }
}

#[cfg(test)]
impl Clipboard for MemoryClipboard {
    fn copy(&self, text: &str) -> CopyOutcome {
        self.pending.replace(Some(text.to_owned()));
        self.copied.set(None);
        CopyOutcome::Clipboard(None)
    }

    fn poll_copy(&self) -> Option<bool> {
        self.copied.get()
    }

    fn request_paste(&self) {
        self.pasting.set(true);
    }

    fn poll_paste(&self) -> Option<Option<String>> {
        self.pasting
            .replace(false)
            .then(|| self.text.borrow().clone())
    }
}

#[test]
fn a_copy_is_only_confirmed_once_it_worked() {
    let clipboard = MemoryClipboard::default();
    for what in Copied::ALL {
        for worked in [true, false] {
            let mut status = Some(what.copy_with(&clipboard, "text"));
            settle_with(&mut status, &clipboard);
            assert_eq!(status.as_deref(), Some(what.message(None)));
            clipboard.complete_copy(worked);
            settle_with(&mut status, &clipboard);
            assert_eq!(status.as_deref(), Some(what.message(Some(worked))));
        }
    }
    let mut other = Some("Deal saved locally.".to_owned());
    settle_with(&mut other, &clipboard);
    assert_eq!(other.as_deref(), Some("Deal saved locally."));
}

#[test]
fn paste_requests_read_only_their_own_clipboard() {
    let first = MemoryClipboard::default();
    let other = MemoryClipboard::default();
    first.copy("Åtta ♠");
    first.complete_copy(true);
    first.copy("refused");
    first.complete_copy(false);
    assert_eq!(first.poll_paste(), None);
    other.request_paste();
    assert_eq!(other.poll_paste(), Some(None));
    first.request_paste();
    assert_eq!(first.poll_paste(), Some(Some("Åtta ♠".into())));
    assert_eq!(first.poll_paste(), None);
    first.copy("");
    first.complete_copy(true);
    first.request_paste();
    assert_eq!(first.poll_paste(), Some(Some(String::new())));
}
