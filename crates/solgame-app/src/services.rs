//! Window-only services stay out of terminal builds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use crate::{
    clipboard::native::NativeClipboard as SystemClipboard,
    file_picker::native::NativePicker as SystemPicker,
};
#[cfg(target_arch = "wasm32")]
pub(crate) use crate::{
    clipboard::BrowserClipboard as SystemClipboard, file_picker::BrowserPicker as SystemPicker,
};
