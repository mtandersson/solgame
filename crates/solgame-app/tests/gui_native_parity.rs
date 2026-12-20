//! The native desktop tables (Klondike family and FreeCell family; Spider's table lives in the binary crate)
//! must offer exactly the moves the headless engine allows.
//!
//! At every position along a deterministic play-through, every click gesture
//! the table accepts (select a card or pile, then a destination, or press the
//! stock) is tried on a freshly replayed table. The boards they produce must
//! be exactly the boards of the engine's legal actions: a gesture that gives
//! a board the engine does not allow is a controller bug, and a legal action
//! no gesture can reach is a move the window cannot play.
use solgame_app::board::Zone;

// The Spider table lives in the binary crate (it feeds the sweep animation).
// Compile the real file here; the two window-only hooks it calls are no-ops.
#[allow(dead_code, unused_imports)]
#[path = "../src/spider_table.rs"]
mod spider_table;
mod run_clear {
    pub fn clear() {}
    pub fn queue(
        _: Vec<(solgame_core::Card, macroquad::prelude::Rect)>,
        _: macroquad::prelude::Rect,
        _: f64,
    ) {
    }
}
mod art {
    pub fn text_width(text: &str, size: f32) -> f32 {
        text.len() as f32 * size * 0.5
    }
}
use solgame_app::{
    freecell_table::FreeTable,
    pyramid_board::{self, PyramidTable},
    table::Table,
};
use solgame_core::engine::{registry, Game as _, Outcome, RuleGame, ZoneId};
use solgame_core::{freecell::Profile as FreeProfile, DrawProfile, Suit};
use spider_table::SpiderTable;

type Board = (Vec<Vec<(String, bool)>>, usize, Outcome);

fn board(game: &RuleGame) -> Board {
    let zones = (0..game.spec().zones.len())
        .map(|z| {
            game.zone(ZoneId(z as u16))
                .iter()
                .map(|c| (format!("{:?}", c.card), c.face_up))
                .collect()
        })
        .collect();
    (zones, game.move_count(), game.outcome())
}

trait Gui {
    type S: Copy + std::fmt::Debug;
    fn rules(&self) -> &RuleGame;
    /// Every one- or two-click gesture worth trying on the current board.
    fn gestures(&self) -> Vec<Vec<Self::S>>;
    fn tap(&mut self, spot: Self::S);
}

impl Gui for Table {
    type S = solgame_app::table::Spot;
    fn rules(&self) -> &RuleGame {
        self.game.rules()
    }
    fn gestures(&self) -> Vec<Vec<Self::S>> {
        use solgame_app::table::Spot::*;
        let mut sources = vec![Waste];
        sources.extend(Suit::ALL.map(Base));
        let mut dests: Vec<_> = Suit::ALL.map(Base).to_vec();
        for c in 0..7 {
            sources.extend((0..self.game.column(c).len()).map(|i| Column(c, i)));
            dests.push(Column(c, 0));
        }
        let mut all = vec![vec![Stock]];
        for &s in &sources {
            all.extend(dests.iter().map(|&d| vec![s, d]));
        }
        all
    }
    fn tap(&mut self, spot: Self::S) {
        self.activate(spot);
    }
}

impl Gui for FreeTable {
    type S = solgame_app::freecell_table::Spot;
    fn rules(&self) -> &RuleGame {
        self.game.rules()
    }
    fn gestures(&self) -> Vec<Vec<Self::S>> {
        use solgame_app::freecell_table::Spot;
        let mut sources = Vec::new();
        let mut dests: Vec<_> = Suit::ALL.map(|s| Spot(Zone::Foundation(s), 0)).to_vec();
        for (i, _) in self.game.cells().iter().enumerate() {
            sources.push(Spot(Zone::Cell(i), 0));
            dests.push(Spot(Zone::Cell(i), 0));
        }
        for (c, cards) in self.game.columns().iter().enumerate() {
            sources.extend((0..cards.len()).map(|i| Spot(Zone::Column(c), i)));
            dests.push(Spot(Zone::Column(c), 0));
        }
        sources
            .iter()
            .flat_map(|&s| dests.iter().map(move |&d| vec![s, d]))
            .collect()
    }
    fn tap(&mut self, spot: Self::S) {
        self.activate(spot);
    }
}

impl Gui for SpiderTable {
    type S = spider_table::Spot;
    fn rules(&self) -> &RuleGame {
        self.game.rules()
    }
    fn gestures(&self) -> Vec<Vec<Self::S>> {
        use spider_table::Spot;
        let mut all = vec![vec![Spot(Zone::Stock, 0)]];
        let columns = self.game.columns();
        for (c, cards) in columns.iter().enumerate() {
            for i in 0..cards.len() {
                for d in 0..columns.len() {
                    all.push(vec![Spot(Zone::Column(c), i), Spot(Zone::Column(d), 0)]);
                }
            }
        }
        all
    }
    fn tap(&mut self, spot: Self::S) {
        self.activate(spot);
    }
}

impl Gui for PyramidTable {
    type S = pyramid_board::Spot;
    fn rules(&self) -> &RuleGame {
        PyramidTable::rules(self)
    }
    fn gestures(&self) -> Vec<Vec<Self::S>> {
        let spots: Vec<_> = pyramid_board::tiles(&self.view())
            .filter(|t| t.interactive)
            .map(|t| t.spot)
            .collect();
        let mut all: Vec<Vec<Self::S>> = spots.iter().map(|&s| vec![s]).collect();
        for &a in &spots {
            all.extend(spots.iter().map(|&b| vec![a, b]));
        }
        all
    }
    fn tap(&mut self, spot: Self::S) {
        self.activate(spot);
    }
}

