use super::*;

#[test]
fn library_scopes_search_and_keeps_real_selection_on_sort() {
    let mut picker = Catalog::new(SpecGame::DRAW_ONE);
    let spider = FIRST_FAMILY
        + picker
            .families
            .iter()
            .position(|&f| f == Family::Spider)
            .unwrap();
    picker.choose_filter(spider);
    assert!(picker
        .matches
        .iter()
        .all(|i| SpecGame::all()[*i].metadata().family == Family::Spider));
    picker.query = "four".into();
    picker.rebuild();
    assert_eq!(
        picker
            .matches
            .iter()
            .map(|&i| SpecGame::all()[i])
            .collect::<Vec<_>>(),
        [
            crate::spider_spec("spider-4suit"),
            crate::spider_spec("inverted-spider-4suit"),
            crate::spider_spec("spider-four-deck"),
            crate::spider_spec("four-stacks"),
        ]
    );
    picker.query.clear();
    picker.sort = Sort::Name;
    picker.rebuild();
    assert_eq!(
        SpecGame::all()[picker.selected],
        crate::spider_spec("spider-4suit")
    );
    assert!(picker
        .matches
        .windows(2)
        .all(|pair| SpecGame::all()[pair[0]].title() <= SpecGame::all()[pair[1]].title()));
    picker.choose_filter(0);
    assert_eq!(picker.matches.len(), SpecGame::all().len());
    assert!(!picker.armed);
}

#[test]
fn keyboard_filter_commands_combine_and_page_moves_entire_view() {
    let mut c = Catalog::new(crate::spider_spec("spiderette"));
    c.choose_filter(0);
    c.selected = c.matches[0];
    c.follow_selection();
    c.page(true);
    assert!(c.first_visible > 1);
    c.page(false);
    assert_eq!(c.first_visible, 0);
    c.toggle_scope(false);
    c.toggle_scope(true);
    assert!(c.favorites_only && c.recent_only);
    c.toggle_scope(false);
    assert!(!c.favorites_only && c.recent_only);
}

#[test]
fn golf_search_keeps_rush_and_classic_identities_separate() {
    let mut picker = Catalog::new(golf());
    picker.query = "golf".into();
    picker.rebuild();
    let games: Vec<_> = picker.matches.iter().map(|&i| SpecGame::all()[i]).collect();
    assert!(games.contains(&golf()));
    let rush = games
        .into_iter()
        .find(|game| game.spec().id.as_str() == "golf-rush")
        .unwrap();
    assert_eq!(golf().id(), "golf-non-wrapping");
    assert_eq!(SpecGame::from_key("golf"), Some(golf()));
    assert_eq!(golf().spec().id.as_str(), "golf-non-wrapping");
    assert_ne!(rush, golf());
    assert_ne!(rush, golf());
}

#[test]
fn recent_view_keeps_order_and_combines_search_and_favorites() {
    let mut catalog = Catalog::new(SpecGame::DRAW_ONE);
    catalog.recent = vec![
        SpecGame::from_key("pyramid").unwrap(),
        SpecGame::DRAW_THREE,
        SpecGame::DRAW_ONE,
    ];
    catalog.recent_only = true;
    catalog.favorites[0] = true;
    catalog.favorites[4] = true;
    catalog.rebuild();
    assert_eq!(catalog.matches, [4, 1, 0]);
    catalog.favorites_only = true;
    catalog.rebuild();
    assert_eq!(catalog.matches, [4, 0]);
    catalog.query = "klondike".to_owned();
    catalog.rebuild();
    assert_eq!(catalog.matches, [0]);
    // Selecting or arming does not add a recent entry.
    assert!(catalog.start().is_none());
    assert_eq!(
        catalog.recent,
        [
            SpecGame::from_key("pyramid").unwrap(),
            SpecGame::DRAW_THREE,
            SpecGame::DRAW_ONE
        ]
    );
    for rect in [FILTER, GalleryLayout::default().rail(1)] {
        assert!(!rect.overlaps(&GalleryLayout::default().rail(2)));
    }
}

