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

fn freecell(input: String) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_solgame-play"))
        .args(["--game", "freecell", "--seed", "5"])
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()).unwrap());
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn standard_freecell_wins_rewinds_and_restarts() {
    let moves = include_str!("fixtures/freecell-5.replay");
    let text = freecell(format!("{moves}legal\nundo\nredo\nrestart\nquit\n"));
    assert!(!text.contains("Rejected:") && !text.contains("Unknown command"));
    assert_eq!(
        text.matches("FreeCell · Deal 5 · Moves 85 · WON").count(),
        2
    );
    assert_eq!(text.matches("FreeCell · Deal 5 · Moves 84\n").count(), 2);
    assert_eq!(text.matches("FreeCell · Deal 5 · Moves 0\n").count(), 2);
    assert!(text.contains("Foundations: C=KC D=KD H=KH S=KS"));
    assert!(text.lines().any(|line| line.trim() == "Legal:"));
}

#[test]
fn freecell_invalid_actions_preserve_redo_and_quick_uses_exposed_cards() {
    let text=freecell("legal\n4>1\n4>F1\nquick 4\nundo\nF1>F1\n1.1>F3\nquick F999\n9>F1\n1>F1\n1.999>2\nredo\nundo\n4>F2\nredo\nrestart\nquit\n".into());
    assert!(text.contains("4>1") && text.contains("4>F1"));
    assert_eq!(
        text.matches("F1=JH F2=- F3=- F4=- | Foundations: C=AC")
            .count(),
        2
    );
    assert_eq!(text.matches("Rejected: IllegalMove").count(), 5);
    assert_eq!(text.matches("Rejected: NothingToRedo").count(), 1);
    assert_eq!(text.matches("Unknown command").count(), 1);
    assert_eq!(text.matches("1: JC 5C QC 8H 9D 10S 9H\n").count(), 2);
}

fn forty_thieves(seed: &str, input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_solgame-play"))
        .args(["--game", "forty-thieves", "--seed", seed])
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn forty_thieves_real_cli_lists_actions_moves_duplicate_aces_and_retains_redo() {
    let text = forty_thieves(
        "33",
        "legal\n1>F1\n7>F8\nundo\nF1>1\nshow\nredo\ndraw\nundo\nredo\nrestart\nquit\n",
    );
    let legal: Vec<_> = text
        .lines()
        .find(|line| line.starts_with("Legal:"))
        .unwrap()
        .split_whitespace()
        .collect();
    for token in ["D", "1>F1", "7>F8"] {
        assert!(legal.contains(&token), "{token}: {legal:?}");
    }
    assert_eq!(text.matches("Rejected:").count(), 1);
    assert!(!text.contains("Unknown command"));
    assert_eq!(
        text.matches("Forty Thieves · Deal 33 · Moves 0\n").count(),
        2
    );
    assert_eq!(
        text.matches("Foundations: F1=AH F2=- F3=- F4=- F5=- F6=- F7=- F8=AH\n")
            .count(),
        5
    );
    assert_eq!(
        text.matches("Forty Thieves · Deal 33 · Moves 3\nStock: 63 | Waste: KH\n")
            .count(),
        2
    );
    let initial = text.split("Legal:").next().unwrap();
    assert!(initial.contains("\n10:"));
    assert!(initial.contains("Stock: 64 | Waste: -\n"));
    assert!(!initial.contains("Stock: 64 KH"));
}

#[test]
fn forty_thieves_seed_five_is_deterministic_without_a_display() {
    let first = forty_thieves("5", "show\nquit\n");
    assert_eq!(first, forty_thieves("5", "show\nquit\n"));
    assert_eq!(
        first.matches("Forty Thieves · Deal 5 · Moves 0\n").count(),
        2
    );
    assert!(first.contains("F7=- F8=-\n"));
    assert!(first.contains("\n10:"));
}