fn replay<G: Gui>(make: &dyn Fn() -> G, prefix: &[Vec<G::S>]) -> G {
    let mut gui = make();
    for gesture in prefix {
        for &spot in gesture {
            gui.tap(spot);
        }
    }
    gui
}

fn unique(mut boards: Vec<Board>) -> Vec<Board> {
    let mut out: Vec<Board> = Vec::new();
    for b in boards.drain(..) {
        if !out.contains(&b) {
            out.push(b);
        }
    }
    out
}

fn check<G: Gui>(label: &str, make: &dyn Fn() -> G, steps: usize, problems: &mut Vec<String>) {
    let start = make();
    let id = start.rules().spec().id.as_str().to_owned();
    let seed = start.rules().seed();
    let mut head = registry::lookup_str(&id).unwrap().start(seed).unwrap();
    let mut prefix: Vec<Vec<G::S>> = Vec::new();
    if board(start.rules()) != board(&head) {
        return problems.push(format!("{label}: initial deal differs from the engine"));
    }
    for step in 0..steps {
        let legal = head.legal_actions();
        if legal.is_empty() {
            break;
        }
        let engine: Vec<Board> = unique(
            legal
                .iter()
                .map(|&a| {
                    head.apply(a).unwrap();
                    let b = board(&head);
                    assert!(head.undo());
                    b
                })
                .collect(),
        );
        let here = replay(make, &prefix);
        let before = board(here.rules());
        if before != board(&head) {
            return problems.push(format!(
                "{label}: step {step}: replayed table drifted from engine"
            ));
        }
        let found_before = problems.len();
        let gestures = here.gestures();
        let mut reached: Vec<(Board, Vec<G::S>)> = Vec::new();
        for gesture in gestures {
            let mut gui = replay(make, &prefix);
            for &spot in &gesture {
                gui.tap(spot);
            }
            let after = board(gui.rules());
            // A gesture of two separate actions (e.g. draw, then a move) is not one engine move.
            if after != before
                && after.1 == before.1 + 1
                && !reached.iter().any(|(b, _)| *b == after)
            {
                reached.push((after, gesture));
            }
        }
        for (b, g) in &reached {
            if !engine.contains(b) {
                problems.push(format!(
                    "{label}: step {step}: gesture {g:?} reached a board the engine does not allow"
                ));
            }
        }
        for b in &engine {
            if !reached.iter().any(|(r, _)| r == b) {
                problems.push(format!(
                    "{label}: step {step}: an engine move (to move count {}) cannot be made by any click gesture",
                    b.1
                ));
            }
        }
        if problems.len() != found_before {
            return;
        }
        // Advance with a gesture that leads to a deterministic engine board.
        let pick = (step * 7 + seed as usize) % reached.len().max(1);
        let Some((target, gesture)) = reached.into_iter().nth(pick) else {
            break;
        };
        let action = legal
            .iter()
            .copied()
            .find(|&a| {
                head.apply(a).unwrap();
                let same = board(&head) == target;
                assert!(head.undo());
                same
            })
            .unwrap();
        head.apply(action).unwrap();
        prefix.push(gesture);
    }
}

#[test]
fn native_tables_offer_exactly_the_engine_moves() {
    let mut problems = Vec::new();
    for seed in [5, 11] {
        check(
            &format!("klondike-draw1 seed {seed}"),
            &|| Table::new(seed),
            14,
            &mut problems,
        );
        check(
            &format!("klondike-draw3 seed {seed}"),
            &|| Table::with_draw_profile(seed, DrawProfile::Three),
            14,
            &mut problems,
        );
        check(
            &format!("thoughtful seed {seed}"),
            &|| Table::thoughtful(seed),
            10,
            &mut problems,
        );
        check(
            &format!("whitehead seed {seed}"),
            &|| Table::whitehead(seed),
            10,
            &mut problems,
        );
        check(
            &format!("easthaven seed {seed}"),
            &|| Table::easthaven(seed),
            10,
            &mut problems,
        );
        check(
            &format!("yukon seed {seed}"),
            &|| Table::yukon(seed),
            10,
            &mut problems,
        );
        check(
            &format!("russian seed {seed}"),
            &|| Table::russian(seed),
            10,
            &mut problems,
        );
        for (name, profile) in [
            ("freecell", FreeProfile::Classic),
            ("bakers", FreeProfile::Bakers),
            ("eight-off", FreeProfile::EightOff),
            ("seahaven", FreeProfile::Seahaven),
        ] {
            check(
                &format!("{name} seed {seed}"),
                &|| FreeTable::with_profile(seed, profile),
                10,
                &mut problems,
            );
        }
    }
    for seed in [5, 11] {
        for (name, profile) in [
            (
                "spider-1suit",
                solgame_app::spider_game::SpiderProfile::OneSuit,
            ),
            (
                "spider-2suit",
                solgame_app::spider_game::SpiderProfile::TwoSuit,
            ),
            (
                "spider-4suit",
                solgame_app::spider_game::SpiderProfile::FourSuit,
            ),
            (
                "spiderette",
                solgame_app::spider_game::SpiderProfile::Spiderette,
            ),
        ] {
            check(
                &format!("{name} seed {seed}"),
                &|| SpiderTable::with_profile(seed, profile),
                10,
                &mut problems,
            );
        }
        check(
            &format!("pyramid seed {seed}"),
            &|| PyramidTable::new(seed),
            14,
            &mut problems,
        );
    }
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems.join("\n")
    );
}
