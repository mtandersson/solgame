# Upstream Miniquad 0.4.11

This temporary experimental vendor directory is copied from the exact published registry package:
- https://crates.io/crates/miniquad/0.4.11
- Upstream source https://github.com/not-fl3/miniquad/tree/4f13d4a70caf6a8cbf0187a95461658e7812b566
- Registry package SHA-256 `dcbaea978d741f3b60ced666b06a2a1e4a2bc81cb8b9dd29f4a40965e1f59e65` (original Cargo.lock)
- MIT OR Apache-2.0; original licenses and attribution retained.

Only build-required source, manifests, build script, platform support files, licenses, and upstream README/commit information are included. The separate vendoring commit is deliberately unmodified upstream code. Subsequent commits contain the narrow experimental Linux-only pbuffer backend (#1214). Other Miniquad backends retain upstream behavior. This is not a permanent fork proposal.

## Compiler-warning cleanup

The temporary vendor also contains two narrowly scoped upstream-compatibility changes: the Android-only display replacement helper is compiled only on Android; the X11 clipboard's process-global text is protected by a mutex instead of an unsynchronized mutable static. The clipboard owner and contents are updated together, and the reply retains the guard until Xlib has copied the UTF-8 bytes. No lint is suppressed.
