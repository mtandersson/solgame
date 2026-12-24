//! Records the commit a build came from, for the copied game state (#798).
use std::{path::Path, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    (out.status.success() && !text.trim().is_empty()).then(|| text.trim().to_owned())
}

fn main() {
    // The browser ships its live region with the page. Desktop bridges are opt-in.
    println!("cargo:rustc-check-cfg=cfg(screen_reader)");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    if std::env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "wasm32"
        || (cfg!(feature = "screen-reader") && matches!(os.as_str(), "linux" | "macos"))
    {
        println!("cargo:rustc-cfg=screen_reader");
    }

    println!("cargo:rerun-if-changed=build.rs");
    // The log of HEAD grows on every commit and checkout. Naming a missing file
    // would rebuild every time, so a source archive without git skips it.
    if let Some(log) = git(&["rev-parse", "--git-path", "logs/HEAD"]) {
        if Path::new(&log).exists() {
            println!("cargo:rerun-if-changed={log}");
        }
    }
    let commit =
        git(&["rev-parse", "--short=12", "HEAD"]).unwrap_or_else(|| String::from("unknown"));
    println!("cargo:rustc-env=SOLGAME_COMMIT={commit}");
}
