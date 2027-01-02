//! Real X11 input on an isolated display. See docs/linux-playtest.md.
#![cfg(all(target_os = "linux", feature = "window"))]

use macroquad::prelude::Vec2;
use solgame_app::{board::BoardLayout, generic_board::GenericBoard, pyramid_board, resume::Store};
use solgame_core::engine::{
    assist, registry, save::SaveGame, Action, Game as _, RuleGame, ZoneRole,
};
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    thread::sleep,
    time::Duration,
};

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_some() {
            return;
        }
        let _ = Command::new("kill")
            .args(["-TERM", &self.0.id().to_string()])
            .status();
        for _ in 0..20 {
            if self.0.try_wait().ok().flatten().is_some() {
                return;
            }
            wait(20);
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Window {
    display: String,
    _app: Process,
    _server: Process,
}

fn wait(ms: u64) {
    sleep(Duration::from_millis(ms));
}

impl Window {
    fn launch(root: &std::path::Path) -> Self {
        let mut server = Process(
            Command::new("Xvfb")
                .args([
                    "-displayfd",
                    "1",
                    "-screen",
                    "0",
                    "1280x900x24",
                    "-nolisten",
                    "tcp",
                    // Solgame asks for the display before it opens its window. When
                    // that was the only client, Xvfb would start over and then die,
                    // as nobody reads the display number a second time.
                    "-noreset",
                ])
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let number = BufReader::new(server.0.stdout.take().unwrap())
            .lines()
            .next()
            .unwrap()
            .unwrap()
            .parse::<u32>()
            .unwrap();
        let display = format!(":{number}");
        let app = Process(
            Command::new(env!("CARGO_BIN_EXE_solgame"))
                .args(["--seed", "99", "--reduced-motion"])
                .env("DISPLAY", &display)
                .env_remove("WAYLAND_DISPLAY")
                .env("LIBGL_ALWAYS_SOFTWARE", "1")
                .env("XDG_DATA_HOME", root)
                .env("XDG_CONFIG_HOME", root)
                .spawn()
                .unwrap(),
        );
        let w = Self {
            display,
            _app: app,
            _server: server,
        };
        w.input("search --sync --onlyvisible --name Solgame windowfocus windowsize 1000 685");
        // Xvfb can show the window before software rendering finishes its first frame.
        // Both F12 presses must reach separate frames to open and confirm Continue.
        wait(2000);
        w.input("key F12");
        w.input("key F12");
        wait(400);
        w
    }
    fn input(&self, args: &str) {
        assert!(
            Command::new("timeout")
                .args(["15", "xdotool"])
                .args(args.split_whitespace())
                .env("DISPLAY", &self.display)
                .status()
                .unwrap()
                .success(),
            "{args}"
        );
        wait(220);
    }
    fn point(&self, p: Vec2, gesture: &str) {
        self.input(&format!(
            "search --onlyvisible --name Solgame mousemove --window %1 {} {} {gesture}",
            p.x as i32, p.y as i32
        ));
    }
    fn drag(&self, from: Vec2, to: Vec2) {
        self.point(from, "mousedown 1");
        self.point(to, "sleep 0.15 mouseup 1");
    }
}

fn top(game: &RuleGame, layout: BoardLayout, c: usize) -> Vec2 {
    let zone = game.spec().zones_of(ZoneRole::Tableau)[c];
    GenericBoard::new(game, layout)
        .card_rects(game, zone)
        .last()
        .unwrap()
        .center()
}

fn run(id: &str, seed: u64, play: impl FnOnce(&Window, &mut RuleGame)) {
    with_input(id, seed, "", play)
}
fn with_input(id: &str, seed: u64, options: &str, play: impl FnOnce(&Window, &mut RuleGame)) {
    let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "solgame-e2e-{id}-{seed}-{:?}-{}",
        std::thread::current().id(),
        std::process::id()
    ));
    std::fs::create_dir(&root).unwrap();
    eprintln!("{id} seed {seed} in {}", root.display());
    let store = Store::new(root.join("solgame/checkpoint.bin"));
    let mut expected = registry::lookup_str(id).unwrap().start(seed).unwrap();
    let initial = SaveGame {
        deal: expected.deal_id(),
        attempt: vec![1; 28],
        elapsed_ms: 0,
        standard_score: false,
        actions: Vec::new(),
    };
    store.save_generic(&initial).unwrap();
    std::fs::write(root.join("solgame/appearance.conf"), options).unwrap();
    let w = Window::launch(&root);
    play(&w, &mut expected);
    w.input("key F11");
    w.input("key F11");
    wait(400);
    let Some(save) = store.load().unwrap() else {
        panic!("no window save")
    };
    assert_eq!(save.deal, initial.deal);
    let actual = save.replay().unwrap();
    assert!(expected.move_count() > 0);
    assert_eq!(
        actual.move_count(),
        expected.move_count(),
        "{id} saved {:?}",
        save.actions
    );
    assert_eq!(actual.outcome(), expected.outcome());
    for i in 0..expected.spec().zones.len() {
        let zone = solgame_core::engine::ZoneId(i as u16);
        assert_eq!(actual.zone(zone), expected.zone(zone), "{id} zone {i}");
    }
    drop(w);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "requires Xvfb and xdotool"]
