use super::*;

#[test]
fn surprise_filters_native_wins_and_arms_the_normal_replace_path() {
    let mut picker = Catalog::new(crate::spider_spec("freecell"));
    picker.query = "spider".into();
    picker.rebuild();
    let relaxed = Variant::from_favorite_key("relaxed-spider").unwrap();
    assert!(picker.matches.iter().any(|&i| VARIANTS[i] == relaxed));

    // Use the ordinary Favorites filter to give the scripted draw a stable
    // four-game pool, without narrowing what the real gallery search matches.
    let native_spider = [
        crate::spider_spec("spider-1suit"),
        crate::spider_spec("spider-2suit"),
        crate::spider_spec("spider-4suit"),
        crate::spider_spec("spiderette"),
    ];
    picker.favorites = VARIANTS.iter().map(|v| native_spider.contains(v)).collect();
    picker.choose_filter(1);
    assert!(picker
        .matches
        .iter()
        .map(|&i| VARIANTS[i])
        .eq(native_spider));

    // These pools have two or three eligible variants. Six is an accepted
    // draw for both by rejection sampling and picks their first entry.
    let first = || {
        let mut draw = Some(6);
        move || {
            draw.take()
                .expect("single scripted draw should be accepted")
        }
    };
    picker.arm_surprise(
        Ok([NativeVariant::from_game_id("spider-1suit").unwrap()]
            .into_iter()
            .collect()),
        first(),
    );
    assert_eq!(picker.surprise, Some(Surprise::Picked));
    assert_eq!(
        VARIANTS[picker.selected],
        crate::spider_spec("spider-2suit")
    );
    // Only a subsequent normal Start accepts the already highlighted pick.
    assert_eq!(picker.start(), Some(crate::spider_spec("spider-2suit")));

    picker.arm_surprise(
        Ok([NativeVariant::from_game_id("spider-1suit").unwrap()]
            .into_iter()
            .collect()),
        first(),
    );
    assert!(picker.preview_input(true, false));
    assert!(picker.preview_input(false, true));
    assert!(!picker.armed && picker.surprise.is_none());

    let won_old_profiles = [
        NativeVariant::from_game_id("spider-1suit").unwrap(),
        NativeVariant::from_game_id("spider-2suit").unwrap(),
    ];
    picker.arm_surprise(Ok(won_old_profiles.into_iter().collect()), first());
    assert_eq!(picker.start(), Some(crate::spider_spec("spider-4suit")));

    picker.arm_surprise(
        Ok(won_old_profiles
            .into_iter()
            .chain([
                NativeVariant::from_game_id("spider-4suit").unwrap(),
                NativeVariant::from_game_id("spiderette").unwrap(),
            ])
            .collect()),
        || panic!("empty pool must not draw"),
    );
    assert_eq!(picker.surprise, Some(Surprise::Empty));
    assert!(!picker.armed);

    picker.arm_surprise(Err(io::Error::other("bad history")), || {
        panic!("invalid history must not draw")
    });
    assert_eq!(picker.surprise, Some(Surprise::Unreadable));
    assert!(!picker.armed);
    assert_ne!(Surprise::Empty.message(), Surprise::Unreadable.message());

    for rect in [
        FILTER,
        GalleryLayout::default().rail(1),
        GalleryLayout::default().rail(2),
        START,
        BACK,
        RULES_BUTTON,
    ] {
        assert!(!rect.overlaps(&SURPRISE));
    }
}

#[test]
fn random_index_has_injected_words_and_rejects_a_biased_prefix() {
    let mut words = [0, 5].into_iter();
    assert_eq!(uniform_index(3, || words.next().unwrap()), Some(2));
    assert_eq!(words.next(), None);
    assert_eq!(uniform_index(0, || panic!("zero choices")), None);
}

#[test]
fn filter_disarms_confirmation_and_cannot_start_empty_results() {
    let mut picker = Catalog::new(Variant::DRAW_ONE);
    assert!(picker.start().is_none());
    picker.query = "sPiDer suit".into();
    picker.rebuild();
    assert_eq!(picker.matches[..3], [3, 7, 8]);
    let names = picker.matches.iter().map(|&i| picker.games[i].title());
    assert!(names.into_iter().all(|name| name.contains("Spider")));
    assert!(picker.start().is_none());
    assert_eq!(picker.start(), Some(crate::spider_spec("spider-1suit")));
    picker.query = "missing".into();
    picker.rebuild();
    assert!(picker.matches.is_empty());
    assert!(picker.start().is_none());
    assert_eq!(picker.current, Variant::DRAW_ONE);
}