#[test]
fn favorites_round_trip_without_overwriting_bad_data() -> std::io::Result<()> {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("solgame-favorites-{}-{nonce}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let result = (|| {
        let path = dir.join("favorites.conf");
        assert_eq!(
            read_favorites(&path, SpecGame::all())?,
            vec![false; SpecGame::all().len()]
        );
        let favorites: Vec<bool> = SpecGame::all()
            .iter()
            .map(|variant| {
                *variant == SpecGame::DRAW_ONE || *variant == crate::spider_spec("spider-1suit")
            })
            .collect();
        std::fs::write(&path, "solgame-favorites-v1\nklondike-one\nspider-one\n")?;
        assert_eq!(read_favorites(&path, SpecGame::all())?, favorites);
        save_favorites(&path, SpecGame::all(), &favorites)?;
        assert_eq!(read_favorites(&path, SpecGame::all())?, favorites);
        let all = vec![true; SpecGame::all().len()];
        save_favorites(&path, SpecGame::all(), &all)?;
        assert_eq!(read_favorites(&path, SpecGame::all())?, all);
        for corrupt in [b"invalid".to_vec(), vec![b'x'; 4097]] {
            std::fs::write(&path, &corrupt)?;
            assert_eq!(
                save_favorites(&path, SpecGame::all(), &favorites)
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(std::fs::read(&path)?, corrupt);
        }
        let nonregular = dir.join("not-a-file");
        std::fs::create_dir(&nonregular)?;
        assert_eq!(
            read_favorites(&nonregular, SpecGame::all())
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            save_favorites(&nonregular, SpecGame::all(), &favorites)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        assert!(nonregular.is_dir());
        #[cfg(unix)]
        {
            save_favorites(&dir.join("regular.conf"), SpecGame::all(), &favorites)?;
            let link = dir.join("symlink.conf");
            std::os::unix::fs::symlink(dir.join("regular.conf"), &link)?;
            assert_eq!(
                read_favorites(&link, SpecGame::all()).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(
                save_favorites(&link, SpecGame::all(), &favorites)
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::InvalidData
            );
            assert!(std::fs::symlink_metadata(&link)?.is_symlink());
        }
        Ok(())
    })();
    result.and(std::fs::remove_dir_all(dir))
}

#[test]
fn games_are_found_by_their_other_names() {
    let mut picker = Catalog::new(SpecGame::DRAW_ONE);
    for (query, title) in [
        ("josephine", "Silk Road"),
        ("old carlton", "Lexington Harp"),
        ("Presidents cabinet", "Congress"),
        ("midnight oil", "La Belle Lucie"),
    ] {
        picker.query = query.into();
        picker.rebuild();
        let found: Vec<_> = picker
            .matches
            .iter()
            .map(|&i| SpecGame::all()[i].title())
            .collect();
        assert_eq!(found, [title], "{query}");
    }
}

#[test]
fn a_whole_title_comes_before_titles_with_the_same_words() {
    let mut picker = Catalog::new(SpecGame::DRAW_ONE);
    for query in ["seven by", "Seven by Seven"] {
        picker.query = query.into();
        picker.rebuild();
    }
    assert!(picker.matches.len() > 1);
    assert_eq!(SpecGame::all()[picker.matches[0]].title(), "Seven by Seven");
    assert_eq!(picker.selected, picker.matches[0]);
}

#[test]
fn other_names_are_real_names_that_no_other_game_has_as_its_title() {
    for game in SpecGame::all().iter() {
        for other in game.metadata().other_names {
            assert_eq!(other.trim(), *other);
            let titled = SpecGame::all()
                .iter()
                .find(|v| v.title().eq_ignore_ascii_case(other));
            assert!(titled.is_none(), "{other} is a game of its own");
        }
    }
}

#[test]
fn a_title_comes_before_another_name() {
    let mut picker = Catalog::new(SpecGame::DRAW_ONE);
    let at = |title| {
        SpecGame::all()
            .iter()
            .position(|v| v.title() == title)
            .unwrap()
    };
    for (query, title, other) in [
        ("carlton", "Carlton", "Lexington Harp"),
        ("roosevelt", "Roosevelt", "Forty Thieves"),
    ] {
        picker.selected = at(other);
        picker.query = query.into();
        picker.rebuild();
        assert_eq!(picker.selected, at(title), "{query}");
        assert_eq!(picker.matches.first(), Some(&at(title)));
        assert!(picker.matches.contains(&at(other)));
    }
}