fn freecell() {
    // First three moves of the core's fixtures/freecell-seed-5.moves, using three gestures.
    run("freecell", 5, |w, g| {
        let columns = g.spec().zones_of(ZoneRole::Tableau);
        let from = columns[3];
        let layout = BoardLayout::FREECELL;
        w.drag(top(g, layout, 3), top(g, layout, 0));
        g.apply(Action::Move {
            from,
            to: columns[0],
            count: 1,
        })
        .unwrap();
        w.point(top(g, layout, 3), "click 1");
        w.point(
            layout
                .slot(solgame_app::board::Zone::Cell(0))
                .unwrap()
                .center(),
            "click 1",
        );
        g.apply(Action::Move {
            from,
            to: g.spec().zones_of(ZoneRole::Cell)[0],
            count: 1,
        })
        .unwrap();
        w.point(top(g, layout, 3), "click 3");
        g.apply(assist::foundation_action(g, from).unwrap())
            .unwrap();
    })
}

#[test]
#[ignore = "requires Xvfb and xdotool"]
fn spider() {
    run("spider-1suit", 1, |w, g| {
        let columns = g.spec().zones_of(ZoneRole::Tableau);
        for token in include_str!("fixtures/spider-auto-1suit.replay")
            .lines()
            .nth(1)
            .unwrap()
            .split_whitespace()
            .take(6)
        {
            if token == "D" {
                w.point(
                    BoardLayout::SPIDER
                        .slot(solgame_app::board::Zone::Stock)
                        .unwrap()
                        .center(),
                    "click 1",
                );
                g.apply(Action::DealRow).unwrap();
                continue;
            }
            let [a, index, b]: [usize; 3] = token
                .split('/')
                .map(|s| s.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let from = columns[a];
            let rects = GenericBoard::new(g, BoardLayout::SPIDER).card_rects(g, from);
            let mut source = rects[index].center();
            source.y = rects[index].y + 5.;
            w.drag(source, top(g, BoardLayout::SPIDER, b));
            g.apply(Action::Move {
                from,
                to: columns[b],
                count: (g.zone(from).len() - index) as u8,
            })
            .unwrap();
        }
    })
}

#[test]
#[ignore = "requires Xvfb and xdotool"]
fn pyramid() {
    run("pyramid-single-pass", 5, |w, g| {
        w.point(pyramid_board::stock_rect().center(), "click 1");
        g.apply(Action::Draw).unwrap();
        w.input("key d");
        g.apply(Action::Draw).unwrap();
    })
}

#[test]
#[ignore = "requires Xvfb and xdotool"]
fn golf() {
    run("golf-non-wrapping", 0, |w, g| {
        let from = g.spec().zones_of(ZoneRole::Tableau)[5];
        let mv = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a,Action::Move{from:z,..} if *z==from))
            .unwrap();
        w.point(top(g, BoardLayout::KLONDIKE, 5), "click 1");
        g.apply(mv).unwrap();
        w.input("key d");
        g.apply(Action::Draw).unwrap();
        let columns = g.spec().zones_of(ZoneRole::Tableau);
        let (mv, from) = loop {
            let play = g.legal_actions().into_iter().find_map(|a| match a {
                Action::Move { from, .. } => Some((a, from)),
                _ => None,
            });
            if let Some(play) = play {
                break play;
            }
            w.input("key d");
            g.apply(Action::Draw).unwrap();
        };
        let column = columns.iter().position(|&zone| zone == from).unwrap();
        let waste = g.spec().first_of(ZoneRole::Waste).unwrap();
        let waste = GenericBoard::new(g, BoardLayout::KLONDIKE)
            .card_rects(g, waste)
            .last()
            .unwrap()
            .center();
        w.drag(top(g, BoardLayout::KLONDIKE, column), waste);
        g.apply(mv).unwrap();
    })
}

#[test]
#[ignore = "requires Xvfb and xdotool"]
fn forty_thieves() {
    run("forty-thieves", 33, |w, g| {
        let columns = g.spec().zones_of(ZoneRole::Tableau);
        let mv=g.legal_actions().into_iter().find(|a|matches!(a,Action::Move{from,to,count:1} if columns.contains(from)&&columns.contains(to))).unwrap();
        let Action::Move { from, to, .. } = mv else {
            unreachable!()
        };
        let point = |z| {
            top(
                g,
                BoardLayout::FORTY_THIEVES,
                columns.iter().position(|&id| id == z).unwrap(),
            )
        };
        w.drag(point(from), point(to));
        g.apply(mv).unwrap();
        w.input("key d");
        g.apply(Action::Draw).unwrap();
    })
}

