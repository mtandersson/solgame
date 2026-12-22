use super::*;

fn klondike(seed: u64) -> GenericTable {
    GenericTable::new("klondike-draw1", seed).unwrap()
}

fn top_of(table: &GenericTable, column: usize) -> GenericSpot {
    column_spot(table, column, pile(table, column).len() - 1)
}

fn centre(table: &GenericTable, spot: GenericSpot) -> Vec2 {
    GenericBoard::new(&table.game, generic_layout(table)).card_rects(&table.game, spot.zone)
        [spot.index]
        .center()
}

fn two_klondike_aces() -> (GenericTable, [GenericSpot; 2]) {
    use solgame_core::engine::assist::foundation_action;
    (0..256)
        .map(klondike)
        .find_map(|table| {
            let sources: Vec<_> = (0..7)
                .map(|column| top_of(&table, column))
                .filter(|spot| foundation_action(&table.game, spot.zone).is_some())
                .collect();
            (sources.len() >= 2).then(|| (table, [sources[0], sources[1]]))
        })
        .unwrap()
}

#[test]
fn right_click_both_destinations() {
    use solgame_core::engine::assist::foundation_action;
    let mut t = klondike(36);
    let spot = top_of(&t, 5);
    let point = centre(&t, spot);
    let mut expected = t.game.clone();
    expected
        .apply(foundation_action(&t.game, spot.zone).unwrap())
        .unwrap();
    let mut look = Appearance {
        right_tableau: true,
        ..Appearance::default()
    };
    assert!(shared_right_click(&mut t, point, look));
    assert_eq!(t.game, expected);
    t.undo();
    look.right_foundation = Some(false);
    assert!(shared_right_click(&mut t, point, look));
    assert_ne!(t.game, expected);
}

#[test]
fn klondike_right_click_uses_pointer_not_selection_and_has_normal_undo() {
    use solgame_core::engine::assist::foundation_action;
    let (mut table, [a, b]) = two_klondike_aces();
    let clicked = centre(&table, b);
    let initial = table.game.clone();
    let mut expected = initial.clone();
    expected
        .apply(foundation_action(&initial, b.zone).unwrap())
        .unwrap();
    table.toggle_autoplay();
    table.selected = Some(a);
    table.focus = a;
    assert!(shared_right_click(
        &mut table,
        clicked,
        Appearance::default()
    ));
    assert_eq!(table.game, expected);
    assert_eq!(table.message, "Card moved to foundation.");
    assert_eq!(table.selected, None);
    // Even with the other safe ace available, the right-click frame
    // does not also consume an idle Auto move, or disable its preference.
    table.advance_autoplay(1., true);
    assert!(table.autoplay_enabled());
    assert_eq!(table.game, expected);
    table.undo();
    assert_eq!(table.game.move_count(), 0);
}

#[test]
fn secondary_click_is_noop_in_overlays_on_stock_and_on_a_covered_card() {
    let (mut table, [a, b]) = two_klondike_aces();
    let clicked = centre(&table, b);
    let board = GenericBoard::new(&table.game, generic_layout(&table));
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let covered_rect = board.card_rects(&table.game, columns[2])[0];
    let covered = vec2(covered_rect.center().x, covered_rect.y + 2.);
    let stock = board
        .slot(table.game.spec().first_of(ZoneRole::Stock).unwrap())
        .unwrap()
        .center();
    table.selected = Some(a);
    let initial = table.game.clone();
    for (overlay, gesture, dealing) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let allowed = right_click_allowed(true, overlay, gesture, dealing);
        assert!(!(allowed && shared_right_click(&mut table, clicked, Appearance::default())));
    }
    let allowed = right_click_allowed(true, false, false, false);
    assert!(!right_click_allowed(false, false, false, false));
    // A stock click, whitespace, and an exposed strip of a covered card
    // must never fall back to the currently selected legal ace.
    for point in [stock, vec2(1., 612.), covered] {
        assert!(!(allowed && shared_right_click(&mut table, point, Appearance::default())));
    }
    assert_eq!(table.game, initial);
    assert_eq!(table.selected, Some(a));
}

#[test]
fn freecell_right_click_foundation_from_cell_does_not_use_selected_column() {
    use solgame_core::engine::{assist::foundation_action, ZoneRole};
    let (mut free, a, b) = (0..256)
        .find_map(|seed| {
            let table = GenericTable::new("freecell", seed).unwrap();
            let columns = table.game.spec().zones_of(ZoneRole::Tableau);
            let sources: Vec<_> = (0..8)
                .filter(|&c| foundation_action(&table.game, columns[c]).is_some())
                .collect();
            (sources.len() >= 2).then(|| (table, sources[0], sources[1]))
        })
        .unwrap();
    let cells = free.game.spec().zones_of(ZoneRole::Cell);
    let top = |table: &GenericTable, c| column_spot(table, c, pile(table, c).len() - 1);
    let reserved = GenericSpot {
        zone: cells[0],
        index: 0,
    };
    free.transfer(top(&free, b), reserved);
    assert_eq!(free.game.zone(cells[0]).len(), 1);
    let initial = free.game.clone();
    let mut expected = initial.clone();
    let home = foundation_action(&initial, cells[0]).unwrap();
    expected.apply(home).unwrap();
    free.selected = Some(top(&free, a));
    free.focus = top(&free, a);
    let board = GenericBoard::new(&free.game, generic_layout(&free));
    let clicked = board.slot(cells[0]).unwrap().center();
    let empty = board.slot(cells[1]).unwrap().center();
    let off = Appearance {
        right_foundation: Some(false),
        ..Appearance::default()
    };
    assert!(!shared_right_click(&mut free, clicked, off));
    assert!(!shared_right_click(&mut free, empty, Appearance::default()));
    assert_eq!(free.game, initial);
    assert!(shared_right_click(
        &mut free,
        clicked,
        Appearance::default()
    ));
    assert_eq!(free.game, expected);
    assert_eq!(free.selected, None);
    free.undo();
    assert_eq!(pile(&free, a), {
        let columns = initial.spec().zones_of(ZoneRole::Tableau);
        initial.zone(columns[a])
    });
    assert_eq!(free.game.move_count(), initial.move_count());
}
