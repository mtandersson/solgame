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
