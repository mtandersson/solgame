use super::*;

#[test]
fn question_mark_is_literal_search_text_in_both_pickers() {
    for mut catalog in [
        Catalog::new(Variant::DRAW_ONE),
        Catalog::opening(Variant::DRAW_ONE),
    ] {
        let typed: Vec<_> = "spider?".chars().filter_map(search_byte).collect();
        catalog.focus = Focus::Gallery;
        assert!(!catalog.edit_search(false, &typed));
        assert!(catalog.query.is_empty());
        catalog.focus = Focus::Search;
        assert!(catalog.edit_search(false, &typed));
        assert_eq!(catalog.query, "spider?");
        assert!(catalog.matches.is_empty());
        assert!(catalog.edit_search(true, &[]));
        assert_eq!(catalog.query, "spider");
        assert!(!catalog.matches.is_empty());
        assert_eq!(search_byte('/'), None);
    }
}

#[test]
fn library_scopes_search_and_keeps_real_selection_on_sort() {
    let mut picker = Catalog::new(Variant::DRAW_ONE);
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
        .all(|i| VARIANTS[*i].metadata().family == Family::Spider));
    picker.query = "four".into();
    picker.rebuild();
    assert_eq!(
        picker
            .matches
            .iter()
            .map(|&i| VARIANTS[i])
            .collect::<Vec<_>>(),
        [crate::spider_spec("spider-4suit")]
    );
    picker.query.clear();
    picker.sort = Sort::Name;
    picker.rebuild();
    assert_eq!(
        VARIANTS[picker.selected],
        crate::spider_spec("spider-4suit")
    );
    assert!(picker
        .matches
        .windows(2)
        .all(|pair| VARIANTS[pair[0]].title() <= VARIANTS[pair[1]].title()));
    picker.choose_filter(0);
    assert_eq!(picker.matches.len(), VARIANTS.len());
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
    let games: Vec<_> = picker.matches.iter().map(|&i| VARIANTS[i]).collect();
    assert!(games.contains(&golf()));
    let rush = games
        .into_iter()
        .find(|game| game.spec().id.as_str() == "golf-rush")
        .unwrap();
    assert_eq!(golf().favorite_key(), "golf-non-wrapping");
    assert_eq!(Variant::from_favorite_key("golf"), Some(golf()));
    assert_eq!(golf().spec().id.as_str(), "golf-non-wrapping");
    assert_ne!(rush.checkpoint_profile(), golf().checkpoint_profile());
    assert_ne!(rush.history_variant(), golf().history_variant());
}

#[test]
fn recent_view_keeps_order_and_combines_search_and_favorites() {
    let mut catalog = Catalog::new(Variant::DRAW_ONE);
    catalog.recent = vec![
        Variant::from_favorite_key("pyramid").unwrap(),
        Variant::DRAW_THREE,
        Variant::DRAW_ONE,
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
            Variant::from_favorite_key("pyramid").unwrap(),
            Variant::DRAW_THREE,
            Variant::DRAW_ONE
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
            read_favorites(&path, &VARIANTS)?,
            vec![false; VARIANTS.len()]
        );
        let favorites: Vec<bool> = VARIANTS
            .iter()
            .map(|variant| {
                *variant == Variant::DRAW_ONE || *variant == crate::spider_spec("spider-1suit")
            })
            .collect();
        std::fs::write(&path, "solgame-favorites-v1\nklondike-one\nspider-one\n")?;
        assert_eq!(read_favorites(&path, &VARIANTS)?, favorites);
        save_favorites(&path, &VARIANTS, &favorites)?;
        assert_eq!(read_favorites(&path, &VARIANTS)?, favorites);
        let all = vec![true; VARIANTS.len()];
        save_favorites(&path, &VARIANTS, &all)?;
        assert_eq!(read_favorites(&path, &VARIANTS)?, all);
        for corrupt in [b"invalid".to_vec(), vec![b'x'; 4097]] {
            std::fs::write(&path, &corrupt)?;
            assert_eq!(
                save_favorites(&path, &VARIANTS, &favorites)
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(std::fs::read(&path)?, corrupt);
        }
        let nonregular = dir.join("not-a-file");
        std::fs::create_dir(&nonregular)?;
        assert_eq!(
            read_favorites(&nonregular, &VARIANTS).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            save_favorites(&nonregular, &VARIANTS, &favorites)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        assert!(nonregular.is_dir());
        #[cfg(unix)]
        {
            save_favorites(&dir.join("regular.conf"), &VARIANTS, &favorites)?;
            let link = dir.join("symlink.conf");
            std::os::unix::fs::symlink(dir.join("regular.conf"), &link)?;
            assert_eq!(
                read_favorites(&link, &VARIANTS).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(
                save_favorites(&link, &VARIANTS, &favorites)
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
