//! Records the commit a build came from, for the copied game state (#798).
use std::{path::Path, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    (out.status.success() && !text.trim().is_empty()).then(|| text.trim().to_owned())
}

fn main() {
    // The browser ships its live region with the page. Desktops use the feature.
    println!("cargo:rustc-check-cfg=cfg(screen_reader)");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    if std::env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "wasm32"
        || (cfg!(feature = "screen-reader") && matches!(os.as_str(), "linux" | "macos"))
    {
        println!("cargo:rustc-cfg=screen_reader");
    }

    #[cfg(any(feature = "window", feature = "tui-graphics"))]
    pack_cards();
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

// Keep the original SVG paths. Splitting the sheet here lets a zoomed card
// load independently of the jokers, background and other 57 designs.
#[cfg(any(feature = "window", feature = "tui-graphics"))]
fn pack_cards() {
    use flate2::{write::GzEncoder, Compression};
    use std::{fmt::Write as _, fs, io::Write as _};
    let dir = Path::new("../../artwork/english-pattern");
    println!("cargo:rerun-if-changed={}", dir.display());
    let sheet =
        fs::read_to_string(dir.join("English_pattern_playing_cards_deck_PLUS_CC0.svg")).unwrap();
    let doc = roxmltree::Document::parse(&sheet).unwrap();
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    // Ace to King in each suit, then the five backs in PRINTS order.
    let groups = [
        "g81759", "g3033", "g3035-5", "g3079", "g3088", "g3062-9", "g3071", "g3102", "g3089",
        "g3113", "g3772", "g3687", "g3568", "g3028", "g3026-3", "g3035", "g3044-9", "g3053",
        "g3062-5", "g3071-5", "g3087-0", "g3089-8", "g3113-5", "g3725", "g3761-1", "g3914",
        "g3197", "g3026-1", "g3042", "g3044", "g3053-3", "g3015", "g3092", "g2996", "g3089-86",
        "g3106-7", "g3581", "g3589", "g4750", "g3035-04", "g3026", "g3035-0", "g3044-2", "g3053-0",
        "g3062", "g3078", "g3087", "g3089-3", "g3106", "g9009", "g3761", "g3760", "g26413",
        "g26485", "g81867", "g81879", "g9871",
    ];
    let mut list = String::from("[\n");
    let mut pack = |svg: &str, name: &str| {
        let file = fs::File::create(out.join(format!("{name}.svgz"))).unwrap();
        let mut gz = GzEncoder::new(file, Compression::best());
        gz.write_all(svg.as_bytes()).unwrap();
        gz.finish().unwrap();
        writeln!(list, "include_bytes!(\"{name}.svgz\") as &[u8],").unwrap();
    };
    for id in groups {
        let node = doc
            .descendants()
            .find(|n| n.attribute("id") == Some(id))
            .unwrap();
        let group = &sheet[node.range()];
        pack(
            &format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="5110" height="2883">{group}</svg>"#
            ),
            id,
        );
    }
    pack(
        &fs::read_to_string(dir.join("Back09.svg")).unwrap(),
        "Back09",
    );
    // Two ancillary Joker faces from the same authorized original. Existing
    // window atlas indices 0..58 stay unchanged.
    for id in ["g42416", "g42242"] {
        let node = doc
            .descendants()
            .find(|n| n.attribute("id") == Some(id))
            .unwrap();
        pack(
            &format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="5110" height="2883">{}</svg>"#,
                &sheet[node.range()]
            ),
            id,
        );
    }
    list.push(']');
    fs::write(out.join("cards.rs"), list).unwrap();
}
