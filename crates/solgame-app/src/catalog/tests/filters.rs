use super::*;

const SIZES: [Vec2; 5] = [
    vec2(1000., 685.),
    vec2(1600., 1065.),
    vec2(640., 360.),
    vec2(640., 480.),
    vec2(720., 1100.),
];

fn ids(picker: &Catalog) -> Vec<&'static str> {
    let id = |&i: &usize| picker.games[i].spec().id.as_str();
    picker.matches.iter().map(id).collect()
}

fn group(picker: &Catalog, family: Family) -> usize {
    FIRST_FAMILY + picker.families.iter().position(|&f| f == family).unwrap()
}

#[test]
fn every_game_is_in_one_named_group() {
    let picker = Catalog::new(SpecGame::DRAW_ONE);
    let grouped: usize = (FIRST_FAMILY..picker.filter_count())
        .map(|i| picker.category(i).1)
        .sum();
    assert_eq!(grouped, picker.games.len());
    assert_eq!(picker.category(picker.filter_count() - 1).0, "Other");
}

#[test]
fn every_filter_has_its_own_space_in_both_layouts() {
    for size in SIZES {
        let mut picker = Catalog::new(SpecGame::DRAW_ONE);
        picker.resize(Frame::new(size));
        let layout = picker.layout;
        let filters: Vec<_> = picker
            .rail_entries()
            .map(|(_, r)| r)
            .chain(picker.rail_pager().into_iter().flatten())
            .chain((0..STATUS_CHIPS).map(|i| layout.chip(i)))
            .chain([DECKS, DIFFICULTY].map(|r| layout.control(r)))
            .collect();
        for (i, rect) in filters.iter().enumerate() {
            for other in &filters[i + 1..] {
                assert!(!rect.overlaps(other), "{size:?}: {rect:?} {other:?}");
            }
            for control in [GALLERY, FILTER, SORT, SURPRISE, BACK] {
                assert!(
                    !rect.overlaps(&layout.control(control)),
                    "{size:?}: {rect:?}"
                );
            }
            assert!(rect.right() <= 974. + layout.lower_right().x);
            assert!(rect.bottom() < 554. + layout.lower_left().y);
        }
    }
}

#[test]
fn every_group_can_be_reached_by_keyboard_pager_and_wheel() {
    for size in SIZES {
        let mut picker = Catalog::new(SpecGame::DRAW_ONE);
        picker.resize(Frame::new(size));
        let on_screen = |picker: &Catalog| -> Vec<usize> {
            picker.rail_entries().map(|(entry, _)| entry).collect()
        };
        let all: Vec<_> = (0..picker.filter_count()).collect();
        for entry in all.iter().chain(all.iter().rev()) {
            picker.choose_filter(*entry);
            assert!(on_screen(&picker).contains(entry), "{size:?}: {entry}");
        }
        let Some([earlier, later]) = picker.rail_pager() else {
            assert_eq!(on_screen(&picker), all);
            continue;
        };
        for wheel in [false, true] {
            let mut seen = on_screen(&picker);
            assert_eq!(picker.rail_more(), [false, true]);
            while picker.rail_more()[1] {
                if wheel {
                    assert!(picker.scroll_rail(picker.layout.rail(0).center(), -1.));
                } else {
                    assert!(picker.page_rail(later.center()));
                }
                seen.extend(on_screen(&picker));
            }
            assert!(all.iter().all(|entry| seen.contains(entry)), "{size:?}");
            while picker.rail_more()[0] {
                assert!(picker.page_rail(earlier.center()));
            }
        }
        // Looking through the groups does not choose one.
        assert!(picker.active(0));
        assert!(!picker.page_rail(picker.layout.rail(0).center()));
        assert!(!picker.scroll_rail(picker.layout.row(0).center(), -1.));
    }
}

#[test]
fn resizing_keeps_the_chosen_group_on_screen() {
    let mut picker = Catalog::new(SpecGame::DRAW_ONE);
    let last = picker.filter_count() - 1;
    picker.choose_filter(last);
    for size in SIZES {
        picker.resize(Frame::new(size));
        assert!(picker.rail_entries().any(|(entry, _)| entry == last));
    }
}

#[test]
fn decks_and_difficulty_combine_with_group_search_status_and_favorites() {
    let mut picker = Catalog::new(SpecGame::DRAW_ONE);
    picker.stats = Some(Ok(Summary::default()));
    picker.choose_filter(group(&picker, Family::Spider));
    let spiders = picker.matches.len();
    picker.cycle_decks();
    picker.cycle_decks();
    assert_eq!(picker.decks_label(), "Decks: 2");
    let two_decks = picker.matches.len();
    assert!(two_decks > 0 && two_decks < spiders);
    picker.difficulty = Some(Difficulty::Hard);
    picker.rebuild();
    let hard = ids(&picker);
    assert!(hard.len() < two_decks);
    assert!(hard.starts_with(&["spider-2suit", "spider-4suit"]));
    assert_eq!(picker.status_count(PlayStatus::Unplayed), Some(hard.len()));
    picker.query = "four".into();
    picker.rebuild();
    assert_eq!(ids(&picker), ["spider-4suit", "inverted-spider-4suit"]);

    // An unwon game is only picked among the games that are listed.
    picker.arm_surprise(Ok(HashSet::new()), || 6);
    assert_eq!(picker.surprise, Some(Surprise::Picked));
    assert_eq!(picker.selected, picker.matches[0]);

    picker.query.clear();
    picker.favorites = picker
        .games
        .iter()
        .map(|v| ["spider-4suit", "freecell"].contains(&v.spec().id.as_str()))
        .collect();
    picker.choose_filter(1);
    assert_eq!(ids(&picker), ["spider-4suit"]);
    picker.recent = vec![crate::spider_spec("spider-2suit"), SpecGame::DRAW_ONE];
    picker.choose_filter(2);
    assert_eq!(ids(&picker), ["spider-2suit"]);

    // Three and four decks follow, then every number again.
    for _ in 0..3 {
        picker.cycle_decks();
    }
    picker.cycle_difficulty();
    assert_eq!((picker.decks, picker.difficulty), (None, None));
    assert_eq!(ids(&picker).len(), 2);
}

#[test]
fn arrows_change_only_the_focused_filter_and_stop_at_the_ends() {
    let mut picker = Catalog::new(SpecGame::DRAW_ONE);
    picker.focus = Focus::Difficulty;
    for label in ["Easy", "Moderate", "Hard", "Hard"] {
        picker.step_filter(true);
        assert_eq!(picker.difficulty_label(), format!("Difficulty: {label}"));
    }
    assert_eq!(picker.decks, None);
    for _ in 0..4 {
        picker.step_filter(false);
    }
    assert_eq!(picker.difficulty, None);
    picker.focus = Focus::Decks;
    picker.step_filter(true);
    assert_eq!(picker.decks, Some(1));
}

#[test]
fn beginner_games_are_a_selection_of_their_own() {
    let mut picker = Catalog::new(SpecGame::DRAW_ONE);
    picker.choose_filter(3);
    assert!(picker.active(3) && !picker.active(0));
    let found = ids(&picker);
    assert_eq!(found.len(), picker.category(3).1);
    assert!((10..=20).contains(&found.len()));
    assert!(found.contains(&"klondike-draw1") && found.contains(&"spider-1suit"));
    picker.choose_filter(0);
    assert_eq!(picker.matches.len(), picker.games.len());
}
