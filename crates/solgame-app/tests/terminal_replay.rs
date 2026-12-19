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

fn golf(seed: &str, input: String) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_solgame-play"))
        .args(["--game", "golf", "--seed", seed])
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
fn golf_real_cli_replays_the_desktop_win_and_does_not_consume_redo_on_rejection() {
    let fixture = include_str!("../../solgame-core/tests/fixtures/golf-seed-0.replay");
    let mut script = "legal\n".to_owned();
    for token in fixture.split_whitespace() {
        if token == "D" {
            script.push_str("D\n");
        } else {
            script.push_str(&format!("play {}\n", token.parse::<usize>().unwrap() + 1));
        }
    }
    script.push_str("legal\nundo\n8\nshow\nredo\nlegal\nrestart\nquit\n");
    let output = golf("0", script);
    assert!(output.lines().any(
        |line| line.starts_with("Legal: ") && line.split_whitespace().any(|token| token == "D")
    ));
    assert_eq!(output.matches("Golf · Deal 0 · Moves 51 · WON").count(), 2);
    assert_eq!(output.matches("Golf · Deal 0 · Moves 50\n").count(), 3);
    assert_eq!(output.matches("Golf · Deal 0 · Moves 0\n").count(), 2);
    assert_eq!(output.matches("Rejected: InvalidColumn").count(), 1);
    assert!(!output.contains("Unknown command"));
}

#[test]
fn golf_seed_five_is_stable_and_does_not_print_the_stock_order() {
    let input = "show\nlegal\ndraw\nundo\nredo\nquit\n";
    let output = golf("5", input.into());
    assert_eq!(output, golf("5", input.into()));
    assert_eq!(output.matches("Golf · Deal 5 · Moves 0\n").count(), 3);
    assert_eq!(output.matches("Golf · Deal 5 · Moves 1\n").count(), 2);
    assert!(output.contains("\n7:"));
    for line in output.lines().filter(|line| line.starts_with("Stock: ")) {
        let (stock, waste) = line
            .strip_prefix("Stock: ")
            .unwrap()
            .split_once(" | Waste: ")
            .unwrap();
        assert!(stock.parse::<usize>().is_ok());
        assert_eq!(waste.split_whitespace().count(), 1);
    }
    let help = Command::new(env!("CARGO_BIN_EXE_solgame-play"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success() && String::from_utf8(help.stdout).unwrap().contains("|golf]"));
}

fn generic_terminal(id: &str, seed: u64, input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_solgame-play"))
        .args(["--game-id", id, "--seed", &seed.to_string()])
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let input = input.to_owned();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()).unwrap());
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

fn generic_replay_action(id: &str, predicate: impl Fn(solgame_core::engine::Action) -> bool) {
    use solgame_core::engine::{registry, Action, Game as _};
    let entry = registry::lookup_str(id).unwrap();
    let (seed, game, index, action) = (0..100)
        .find_map(|seed| {
            let game = entry.start(seed).unwrap();
            let (index, action) = game
                .legal_actions()
                .into_iter()
                .enumerate()
                .find(|&(_, action)| predicate(action))?;
            Some((seed, game, index + 1, action))
        })
        .expect("a seeded deal must expose the action");
    let script = format!("play {index}\nlegal\nplay {index}\nplay {index}\nundo\n999999\nredo\nlegal\nrestart\nplay {index}\nquit\n");
    let stdout = generic_terminal(id, seed, &script);
    let initial = format!("{id} · Deal {seed} · Moves 0\n");
    let moved = format!("{id} · Deal {seed} · Moves 1\n");
    assert_eq!(stdout.matches(&initial).count(), 3);
    assert_eq!(stdout.matches(&moved).count(), 2);
    assert_eq!(
        stdout
            .matches("Rejected: No such current legal choice.")
            .count(),
        4
    );
    let label = match action {
        Action::Move { from, to, count } => format!(
            "{index}: move Z{} > Z{} ({count})",
            from.index(),
            to.index()
        ),
        Action::Pair(a, b) => format!("{index}: pair Z{} + Z{}", a.index(), b.index()),
        _ => unreachable!("fixture covers move and pair"),
    };
    assert!(stdout.lines().any(|line| line == label), "{stdout}");
    let stocks: Vec<_> = stdout
        .lines()
        .filter(|line| line.starts_with('Z') && line.contains(" stock ["))
        .collect();
    assert_eq!(stocks.len(), 5);
    assert!(stocks.iter().all(|line| line.ends_with(']')));
    let mut expected = game;
    expected.apply(action).unwrap();
    for z in expected
        .view()
        .zones
        .iter()
        .filter(|z| !z.cards.is_empty())
        .take(3)
    {
        let header = format!("Z{} {} [{}]", z.id.index(), z.name, z.cards.len());
        assert!(stdout.lines().any(|line| line.starts_with(&header)));
    }
}

#[test]
fn generic_registry_discovery_and_tripeaks_move_use_the_real_binary() {
    use solgame_core::engine::Action;
    let output = Command::new(env!("CARGO_BIN_EXE_solgame-play"))
        .arg("--list-games")
        .output()
        .unwrap();
    assert!(output.status.success());
    let list = String::from_utf8(output.stdout).unwrap();
    assert!(list
        .lines()
        .any(|line| line.starts_with("tripeaks-non-wrapping\t")));
    assert!(list
        .lines()
        .any(|line| line.starts_with("pyramid-single-pass\t")));
    generic_replay_action("tripeaks-non-wrapping", |action| {
        matches!(action, Action::Move { .. })
    });
}

#[test]
fn generic_pyramid_pair_preserves_redo_and_redacts_stock() {
    use solgame_core::engine::Action;
    generic_replay_action("pyramid-single-pass", |action| {
        matches!(action, Action::Pair(..))
    });
}

#[test]
fn generic_klondike_projects_a_hidden_tableau_without_card_identities() {
    let output = generic_terminal("klondike-draw1", 5, "legal\nquit\n");
    let hidden: usize = output
        .lines()
        .filter(|line| line.starts_with('Z'))
        .map(|line| {
            line.split_whitespace()
                .filter(|&token| token == "##")
                .count()
        })
        .sum();
    assert_eq!(
        hidden, 21,
        "only covered tableau cards are redacted; stock is count-only"
    );
    let stock = output
        .lines()
        .find(|line| line.starts_with('Z') && line.contains(" stock ["))
        .unwrap();
    assert!(stock.ends_with("[24]"));
    for line in output.lines().skip_while(|line| *line != "Legal:").skip(1) {
        assert!(!line.contains("##"));
        assert!(!line.contains("card-"));
    }
}
