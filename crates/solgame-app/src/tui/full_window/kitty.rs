//! Whether the terminal shows Kitty pictures, and the commands that send them.
use ratatui::layout::Rect;
use ratatui_image::{
    picker::{cap_parser::QueryStdioOptions, Capability, Picker, ProtocolType},
    FontSize,
};
use std::{
    io::{self, IsTerminal, Write},
    time::{Duration, Instant},
};
use terminal_image::RgbaImage;

const ANSWER_TIME: Duration = Duration::from_secs(1);
pub(in crate::tui) const NO_ANSWER: &str = "the terminal did not answer";

/// The upstream picker would modify tmux's allow-passthrough setting
/// during detection. Never probe or change multiplexers.
fn multiplexer(term: &str, program: &str, tmux: bool, screen: bool) -> bool {
    tmux || screen || term.starts_with("tmux") || term.starts_with("screen") || program == "tmux"
}

/// The size of a cell in pixels, if this terminal shows compressed Kitty pictures.
/// Call only after the terminal entered raw mode, before any crossterm reader
/// starts consuming the reply.
pub(super) fn detect() -> Result<FontSize, &'static str> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("not an interactive terminal");
    }
    let set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    if multiplexer(
        &std::env::var("TERM").unwrap_or_default(),
        &std::env::var("TERM_PROGRAM").unwrap_or_default(),
        set("TMUX"),
        set("STY"),
    ) {
        return Err("it does not work inside tmux or screen");
    }
    let asked = Instant::now();
    let picker = Picker::from_query_stdio_with_options(QueryStdioOptions {
        timeout_ms: ANSWER_TIME.as_millis() as _,
        kitty_compression: true,
        ..Default::default()
    })
    .map_err(|_| NO_ANSWER)?;
    // A timeout is no error here, just a terminal that can do nothing.
    // The wait may end slightly early.
    let can = picker.capabilities();
    if can.is_empty() && asked.elapsed() >= ANSWER_TIME * 9 / 10 {
        return Err(NO_ANSWER);
    }
    if picker.protocol_type() != ProtocolType::Kitty
        || !can.contains(&Capability::Kitty)
        || !can.contains(&Capability::KittyCompression)
    {
        return Err("this terminal does not show compressed Kitty pictures");
    }
    // Unicode placements use the colour of the text as the ID of the picture.
    if set("NO_COLOR") {
        return Err("Kitty requires colour; unset NO_COLOR");
    }
    Ok(picker.font_size())
}

/// Delete one picture of ours, never those of the shell or other programs.
pub(super) fn delete(id: u32) -> String {
    format!("\x1b_Ga=d,d=I,i={id},q=2\x1b\\")
}

/// Send a picture without showing it. The terminal answers unless `quiet` is 2.
pub(super) fn upload(image: &RgbaImage, id: u32, quiet: u8) -> io::Result<Vec<u8>> {
    let (width, height) = image.dimensions();
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(image.as_raw())?;
    let bytes = encoder.finish()?;
    let chunks = bytes.chunks(3072); // 4096 base64 chars per APC
    let n = chunks.len();
    let mut out = Vec::new();
    for (i, chunk) in chunks.enumerate() {
        write!(out, "\x1b_Gq={quiet},")?;
        if i == 0 {
            write!(out, "a=t,i={id},f=32,t=d,s={width},v={height},o=z,")?;
        }
        write!(
            out,
            "m={};{}\x1b\\",
            u8::from(i + 1 < n),
            base64_simd::STANDARD.encode_to_string(chunk)
        )?;
    }
    Ok(out)
}

/// Show the whole picture over `cells`. It keeps this one place, so that asking again
/// replaces it. The cursor is put back, and `C=1` avoids moving the text.
pub(super) fn place(
    out: &mut impl Write,
    id: u32,
    cells: Rect,
    (width, height): (u16, u16),
    quiet: u8,
) -> io::Result<()> {
    write!(
        out,
        "\x1b7\x1b[{};{}H\x1b_Ga=p,q={quiet},i={id},p=1,C=1,z=0,x=0,y=0,w={width},h={height},c={},r={};\x1b\\\x1b8",
        cells.y + 1,
        cells.x + 1,
        cells.width,
        cells.height
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplexers_fall_back_without_invoking_the_external_picker() {
        assert!(multiplexer("tmux-256color", "", false, false));
        assert!(multiplexer("xterm-256color", "tmux", false, false));
        assert!(multiplexer("xterm-kitty", "", true, false));
        assert!(multiplexer("screen-256color", "", false, false));
        assert!(multiplexer("xterm-256color", "", false, true));
        assert!(!multiplexer("xterm-kitty", "", false, false));
    }
}
