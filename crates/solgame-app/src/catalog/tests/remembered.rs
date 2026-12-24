use super::super::remembered::Shown;
use super::*;

const NARROW: Shown = Shown {
    favorites: false,
    recent: false,
    beginners: false,
    family: Some(Family::Klondike),
    status: Some(PlayStatus::NotWon),
    decks: Some(2),
    difficulty: None,
    sort: Sort::Name,
};

#[test]
fn the_file_keeps_every_choice() {
    let picker = Catalog::new(SpecGame::DRAW_ONE);
    let read = |shown: Shown| Shown::parse(&shown.encode(), &picker.families);
    assert_eq!(read(NARROW), NARROW);
    for &family in &picker.families {
        let shown = Shown {
            family: Some(family),
            favorites: true,
            recent: true,
            ..Shown::default()
        };
        assert_eq!(read(shown), shown);
    }
    for (status, sort) in PlayStatus::ALL.into_iter().zip(Sort::ALL) {
        let shown = Shown {
            status: Some(status),
            beginners: true,
            difficulty: Some(Difficulty::Hard),
            sort,
            ..Shown::default()
        };
        assert_eq!(read(shown), shown);
    }
}

#[test]
fn unknown_choices_in_the_file_show_all_games() {
    let picker = Catalog::new(SpecGame::DRAW_ONE);
    for text in [
        "",
        "rubbish",
        "group=Nothing\nstatus=Lost\ndecks=77\ndifficulty=\nsort=Size\nrecent=yes",
    ] {
        assert_eq!(Shown::parse(text, &picker.families), Shown::default());
    }
}

#[test]
fn a_remembered_filter_is_in_force_at_once_and_keeps_the_game() {
    let mut picker = Catalog::new(SpecGame::DRAW_ONE);
    let double = picker
        .games
        .iter()
        .rposition(|v| v.spec().decks == 2 && v.metadata().family == Family::Klondike)
        .unwrap();
    picker.select(double);
    let shown = Shown {
        status: None,
        ..NARROW
    };
    picker.set_shown(shown);
    assert_eq!(picker.shown(), shown);
    assert_eq!(picker.selected, double);
    assert!(picker.active(picker.rail_index));
    assert!(picker.rail_index >= FIRST_FAMILY);
    assert!(!picker.matches.is_empty() && picker.matches.len() < picker.games.len());
}

#[test]
fn one_step_shows_all_games_again() {
    let mut picker = Catalog::new(SpecGame::DRAW_ONE);
    assert!(!picker.narrowed());
    picker.sort = Sort::Name;
    assert!(!picker.narrowed(), "the order hides nothing");
    picker.set_shown(NARROW);
    picker.query = "xyzzy".into();
    picker.rebuild();
    assert!(picker.matches.is_empty() && picker.narrowed());
    picker.show_all();
    assert!(!picker.narrowed());
    assert_eq!(picker.matches.len(), picker.games.len());
    assert_eq!(picker.sort, Sort::Name);
}

#[test]
fn the_button_for_all_games_has_its_own_space() {
    for size in [(1000., 685.), (1600., 1065.), (640., 360.), (720., 1100.)] {
        let mut picker = Catalog::new(SpecGame::DRAW_ONE);
        picker.resize(Frame::new(size.into()));
        picker.set_shown(NARROW);
        for query in ["", "xyzzy"] {
            picker.query = query.into();
            picker.rebuild();
            let button = picker.show_all_button();
            for other in [PREV, NEXT, START, BACK, STAR, RULES_BUTTON, OWN_RULES] {
                let other = picker.layout.control(other);
                assert!(!button.overlaps(&other), "{size:?} {query:?}");
            }
            assert!(!button.overlaps(&picker.layout.chip(0)));
            for i in 0..picker.visible().count() {
                assert!(!button.overlaps(&picker.layout.row(i)), "{size:?}");
            }
        }
    }
}

#[test]
fn all_games_go_back_to_the_current_game_that_a_filter_hid() {
    let current = SpecGame::DRAW_THREE;
    for status in [None, Some(PlayStatus::InProgress)] {
        let mut picker = Catalog::new(current);
        picker.start_with(Shown { status, ..NARROW });
        assert_eq!(picker.matches.is_empty(), status.is_some());
        picker.show_all();
        assert_eq!(picker.games[picker.selected], current);
    }
    // A game the player went to stays.
    let mut picker = Catalog::new(current);
    picker.start_with(Shown {
        status: None,
        ..NARROW
    });
    picker.step(true);
    let chosen = picker.selected;
    picker.show_all();
    assert_eq!(picker.selected, chosen);
}