#[test]
#[ignore = "requires Xvfb and xdotool"]
fn klondike_double_click() {
    run("klondike-draw1", 36, |w, g| {
        let from = g.spec().zones_of(ZoneRole::Tableau)[5];
        w.point(
            top(g, BoardLayout::KLONDIKE, 5),
            "click --repeat 2 --delay 120 1",
        );
        g.apply(assist::foundation_action(g, from).unwrap())
            .unwrap();
    })
}

#[test]
#[ignore = "requires Xvfb and xdotool"]
fn whitehead_help_preserves_deal() {
    run("whitehead", 5, |w, g| {
        w.input("key d");
        g.apply(Action::Draw).unwrap();
        w.input("key F1");
        // Inside the panel, directly over the stock.
        w.point(Vec2::new(120., 180.), "mousedown 1 sleep 0.1 mouseup 1");
        for key in ["End", "Home", "Tab", "Tab", "Escape", "F1", "F1", "d"] {
            w.input(&format!("key {key}"));
        }
        g.apply(Action::Draw).unwrap();
    })
}

#[test]
#[ignore = "requires Xvfb and xdotool"]
fn peek_keeps_the_selected_freecell_card() {
    run("freecell", 5, |w, g| {
        let columns = g.spec().zones_of(ZoneRole::Tableau);
        let layout = BoardLayout::FREECELL;
        let from = columns[3];
        let first_band = GenericBoard::new(g, layout).card_rects(g, from)[0];
        w.point(top(g, layout, 3), "click 1");
        w.point(
            Vec2::new(first_band.center().x, first_band.y + 6.),
            "keydown Control_L sleep 0.1 click 3 sleep 0.1 keyup Control_L",
        );
        // If inspection did not consume this click, the selected card
        // would be moved into a free cell.
        w.point(
            layout
                .slot(solgame_app::board::Zone::Cell(0))
                .unwrap()
                .center(),
            "click 1",
        );
        w.input("key v");
        w.input("key Right");
        w.input("key Escape");
        w.point(top(g, layout, 0), "click 1");
        g.apply(Action::Move {
            from,
            to: columns[0],
            count: 1,
        })
        .unwrap();
    })
}

#[test]
#[ignore = "requires Xvfb and xdotool"]
fn practice_preserves_live_attempt() {
    run("whitehead", 5, |w, g| {
        w.input("key d");
        g.apply(Action::Draw).unwrap();
        for key in [
            "b", "Right", "space", "r", "Right", "Escape", "d", "Escape", "d",
        ] {
            w.input(&format!("key {key}"));
        }
        g.apply(Action::Draw).unwrap();
    })
}

#[test]
#[ignore = "requires Xvfb and xdotool"]
fn input_styles() {
    with_input("klondike-draw1", 5, "single=on\ninput=click\n", |w, g| {
        let columns = g.spec().zones_of(ZoneRole::Tableau);
        // This would be a legal transfer in the default mode.
        w.drag(
            top(g, BoardLayout::KLONDIKE, 0),
            top(g, BoardLayout::KLONDIKE, 4),
        );
        for col in [2, 3] {
            w.point(
                top(g, BoardLayout::KLONDIKE, col),
                if col == 2 {
                    "click --repeat 2 --delay 100 1"
                } else {
                    "click 1"
                },
            );
            g.apply(assist::foundation_action(g, columns[col]).unwrap())
                .unwrap();
        }
    });
    for mode in ["drag", "click"] {
        with_input(
            "freecell",
            5,
            &format!("single=on\ninput={mode}\n"),
            |w, g| {
                let cols = g.spec().zones_of(ZoneRole::Tableau);
                let from = top(g, BoardLayout::FREECELL, 3);
                let to = top(g, BoardLayout::FREECELL, 0);
                w.point(from, "click 1");
                w.point(to, "click 1");
                if mode == "drag" {
                    w.drag(from, to);
                }
                g.apply(Action::Move {
                    from: cols[3],
                    count: 1,
                    to: cols[0],
                })
                .unwrap();
            },
        )
    }
}

#[test]
#[ignore = "requires Xvfb and xdotool"]
fn checkpoint_cancel_returns_keyboard_focus_without_drawing_from_stock() {
    run("klondike-draw1", 5, |w, g| {
        w.input("key F11");
        let stock = g.spec().first_of(ZoneRole::Stock).unwrap();
        let point = GenericBoard::new(g, BoardLayout::KLONDIKE)
            .slot(stock)
            .unwrap()
            .center();
        w.point(point, "mousedown 1 sleep 0.1 mouseup 1");
        w.input("key d");
        g.apply(Action::Draw).unwrap();
    })
}
