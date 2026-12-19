use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn the_actual_headless_executable_replays_a_win_without_a_display() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_solgame-play"))
        .args(["--seed", "5"])
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // Read stdout concurrently; a complete game can exceed the platform pipe capacity.
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || {
        writeln!(stdin, "legal\nW>C").unwrap();
        for token in
            include_str!("../../solgame-core/tests/fixtures/seed-5.replay").split_whitespace()
        {
            writeln!(stdin, "{token}").unwrap();
        }
        writeln!(stdin, "legal\nC>1\nundo\nredo\nlegal\nrestart\nquit").unwrap();
    });
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("Legal:"));
    assert_eq!(text.matches("Rejected:").count(), 2);
    assert_eq!(text.matches("· WON").count(), 2);
    assert_eq!(text.matches("Deal 5 · Draw 1 · Moves 0").count(), 2);
    assert_eq!(
        text.lines().filter(|line| line.trim() == "Legal:").count(),
        2
    );
    assert!(!text.contains("Moves 128"));
    assert!(!text.contains("Unknown command"));
}
