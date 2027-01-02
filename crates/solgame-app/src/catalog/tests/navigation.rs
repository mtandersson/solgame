use super::*;

#[test]
fn narrow_gallery_keeps_selection_reachable_and_hit_targets_disjoint() {
    let mut picker = Catalog::new(crate::spider_spec("spiderette"));
    for width in [640., 1000.] {
        picker.resize(Frame::new(vec2(
            width,
            if width == 640. { 360. } else { 685. },
        )));
        assert!(picker.visible().any(|(_, &index)| index == picker.selected));
        assert_eq!(picker.layout.columns(), if width < 820. { 2 } else { 3 });
        for i in 0..picker.layout.capacity() {
            let r = picker.layout.row(i);
            assert!(picker.layout.control(GALLERY).contains(r.center()));
            assert!(picker.row_under_pointer(r.center()).is_some());
            for hit in [
                STAR,
                RULES_BUTTON,
                FILTER,
                BACK,
                START,
                SORT,
                SURPRISE,
                PREV,
                NEXT,
            ] {
                assert!(!r.overlaps(&picker.layout.control(hit)));
                if picker.layout.compact {
                    assert!(picker.layout.control(hit).h * (360. / 685.) >= 23.);
                }
            }
        }
    }
    let mut focus = Focus::Search;
    for _ in Focus::ORDER {
        focus = focus.next(false);
    }
    assert!(matches!(focus, Focus::Search));
    assert!(matches!(focus.next(true), Focus::Gallery));
    for focus in Focus::ORDER {
        assert!(focus.next(false).next(true) == focus);
    }
}

#[test]
fn opening_and_in_game_launch_buttons_are_visible_and_hittable_at_common_scales() {
    use macroquad::camera::Camera;

    // Test the reported screen size both as a logical size and as high-DPI
    // backing pixels, plus short, narrow, and unusually wide clients.
    for size in [
        vec2(2048., 1566.),
        vec2(2048., 1566.) / 1.5,
        vec2(2048., 1566.) / 2.,
        vec2(640., 480.),
        vec2(640., 360.),
        vec2(720., 1100.),
        vec2(2390., 510.),
    ] {
        let frame = Frame::new(size);
        let project = |world: Vec2| {
            let clip = frame.camera().matrix().transform_point3(world.extend(0.));
            vec2((clip.x + 1.) * size.x / 2., (1. - clip.y) * size.y / 2.)
        };
        for mut picker in [
            Catalog::opening(crate::spider_spec("freecell")),
            Catalog::new(crate::spider_spec("freecell")),
        ] {
            picker.resize(frame);
            let launch = picker.layout.control(START);
            let back = picker.layout.control(BACK);
            for rect in [launch, back] {
                let top = project(rect.point());
                let bottom = project(vec2(rect.right(), rect.bottom()));
                assert!(top.x >= 0. && top.y >= 0., "{size:?}: {rect:?}");
                assert!(
                    bottom.x <= size.x && bottom.y < size.y - 7.,
                    "{size:?}: {rect:?}"
                );
                assert!(bottom.y - top.y >= 25., "{size:?}: {rect:?}");
            }
            assert!(!launch.overlaps(&back));
            assert!(!launch.overlaps(&picker.layout.control(RULES_BUTTON)));
            assert!(!launch.overlaps(&picker.layout.control(STAR)));
            assert!(!launch.overlaps(&picker.layout.control(GALLERY)));
            assert!(picker.layout.columns() <= 5);
            let cursor = project(vec2(launch.center().x, launch.bottom() - 3.));
            let mouse = frame.pointer(cursor);
            assert!(picker.open_requested(false, true, mouse));
            assert!(!picker.open_requested(false, false, mouse));
            let back_pointer = frame.pointer(project(back.center()));
            let labels = if picker.opening {
                ("Game library", "Back")
            } else {
                ("Choose game", "Cancel (Esc)")
            };
            assert_eq!(picker.dialog_labels(), labels);
            assert!(picker.close_requested(false, true, back_pointer));
            assert!(picker.close_requested(true, false, mouse));
            assert!(!picker.close_requested(false, false, back_pointer));
            assert!(!picker.close_requested(false, true, mouse));
            assert!(!picker.open_requested(false, true, back_pointer));
            assert!(picker.open_requested(true, false, back_pointer));
            if picker.opening {
                assert!(matches!(
                    picker.begin(),
                    Some(CatalogAction::Replace(v)) if v == crate::spider_spec("freecell")
                ));
            }
        }
    }
    let large = Frame::new(vec2(2048., 1566.)).layout;
    assert_eq!(large.columns(), 5);
    assert!(large.capacity() <= 25);
    assert!(large.row(0).w >= 220. && large.row(0).h >= 140.);
}

