use super::*;

#[test]
fn rules_preview_consumes_input_and_preserves_filters_but_disarms_start() {
    let mut catalog = Catalog::new(Variant::DRAW_THREE);
    catalog.recent = vec![Variant::DRAW_THREE, Variant::DRAW_ONE];
    catalog.recent_only = true;
    catalog.favorites[0] = true;
    catalog.favorites[1] = true;
    catalog.favorites_only = true;
    catalog.query = "klondike".to_owned();
    catalog.rebuild();
    assert_eq!(catalog.selected, 1);
    assert!(catalog.start().is_none());
    assert!(catalog.armed);
    assert!(catalog.preview_input(true, false));
    assert_eq!(catalog.preview, Some(Variant::DRAW_THREE));
    assert!(!catalog.armed);
    assert!(catalog.preview_input(false, false));
    assert!(catalog.start().is_none());
    assert!(catalog.preview_input(false, true));
    assert_eq!(catalog.preview, None);
    assert_eq!(catalog.matches, [1, 0]);
    assert_eq!(catalog.selected, 1);
    assert_eq!(catalog.query, "klondike");
    assert!(catalog.recent_only && catalog.favorites_only);
    assert!(catalog.start().is_none());
    assert_eq!(catalog.start(), Some(Variant::DRAW_THREE));
    assert!(!RULES_BUTTON.overlaps(&BACK) && !RULES_BUTTON.overlaps(&START));
}

#[test]
fn rules_dialog_captures_selected_aces_up_in_both_pickers() {
    for opening in [false, true] {
        let mut catalog = if opening {
            Catalog::opening(Variant::DRAW_THREE)
        } else {
            Catalog::new(Variant::DRAW_THREE)
        };
        catalog.query = "aces up".into();
        catalog.rebuild();
        let index = catalog.matches[0];
        catalog.select(index);
        let selected = VARIANTS[index];
        assert_eq!(selected.title(), "Aces Up");
        let first_visible = catalog.first_visible;
        let focus = catalog.focus;
        catalog.last_tile = Some((index, 1.));
        // F2 describes both directions; the initial press only opens.
        assert!(catalog.preview_input(true, true));
        assert_eq!(catalog.preview, Some(selected));
        assert_eq!(catalog.current, Variant::DRAW_THREE);
        assert!(catalog.last_tile.is_none());
        assert!(catalog.preview_scroll.has_board_guide());
        assert!(catalog.start().is_none());
        let rules = crate::active_rules(selected, Mode::Standard);
        assert!(rules.objective.contains("48 cards"));
        assert!(rules.moves[0].contains("Ace ranks above King"));
        assert!(catalog.preview_input(false, true));
        assert!(catalog.preview.is_none() && catalog.last_tile.is_none());
        assert_eq!(catalog.first_visible, first_visible);
        assert_eq!(catalog.selected, index);
        assert_eq!(catalog.query, "aces up");
        assert!(catalog.focus == focus);
    }
}

#[test]
fn shared_rules_accept_every_picker_variant_with_or_without_a_board_guide() {
    let mut catalog = Catalog::new(Variant::DRAW_ONE);
    for (index, &variant) in VARIANTS.iter().enumerate() {
        catalog.selected = index;
        assert!(catalog.preview_input(true, false));
        assert_eq!(catalog.preview, Some(variant));
        let rules = crate::active_rules(variant, Mode::Standard);
        assert!(!rules.objective.is_empty() && !rules.layout.is_empty());
        assert!(!rules.moves.is_empty() && !rules.stock.is_empty() && !rules.tip.is_empty());
        assert_eq!(
            catalog.preview_scroll.has_board_guide(),
            crate::help_map::Map::opening(variant).is_some(),
            "{}",
            variant.title()
        );
        assert!(catalog.preview_input(false, true));
    }
}

#[test]
fn previews_cover_each_variant_and_its_distinctive_rule() {
    let cases = [
        (Variant::DRAW_ONE, "turn one card"),
        (Variant::DRAW_THREE, "turn up to three"),
        (crate::spider_spec("freecell"), "reserve cells start empty"),
        (
            crate::spider_spec("spider-1suit"),
            "both decks use one suit",
        ),
        (
            Variant::from_favorite_key("pyramid").unwrap(),
            "remove an exposed king",
        ),
        (
            crate::spider_spec("spider-2suit"),
            "hearts and spades each appear",
        ),
        (crate::spider_spec("spider-4suit"), "two decks are split"),
        (
            Variant::from_favorite_key("thoughtful").unwrap(),
            "stock remains hidden",
        ),
        (
            Variant::from_favorite_key("whitehead").unwrap(),
            "an ordered run of one suit",
        ),
        (
            Variant::from_favorite_key("easthaven").unwrap(),
            "a last one of three",
        ),
        (
            Variant::from_favorite_key("yukon").unwrap(),
            "in whatever order they lie",
        ),
        (
            Variant::from_favorite_key("russian").unwrap(),
            "down in the same suit",
        ),
        (crate::spider_spec("bakers"), "down in the same suit"),
        (crate::spider_spec("eight-off"), "four of eight reserve"),
        (
            crate::spider_spec("seahaven-towers"),
            "first two of four reserve",
        ),
        (crate::spider_spec("spiderette"), "final three cards"),
    ];
    // The cases are listed in catalog order.
    assert_eq!(
        VARIANTS
            .iter()
            .filter(|variant| cases.iter().any(|(case, _)| case == *variant))
            .copied()
            .collect::<Vec<_>>(),
        cases.map(|(variant, _)| variant)
    );
    let golf_case = (golf(), "ace and king cannot follow each other");
    for (variant, distinctive) in cases.into_iter().chain([golf_case]) {
        let mut catalog = Catalog::new(variant);
        assert!(catalog.preview_input(true, false));
        assert_eq!(catalog.preview, Some(variant));
        let rules = variant.metadata().rules;
        let chapters = [rules.layout, rules.objective, rules.stock, rules.tip];
        assert!(chapters.iter().all(|chapter| !chapter.is_empty()));
        assert!(
            chapters
                .into_iter()
                .chain(rules.moves.iter().copied())
                .any(|rule| rule.to_lowercase().contains(distinctive)),
            "{}: no rule mentions {distinctive}",
            variant.title(),
        );
    }
    let mut catalog = Catalog::new(Variant::from_favorite_key("pyramid").unwrap());
    catalog.query = "unmatched".to_owned();
    catalog.rebuild();
    assert!(catalog.preview_input(true, false));
    assert_eq!(catalog.preview, None);
}