#[test]
fn current_attempt_selected_and_replacement_requires_confirmation() {
    let mut catalog = Catalog::new(Variant::DRAW_THREE);
    assert!(catalog.start().is_none());
    assert_eq!(catalog.start(), Some(Variant::DRAW_THREE));
    // Every other entry, wrapping around, needs one press to select and one to start.
    for &next in VARIANTS[2..].iter().chain(&VARIANTS[..1]) {
        catalog.step(true);
        assert!(catalog.start().is_none());
        assert_eq!(catalog.start(), Some(next));
    }
    assert_eq!(catalog.current, Variant::DRAW_THREE);
}

#[test]
fn classic_stock_variants_search_preview_and_launch_from_opening_picker() {
    use solgame_core::engine::forty_thieves::{
        DIPLOMAT, LIMITED, LUCAS, MARIA, NAPOLEONS_SHOULDER,
    };

    let mut picker = Catalog::opening(Variant::DRAW_ONE);
    let mut table = solgame_app::generic_table::GenericTable::new("klondike-draw1", 0).unwrap();
    for (name, id) in [
        ("limited", LIMITED),
        ("lucas", LUCAS),
        ("maria", MARIA),
        ("napoleons shoulder", NAPOLEONS_SHOULDER),
        ("diplomat", DIPLOMAT),
    ] {
        picker.query = name.into();
        picker.rebuild();
        // Other titles may hold the words too, but this game comes first.
        assert_eq!(picker.games[picker.matches[0]].spec().id.as_str(), id);
        assert!(picker.preview_input(true, false));
        let preview = picker.preview.unwrap();
        assert!(crate::active_rules(preview, Mode::Standard)
            .objective
            .contains("eight foundations"));
        assert!(picker.preview_input(false, true));
        let chosen = picker.start().unwrap();
        assert_eq!(chosen, preview);
        crate::replace_catalog_deal(&mut table, chosen);
        assert_eq!(table.game.deal_id().game.as_str(), id);
    }
}

#[test]
fn opening_catalog_selects_without_an_abandon_confirmation() {
    let mut picker = Catalog::opening(crate::spider_spec("freecell"));
    assert_eq!(picker.start(), Some(crate::spider_spec("freecell")));
}

#[test]
fn a_double_click_needs_the_same_tile_soon_after_and_starts_through_the_start_flow() {
    assert!(is_double_click(Some((7, 10.0)), 7, 10.3));
    assert!(!is_double_click(Some((7, 10.0)), 8, 10.3), "another tile");
    assert!(!is_double_click(Some((7, 10.0)), 7, 10.5), "too slow");
    assert!(!is_double_click(None, 7, 10.0), "first click");
    // The shared Start flow: the opening picker starts at once ...
    let mut picker = Catalog::opening(crate::spider_spec("freecell"));
    assert!(matches!(
        picker.begin(),
        Some(CatalogAction::Replace(v)) if v == crate::spider_spec("freecell")
    ));
    // ... and an unfinished save asks Continue or New deal instead of replacing it.
    let mut picker = Catalog::opening(crate::spider_spec("freecell"));
    let at = picker.selected;
    picker.saved[at] = true;
    assert!(matches!(picker.begin(), Some(CatalogAction::KeepOpen)));
    assert!(picker.choosing);
}

#[test]
fn own_rules_follow_their_original_in_the_library() {
    use solgame_app::{own_rules::Named, spec_game::SpecGame};
    let own = |id| SpecGame::from_id(id).unwrap();
    let two = own("klondike-draw1--d2");
    let kings = own("freecell--ek");
    let games = catalog_games(
        Variant::Spec(kings),
        vec![Named::new(two, "Two at a time").unwrap()],
        vec![two, own("alaska--ea")],
    );
    assert_eq!(games.len(), VARIANTS.len() + 3);
    assert_eq!(games[..2], [Variant::DRAW_ONE, Variant::Spec(two)]);
    // Rules on the table stay listed even when they are not saved.
    let cell = games
        .iter()
        .position(|v| *v == Variant::from_favorite_key("freecell").unwrap())
        .unwrap();
    assert_eq!(games[cell + 1], Variant::Spec(kings));

    // Deleted rules without a deal are not brought back at the next launch.
    assert_eq!(
        still_listed(Variant::Spec(kings)),
        Variant::from_favorite_key("freecell").unwrap()
    );
    assert_eq!(
        still_listed(Variant::from_favorite_key("yukon").unwrap()),
        Variant::from_favorite_key("yukon").unwrap()
    );

    let picker = Catalog::new(Variant::Spec(kings));
    assert_eq!(picker.games[picker.selected], Variant::Spec(kings));
    assert_eq!(picker.saved.len(), picker.games.len());
}
