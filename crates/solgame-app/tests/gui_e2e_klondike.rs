//! Compares a deal played in the real window with the headless engine.
//!
//! `scripts/gui_klondike_keys.py` types a headless replay into the running
//! `solgame` window (under Xvfb) and presses F11 to save. This test replays the
//! same tokens through the headless `Session` and checks that the saved game
//! shows the identical board. It needs a live window, so it only runs when
//! SOLGAME_E2E_SAVE (the save file) and SOLGAME_E2E_TOKENS are set:
//!
//!   SOLGAME_E2E_SAVE=$XDG_DATA_HOME/solgame/checkpoint.bin \
//!   SOLGAME_E2E_TOKENS=tokens.txt cargo test -p solgame-app --test gui_e2e_klondike -- --ignored
use solgame_app::resume::Store;
use solgame_app::session::{
    Command, Destination, DrawProfile, Session, Snapshot, Source, Suit, VisibleCard,
};
use solgame_core::engine::{Game as _, ZoneRole};

fn suit(s: &str) -> Option<Suit> {
    Suit::ALL
        .into_iter()
        .find(|x| format!("{x:?}").starts_with(s))
}

fn command(token: &str, session: &Session) -> Command {
    if token == "D" {
        return Command::Draw;
    }
    let (src, dst) = token.split_once('>').unwrap();
    let from = if src == "W" {
        Source::Waste
    } else if let Some(s) = suit(src) {
        Source::Foundation(s)
    } else {
        let (col, pos) = src
            .split_once('.')
            .map_or((src, None), |(c, p)| (c, Some(p)));
        let column = col.parse::<usize>().unwrap() - 1;
        let index = match pos {
            Some(p) => p.parse::<usize>().unwrap() - 1,
            None => session.snapshot().columns[column].len() - 1,
        };
        Source::Tableau { column, index }
    };
    let to = suit(dst)
        .map(Destination::Foundation)
        .unwrap_or_else(|| Destination::Tableau(dst.parse::<usize>().unwrap() - 1));
    Command::Move { from, to }
}

fn describe(s: &Snapshot) -> String {
    format!(
        "stock {} waste {:?} foundations {:?} columns {:?} moves {}",
        s.stock_count, s.waste_visible, s.foundations, s.columns, s.moves
    )
}

#[test]
#[ignore = "needs a live window; see the module docs"]
fn window_and_headless_klondike_boards_match() {
    let (Ok(save), Ok(tokens)) = (
        std::env::var("SOLGAME_E2E_SAVE"),
        std::env::var("SOLGAME_E2E_TOKENS"),
    ) else {
        eprintln!("skipped: set SOLGAME_E2E_SAVE and SOLGAME_E2E_TOKENS (see module docs)");
        return;
    };
    let Some(saved) = Store::new(save.into()).load().unwrap() else {
        panic!("no generic save from the window");
    };
    let seed = saved.deal.seed;
    let mut session = Session::new(seed, DrawProfile::One);
    for token in std::fs::read_to_string(tokens).unwrap().split_whitespace() {
        let cmd = command(token, &session);
        session
            .execute(cmd)
            .unwrap_or_else(|e| panic!("headless rejected {token}: {e:?}"));
    }
    let headless = session.snapshot();
    let window = saved.replay().unwrap();
    let spec = window.spec();
    let pile = |role| window.zone(spec.first_of(role).unwrap());
    assert_eq!(window.move_count(), headless.moves);
    assert_eq!(pile(ZoneRole::Stock).len(), headless.stock_count);
    // Draw 1 shows only the newest waste card; it and the pile's emptiness must agree.
    let waste: Vec<_> = pile(ZoneRole::Waste).iter().map(|c| c.card).collect();
    assert_eq!(
        &waste[waste.len().saturating_sub(headless.waste_visible.len())..],
        headless.waste_visible.as_slice(),
        "waste differs\nheadless: {}",
        describe(&headless)
    );
    assert_eq!(waste.is_empty(), headless.waste_visible.is_empty());
    for (i, zone) in spec.zones_of(ZoneRole::Foundation).into_iter().enumerate() {
        let cards = window.zone(zone);
        assert_eq!(cards.len(), headless.foundations[i].count);
        assert_eq!(cards.last().map(|c| c.card), headless.foundations[i].top);
    }
    for (c, zone) in spec.zones_of(ZoneRole::Tableau).into_iter().enumerate() {
        let cards: Vec<_> = window
            .zone(zone)
            .iter()
            .map(|t| {
                if t.face_up {
                    VisibleCard::FaceUp(t.card)
                } else {
                    VisibleCard::Hidden
                }
            })
            .collect();
        assert_eq!(
            cards,
            headless.columns[c],
            "column {} differs\nheadless: {}",
            c + 1,
            describe(&headless)
        );
    }
}