#[test]
fn resizing_library_keeps_selection_pages_pointer_and_nested_rules_in_sync() {
    let mut picker = Catalog::opening(SpecGame::DRAW_ONE);
    picker.rebuild();
    let selected = picker.matches[52];
    picker.select(selected);
    for (width, height) in [
        (640., 360.),
        (1270., 805.),
        (1600., 1040.),
        (720., 1100.),
        (1000., 685.),
    ] {
        let frame = Frame::new(vec2(width, height));
        picker.last_tile = Some((selected, 1.));
        picker.resize(frame);
        assert!(picker.last_tile.is_none());
        assert_eq!(picker.selected, selected);
        let i = picker
            .visible()
            .find(|(_, &index)| index == selected)
            .unwrap()
            .0;
        let rect = picker.layout.row(i);
        assert_eq!(picker.row_under_pointer(rect.center()), Some((i, selected)));
        for n in 0..picker.layout.capacity() {
            let r = picker.layout.row(n);
            let gallery = picker.layout.control(GALLERY);
            assert!(gallery.contains(r.center()));
            assert!(r.bottom() <= gallery.bottom() + 0.01);
            for control in [NEXT, PREV, START, RULES_BUTTON] {
                assert!(!r.overlaps(&picker.layout.control(control)));
            }
        }
        let at = picker.matches.iter().position(|&i| i == selected).unwrap();
        picker.direction(picker.layout.columns() as isize);
        assert_eq!(
            picker.selected,
            picker.matches[at + picker.layout.columns()]
        );
        picker.select(selected);
        let before = picker.first_visible;
        picker.page(true);
        assert!(picker.first_visible >= before);
        assert!(picker.visible().any(|(_, &i)| i == picker.selected));
        picker.select(selected);

        assert!(picker.preview_input(true, false));
        assert_eq!(picker.preview, Some(SpecGame::all()[selected]));
        assert!(picker.start().is_none());
        picker.resize(Frame::new(vec2(width + 10., height + 5.)));
        assert_eq!(picker.preview, Some(SpecGame::all()[selected]));
        assert!(picker.preview_input(false, true));
        assert_eq!(picker.selected, selected);
    }
}

#[test]
fn visible_variant_rows_fit_before_catalog_controls() {
    let layout = GalleryLayout::default();
    for index in 0..layout.capacity() {
        let item = layout.row(index);
        assert!(item.bottom() < START.y);
        assert!(!item.overlaps(&RULES_BUTTON));
        if index + 1 < layout.capacity() {
            assert!(!item.overlaps(&layout.row(index + 1)));
        }
    }
}

#[test]
fn catalog_scroll_hit_window_follows_selection_and_clamps_after_filtering() {
    let mut catalog = Catalog::new(SpecGame::DRAW_ONE);
    let last = SpecGame::all().len() - 1;
    let bottom = catalog.layout.row(catalog.layout.capacity() - 1);
    let hit = vec2(bottom.x + 5., bottom.y + 5.);
    assert_eq!(
        catalog.row_under_pointer(hit),
        Some((catalog.layout.capacity() - 1, catalog.layout.capacity() - 1))
    );
    assert!(!catalog.scroll(vec2(0., 0.), -1.));
    for _ in 0..SpecGame::all().len() {
        assert!(catalog.scroll(hit, -1.));
    }
    assert_eq!(catalog.first_visible, catalog.last_start());
    let slot = last - catalog.first_visible;
    let end = catalog.layout.row(slot);
    let hit = vec2(end.x + 5., end.y + 5.);
    assert_eq!(catalog.row_under_pointer(hit), Some((slot, last)));
    let (_, selected) = catalog.row_under_pointer(hit).unwrap();
    catalog.select(selected);
    catalog.step(true);
    assert_eq!(catalog.first_visible, 0);
    assert_eq!(catalog.selected, 0);
    catalog.step(false);
    assert_eq!(catalog.row_under_pointer(hit), Some((slot, last)));
    let baker = SpecGame::all()
        .iter()
        .position(|v| *v == crate::spider_spec("bakers"))
        .unwrap();
    catalog.query = "Baker's Game".into();
    catalog.rebuild();
    let king_only = SpecGame::all()
        .iter()
        .position(|v| v.spec().id.as_str() == solgame_core::engine::cell_games::KING_ONLY_BAKERS)
        .unwrap();
    assert_eq!(catalog.matches, [baker, king_only]);
    assert_eq!(catalog.first_visible, 0);
    assert!(catalog.row_under_pointer(hit).is_none());
    assert!(!catalog.scroll(hit, 1.));
    let top = catalog.layout.row(0);
    assert_eq!(
        catalog.row_under_pointer(vec2(top.x + 5., top.y + 5.)),
        Some((0, baker))
    );
}

