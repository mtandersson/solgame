# Upstream Miniquad 0.4.11

This temporary experimental vendor directory is copied from the exact published registry package:
- https://crates.io/crates/miniquad/0.4.11
- Upstream source https://github.com/not-fl3/miniquad/tree/4f13d4a70caf6a8cbf0187a95461658e7812b566
- Registry package SHA-256 `dcbaea978d741f3b60ced666b06a2a1e4a2bc81cb8b9dd29f4a40965e1f59e65` (original Cargo.lock)
- MIT OR Apache-2.0; original licenses and attribution retained.

Only build-required source, manifests, build script, platform support files, licenses, and upstream README/commit information are included. The separate vendoring commit is deliberately unmodified upstream code. Subsequent commits contain the narrow experimental Linux-only pbuffer backend (#1214). Other Miniquad backends retain upstream behavior. This is not a permanent fork proposal.

## Compiler-warning cleanup

The temporary vendor also contains two narrowly scoped upstream-compatibility changes: the Android-only display replacement helper is compiled only on Android; the X11 clipboard's process-global text is protected by a mutex instead of an unsynchronized mutable static. The clipboard owner and contents are updated together, and the reply retains the guard until Xlib has copied the UTF-8 bytes. No lint is suppressed.

## No panics on things that really happen

A panic loses the open deal, which Solgame saves when it exits. These places now report the problem instead (#1250):

- **Wayland connection lost** (compositor stopped, protocol error): the application is asked to quit, so it can save. If it has not quit after 5 seconds, the event loop ends.
- **Graphics that cannot start** (EGL, GLX, no X11 display): the other backend is tried, and after the last one the program ends with a message and exit code 1. `set_display` may therefore replace an existing display on every system.
- **Wayland without decoration plugins for libdecor**: wait for the window, which libdecor then creates later. Start-up uses round trips, which cannot wait for ever as a plain dispatch can, and waits up to 5 seconds for the first size. Without one, X11 is tried.
- **Wayland without a mouse or keyboard, or with a keyboard that has no keymap**: no clipboard and no keys until they arrive.
- **Key repeat timer**: reading it never blocks.
- **Clipboard, shared memory and window titles**: failures give nothing instead of a panic. Shared memory comes from `memfd_create`, which needs no `XDG_RUNTIME_DIR`.
- **Private window in the terminal**: a failed resize asks the application to quit, and a failed frame ends the frames.
- **Windows**: a dropped folder is skipped, and unreadable raw input is ignored.
- **X11 properties with 16-bit items**: read two bytes for each item, not four.
- **A clock set to before 1970** counts as 1970.

Assertions about wrong use of the library are unchanged.