#[test]
fn a_partly_hidden_row_can_be_clicked_without_moving() {
    let mut catalog = Catalog::new(SpecGame::all()[0]);
    catalog.resize(Frame::new(vec2(1600., 1040.)));
    let layout = catalog.layout;
    let gallery = layout.control(GALLERY);
    let next = layout.capacity();
    let tile = layout.row(next);
    assert!(tile.y < gallery.bottom() && tile.bottom() > gallery.bottom());

    let inside = vec2(tile.center().x, gallery.bottom() - 5.);
    let below = vec2(tile.center().x, gallery.bottom() + 5.);
    assert_eq!(catalog.row_under_pointer(inside), Some((next, next)));
    assert_eq!(catalog.row_under_pointer(below), None);

    catalog.highlight(next);
    assert_eq!(catalog.first_visible, 0);
    assert!(catalog.scroll(inside, -1.));
    assert_eq!(
        (catalog.first_visible, catalog.selected),
        (layout.columns(), next)
    );
    assert!(catalog.scroll(inside, 1.));
    assert_eq!((catalog.first_visible, catalog.selected), (0, next));
    catalog.select(next);
    assert!(catalog.first_visible > 0);
}

#[test]
fn the_cut_off_part_of_a_row_stays_inside_the_panel() {
    for width in [640., 1000., 1280., 1600., 2400.] {
        for height in (360..1400).step_by(10) {
            let layout = Frame::new(vec2(width, height as f32)).layout;
            let panel_bottom = if layout.compact { 680. } else { 637. } + layout.extra.y / 2.;
            assert!(layout.row(layout.tiles() - 1).bottom() < panel_bottom);
        }
    }
}

#[test]
fn games_keep_their_column_however_the_list_moves() {
    let mut catalog = Catalog::new(SpecGame::all()[0]);
    for size in [vec2(1000., 685.), vec2(1600., 1040.), vec2(640., 480.)] {
        catalog.resize(Frame::new(size));
        let columns = catalog.layout.columns();
        // An incomplete last row.
        catalog.matches = (0..columns * 20 + 1).collect();
        let last = columns * 20;
        let pointer = catalog.layout.row(0).center();
        for index in (0..=last).chain((0..=last).rev()) {
            catalog.select(index);
            assert_eq!(catalog.first_visible % columns, 0);
            assert!(catalog.visible().any(|(_, &shown)| shown == index));
        }
        for wheel in [-1., 1.] {
            for _ in 0..25 {
                catalog.scroll(pointer, wheel);
                assert_eq!(catalog.first_visible % columns, 0);
            }
            let end = if wheel < 0. { last } else { 0 };
            assert!(catalog.visible().any(|(_, &shown)| shown == end));
        }
        for next in [true, false] {
            for _ in 0..25 {
                catalog.page(next);
                assert_eq!(catalog.first_visible % columns, 0);
            }
        }
        assert_eq!(catalog.first_visible, 0);
    }
}

#[test]
fn a_trackpad_swipe_does_not_move_a_row_in_every_frame() {
    let mut catalog = Catalog::new(SpecGame::all()[0]);
    let columns = catalog.layout.columns();
    let pointer = catalog.layout.row(0).center();
    for frame in 0..20 {
        catalog.scroll_at(f64::from(frame) / 60., pointer, -0.5);
    }
    let rows = catalog.first_visible / columns;
    assert!((4..=7).contains(&rows), "{rows} rows");

    let before = catalog.first_visible;
    for notch in 0..5 {
        assert!(catalog.scroll_at(1. + f64::from(notch) * 0.1, pointer, -1.));
    }
    assert_eq!(catalog.first_visible, before + 5 * columns);
}
