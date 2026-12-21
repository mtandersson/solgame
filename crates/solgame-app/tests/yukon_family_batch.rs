use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    klondike::YUKON,
    save::SaveGame,
    yukon::{
        BRISBANE, DOUBLE_YUKON, HAWAIIAN, MOOSEHIDE, ODESSA, QUEENIE, RUSSIAN_POINT, YUKON_CELLS,
    },
    Action, Game as _, ZoneId, ZoneRole,
};

fn move_cards(from: ZoneId, count: u8, to: ZoneId) -> Action {
    Action::Move { from, count, to }
}

fn hit(table: &GenericTable, zone: ZoneId, index: usize) -> Spot {
    let board = GenericBoard::for_game(&table.game);
    let rects = board.card_rects(&table.game, zone);
    let rect = rects
        .get(index)
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let point = if index + 1 < rects.len() {
        vec2(rect.center().x, rect.y + 2.)
    } else {
        rect.center()
    };
    let hit = board.hit(&table.game, point).unwrap();
    assert_eq!((hit.zone, hit.index), (zone, index));
    Spot { zone, index }
}

fn transfer(table: &mut GenericTable, from: ZoneId, count: u8, to: ZoneId) {
    let pick = hit(
        table,
        from,
        table.game.zone(from).len() - usize::from(count),
    );
    let target = hit(table, to, table.game.zone(to).len().saturating_sub(1));
    let n = table.game.move_count();
    table.transfer(pick, target);
    assert_eq!(table.game.move_count(), n + 1);
}

fn checkpoint(table: &GenericTable) -> std::io::Result<()> {
    let history = History::new(std::env::temp_dir().join("solgame-yukon-family-checkpoint"));
    let encoded = table.save()?.encode().unwrap();
    let resumed = GenericTable::from_save(SaveGame::decode(&encoded).unwrap(), &history)?;
    assert_eq!(resumed.game.deal_id(), table.game.deal_id());
    assert_eq!(resumed.game.view(), table.game.view());
    assert_eq!(resumed.game.move_count(), table.game.move_count());
    Ok(())
}

#[test]
fn shared_desktop_yukon_recipes_have_distinct_openings_and_reachable_piles() -> std::io::Result<()>
{
    type Opening = (
        &'static str,
        &'static [usize],
        &'static [usize],
        usize,
        usize,
    );
    let cases: [Opening; 8] = [
        (
            BRISBANE,
            &[5, 6, 7, 7, 8, 9, 10],
            &[5, 5, 5, 4, 4, 4, 4],
            4,
            0,
        ),
        (
            QUEENIE,
            &[1, 2, 3, 4, 5, 6, 7],
            &[1, 2, 3, 4, 5, 6, 7],
            4,
            24,
        ),
        (
            MOOSEHIDE,
            &[1, 6, 7, 8, 9, 10, 11],
            &[1, 5, 5, 5, 5, 5, 5],
            4,
            0,
        ),
        (ODESSA, &[6, 8, 8, 8, 8, 8, 6], &[3, 5, 5, 5, 5, 5, 3], 4, 0),
        (
            DOUBLE_YUKON,
            &[6, 7, 8, 9, 10, 11, 12, 13, 14, 14],
            &[6; 10],
            8,
            0,
        ),
        (
            YUKON_CELLS,
            &[1, 6, 7, 8, 9, 10, 11],
            &[1, 5, 5, 5, 5, 5, 5],
            4,
            0,
        ),
        (RUSSIAN_POINT, &[1, 3, 5, 7, 5, 3, 1], &[1; 7], 4, 27),
        (HAWAIIAN, &[5; 10], &[5; 10], 8, 0),
    ];
    for (id, heights, exposed, homes, remaining_stock) in cases {
        let table = GenericTable::new(id, 0)?;
        let game = &table.game;
        assert_eq!(game.deal_id().game.as_str(), id);
        let columns = game.spec().zones_of(ZoneRole::Tableau);
        assert_eq!(columns.len(), heights.len());
        assert_eq!(game.spec().zones_of(ZoneRole::Foundation).len(), homes);
        let stock = game.spec().first_of(ZoneRole::Stock);
        assert_eq!(
            stock.map_or(0, |zone| game.zone(zone).len()),
            remaining_stock
        );
        for ((&zone, &len), &open) in columns.iter().zip(heights).zip(exposed) {
            let cards = game.zone(zone);
            assert_eq!(cards.len(), len);
            assert!(cards[..len - open].iter().all(|card| !card.face_up));
            assert!(cards[len - open..].iter().all(|card| card.face_up));
        }
        let view = game.view();
        for (span_left, span_width) in [(0., 1000.), (-280., 1560.)] {
            board::set_visible_span(span_left, span_width);
            for zone in &view.zones {
                let found = hit(&table, zone.id, zone.cards.len().saturating_sub(1));
                assert_eq!(found.zone, zone.id);
            }
        }
        board::set_visible_span(0., 1000.);
    }
    Ok(())
}

#[test]
fn odessa_and_double_yukon_carry_mixed_tails_and_reveal_exact_hidden_card() -> std::io::Result<()> {
    for (id, from, to, count) in [(ODESSA, 3, 1, 5), (DOUBLE_YUKON, 2, 7, 6)] {
        let mut table = GenericTable::new(id, 0)?;
        let columns = table.game.spec().zones_of(ZoneRole::Tableau);
        let (from, to) = (columns[from], columns[to]);
        let before = table.game.clone();
        let hidden = before.zone(from).len() - usize::from(count);
        let tail = &before.zone(from)[hidden..];
        assert!(tail
            .windows(2)
            .any(|cards| cards[1].card.rank.value() + 1 != cards[0].card.rank.value()));
        transfer(&mut table, from, count, to);
        assert_eq!(&table.game.zone(to)[before.zone(to).len()..], tail);
        let revealed = table.game.zone(from).last().unwrap();
        assert_eq!(revealed.instance, before.zone(from)[hidden - 1].instance);
        assert!(!before.zone(from)[hidden - 1].face_up && revealed.face_up);
        table.undo();
        assert_eq!(table.game.view(), before.view());
        table.redo();
        assert!(table.game.zone(from).last().unwrap().face_up);
        checkpoint(&table)?;
    }
    Ok(())
}

#[test]
fn yukon_cells_keeps_the_yukon_deal_but_never_accepts_a_stack_in_a_cell() -> std::io::Result<()> {
    let mut table = GenericTable::new(YUKON_CELLS, 0)?;
    let legacy = GenericTable::new(YUKON, 0)?;
    let spec = table.game.spec();
    let cells = spec.zones_of(ZoneRole::Cell);
    let columns = spec.zones_of(ZoneRole::Tableau);
    let legacy_columns = legacy.game.spec().zones_of(ZoneRole::Tableau);
    for (&now, old) in columns.iter().zip(legacy_columns) {
        assert_eq!(table.game.zone(now), legacy.game.zone(old));
    }
    assert_eq!(cells.len(), 2);
    let from = columns[1];
    let card = *table.game.zone(from).last().unwrap();
    let home = spec
        .zones_of(ZoneRole::Foundation)
        .into_iter()
        .find(|&zone| spec.zones[zone.index()].fixed_suit == Some(card.card.suit))
        .unwrap();
    assert!(!table.game.can_apply(move_cards(from, 2, cells[0])));
    transfer(&mut table, from, 1, cells[0]);
    assert_eq!(table.game.zone(cells[0]), &[card]);
    assert!(!table.game.can_apply(move_cards(columns[2], 1, cells[0])));
    transfer(&mut table, cells[0], 1, cells[1]);
    transfer(&mut table, cells[1], 1, home);
    assert_eq!(table.game.zone(home), &[card]);
    assert!(!table.game.can_apply(move_cards(home, 1, cells[0])));
    checkpoint(&table)
}

#[test]
fn russian_point_deals_three_full_rows_then_six_cards_and_never_recycles() -> std::io::Result<()> {
    let mut table = GenericTable::new(RUSSIAN_POINT, 0)?;
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let seed_view = table.game.clone();
    for remaining in [20, 13, 6, 0] {
        let action = hit(&table, stock, table.game.zone(stock).len() - 1);
        table.activate(action);
        assert_eq!(table.game.zone(stock).len(), remaining);
    }
    for (i, &zone) in columns.iter().enumerate() {
        assert_eq!(
            table.game.zone(zone).len(),
            seed_view.zone(zone).len() + if i < 6 { 4 } else { 3 }
        );
        assert!(table.game.zone(zone).last().unwrap().face_up);
    }
    assert_eq!(table.game.move_count(), 4);
    assert!(!table.game.can_apply(Action::DealRow));
    assert!(!table.game.can_apply(Action::Redeal));
    table.undo();
    assert_eq!(table.game.zone(stock).len(), 6);
    table.redo();
    assert!(table.game.zone(stock).is_empty());
    assert_eq!(table.save()?.actions, [Action::DealRow; 4]);
    checkpoint(&table)
}

#[test]
fn hawaiian_plays_only_the_reserve_top_and_does_not_refill_it() -> std::io::Result<()> {
    let mut table = GenericTable::new(HAWAIIAN, 0)?;
    let reserve = table.game.spec().first_of(ZoneRole::Reserve).unwrap();
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let before = table.game.zone(reserve).to_vec();
    assert_eq!(before.len(), 54);
    assert!(before.iter().all(|card| card.face_up));
    assert!(!table.game.can_apply(move_cards(reserve, 2, columns[6])));
    transfer(&mut table, reserve, 1, columns[6]);
    assert_eq!(table.game.zone(reserve), &before[..53]);
    assert_eq!(table.game.zone(columns[6]).last(), before.last());
    assert!(!table.game.can_apply(move_cards(columns[6], 1, reserve)));
    checkpoint(&table)
}

#[test]
fn moosehide_carries_unordered_same_colour_tail_on_a_different_suit() -> std::io::Result<()> {
    let mut table = GenericTable::new(MOOSEHIDE, 0)?;
    let legacy = GenericTable::new(YUKON, 0)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let legacy_cols = legacy.game.spec().zones_of(ZoneRole::Tableau);
    let before = table.game.clone();
    let from = columns[6];
    let to = columns[2];
    let hidden = before.zone(from).len() - 5;
    let tail = &before.zone(from)[hidden..];
    let start = tail[0].card;
    let dest = before.zone(to).last().unwrap().card;
    assert_ne!(start.suit, dest.suit);
    assert_eq!(start.suit.is_red(), dest.suit.is_red());
    assert_eq!(start.rank.value() + 1, dest.rank.value());
    assert!(tail
        .windows(2)
        .any(|p| p[0].card.rank.value() != p[1].card.rank.value() + 1));
    assert!(!legacy
        .game
        .can_apply(move_cards(legacy_cols[6], 5, legacy_cols[2])));
    assert!(!table.game.can_apply(move_cards(columns[3], 2, columns[5])));
    transfer(&mut table, from, 5, to);
    assert_eq!(&table.game.zone(to)[before.zone(to).len()..], tail);
    let exposed = table.game.zone(from).last().unwrap();
    assert_eq!(exposed.instance, before.zone(from)[hidden - 1].instance);
    assert!(exposed.face_up && !before.zone(from)[hidden - 1].face_up);
    let moved = table.game.clone();
    table.undo();
    assert_eq!(table.game.view(), before.view());
    table.redo();
    assert_eq!(table.game.view(), moved.view());
    checkpoint(&table)
}

#[test]
fn brisbane_moves_same_colour_contact_or_unordered_tail() -> std::io::Result<()> {
    for (count, dest) in [(1, 0), (2, 1)] {
        let mut table = GenericTable::new(BRISBANE, 0)?;
        let columns = table.game.spec().zones_of(ZoneRole::Tableau);
        let before = table.game.clone();
        let pile = before.zone(columns[2]);
        let tail = &pile[pile.len() - usize::from(count)..];
        let onto = before.zone(columns[dest]).last().unwrap().card;
        assert_eq!(tail[0].card.rank.value() + 1, onto.rank.value());
        if count == 1 {
            assert_eq!(tail[0].card.suit.is_red(), onto.suit.is_red());
        } else {
            assert_ne!(tail[0].card.rank.value(), tail[1].card.rank.value() + 1);
        }
        transfer(&mut table, columns[2], count, columns[dest]);
        assert_eq!(
            &table.game.zone(columns[dest])[before.zone(columns[dest]).len()..],
            tail
        );
        checkpoint(&table)?;
        table.undo();
        assert_eq!(table.game.view(), before.view());
    }
    Ok(())
}

#[test]
fn queenie_deals_three_full_rows_and_one_partial_row() -> std::io::Result<()> {
    let mut table = GenericTable::new(QUEENIE, 0)?;
    let spec = table.game.spec();
    let columns = spec.zones_of(ZoneRole::Tableau);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let opening = table.game.clone();
    for remaining in [17, 10, 3] {
        table.draw();
        assert_eq!(table.game.zone(stock).len(), remaining);
    }
    let before = table.game.clone();
    table.draw();
    assert!(table.game.zone(stock).is_empty());
    assert_eq!(
        columns
            .iter()
            .map(|&z| table.game.zone(z).len())
            .collect::<Vec<_>>(),
        [5, 6, 7, 7, 8, 9, 10]
    );
    for (i, &z) in columns.iter().enumerate() {
        let pile = table.game.zone(z);
        assert!(pile.iter().all(|c| c.face_up));
        assert_eq!(pile.len() - before.zone(z).len(), usize::from(i < 3));
    }
    assert!(!table.game.can_apply(Action::DealRow));
    checkpoint(&table)?;
    table.undo();
    assert_eq!(table.game.view(), before.view());
    for _ in 0..3 {
        table.undo();
    }
    assert_eq!(table.game.view(), opening.view());
    Ok(())
}

#[test]
fn stepped_stock_yukon_siblings_keep_dealt_ids_and_differ_only_in_visibility() -> std::io::Result<()>
{
    use solgame_app::host::Projection;
    for (closed_id, open_id, width, stock_count, full, last) in [
        ("lexington-harp", "brunswick", 8, 68, 8, 4),
        ("mississippi", "griffon", 7, 76, 10, 6),
    ] {
        let closed = GenericTable::new(closed_id, 0)?;
        let open = GenericTable::new(open_id, 0)?;
        let cols = closed.game.spec().zones_of(ZoneRole::Tableau);
        let homes = closed.game.spec().zones_of(ZoneRole::Foundation);
        let stock = closed.game.spec().first_of(ZoneRole::Stock).unwrap();
        assert_eq!(cols.len(), width);
        assert_eq!(homes.len(), 8);
        assert!(homes.iter().all(|&home| closed.game.zone(home).is_empty()));
        for suit in solgame_core::Suit::ALL {
            assert_eq!(
                homes
                    .iter()
                    .filter(|zone| closed.game.spec().zones[zone.index()].fixed_suit == Some(suit))
                    .count(),
                2
            );
        }
        assert!(closed.game.spec().first_of(ZoneRole::Waste).is_none());
        assert_eq!(closed.game.zone(stock), open.game.zone(stock));
        assert_eq!(closed.game.zone(stock).len(), stock_count);
        for (i, &col) in cols.iter().enumerate() {
            let (concealed, visible) = (closed.game.zone(col), open.game.zone(col));
            assert_eq!(concealed.len(), i + 1);
            assert!(concealed[i].face_up && concealed[..i].iter().all(|state| !state.face_up));
            assert!(visible.iter().all(|state| state.face_up));
            assert!(concealed
                .iter()
                .zip(visible)
                .all(|(a, b)| a.instance == b.instance));
        }
        for id in [closed_id, open_id] {
            for screen in [vec2(640., 360.), vec2(1280., 720.)] {
                let mut table = GenericTable::new(id, 0)?;
                let initial = table.game.clone();
                let projection = Projection::fit(screen, vec2(1000., 685.), 0., 1., vec2(0., 0.));
                let bounds = projection.bounds();
                board::set_visible_span(bounds.x, bounds.w);
                // Prove initial move availability does not block the stock action.
                assert!(table
                    .game
                    .legal_actions()
                    .iter()
                    .any(|a| matches!(a, Action::Move { .. })));
                for row in 0..=full {
                    let geometry = GenericBoard::for_game(&table.game);
                    let layout = geometry.slot(stock).unwrap();
                    let device = projection.device(layout.center());
                    assert!(
                        device.x >= 0.
                            && device.x < screen.x
                            && device.y >= 0.
                            && device.y < screen.y
                    );
                    let target = geometry
                        .hit(&table.game, projection.logical(device))
                        .unwrap();
                    assert_eq!(target.zone, stock);
                    let n = if row < full { width } else { last };
                    let dealt: Vec<_> = table
                        .game
                        .zone(stock)
                        .iter()
                        .rev()
                        .take(n)
                        .map(|card| card.instance)
                        .collect();
                    table.activate(Spot {
                        zone: stock,
                        index: target.index,
                    });
                    assert_eq!(table.game.move_count(), row + 1);
                    for (i, &col) in cols.iter().enumerate() {
                        assert_eq!(table.game.zone(col).len(), i + 1 + row + usize::from(i < n));
                        if let Some(instance) = dealt.get(i) {
                            let card = table.game.zone(col).last().unwrap();
                            assert!(card.face_up);
                            assert_eq!(&card.instance, instance);
                        }
                    }
                }
                assert!(table.game.zone(stock).is_empty());
                assert!(!table.game.can_apply(Action::DealRow));
                let geometry = GenericBoard::for_game(&table.game);
                for zone in &table.game.view().zones {
                    let index = zone.cards.len().saturating_sub(1);
                    hit(&table, zone.id, index);
                    let point = geometry
                        .card_rects(&table.game, zone.id)
                        .last()
                        .copied()
                        .unwrap_or_else(|| geometry.slot(zone.id).unwrap())
                        .center();
                    let device = projection.device(point);
                    assert!(
                        device.x >= 0.
                            && device.x < screen.x
                            && device.y >= 0.
                            && device.y < screen.y,
                        "{id} {:?} {device:?}",
                        zone.id
                    );
                }
                checkpoint(&table)?;
                for _ in 0..=full {
                    table.undo();
                }
                assert_eq!(table.game.view(), initial.view());
            }
        }
    }
    board::set_visible_span(0., 1000.);
    Ok(())
}

#[test]
fn stepped_stock_yukon_moves_unordered_tails_and_deals_across_vacancies() -> std::io::Result<()> {
    for id in ["lexington-harp", "mississippi"] {
        let mut saw_flip = false;
        let mut saw_vacant_deal = false;
        for seed in 0..128 {
            let mut table = GenericTable::new(id, seed)?;
            if !saw_vacant_deal {
                let cols = table.game.spec().zones_of(ZoneRole::Tableau);
                let first = cols[0];
                if let Some(Action::Move { from, to, count: 1 }) = table.game.legal_actions().into_iter().find(|action| {
                    matches!(action, Action::Move { from, count: 1, .. } if *from == first)
                }) {
                    transfer(&mut table, from, 1, to);
                    assert!(table.game.zone(first).is_empty());
                    assert!(table.game.can_apply(Action::DealRow));
                    table.game.apply(Action::DealRow).unwrap();
                    assert_eq!(table.game.zone(first).len(), 1);
                    saw_vacant_deal = true;
                }
            }
            if !saw_flip {
                let mut table = GenericTable::new(id, seed)?;
                // First row creates two-card face-up tails over hidden cards.
                let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
                let stock_hit = hit(&table, stock, table.game.zone(stock).len() - 1);
                table.activate(stock_hit);
                for a in table.game.legal_actions() {
                    let Action::Move { from, to, count: 2 } = a else {
                        continue;
                    };
                    if table.game.spec().zones[to.index()].role != ZoneRole::Tableau {
                        continue;
                    }
                    let source = table.game.zone(from);
                    if source.len() <= 2 || source[source.len() - 3].face_up {
                        continue;
                    }
                    let tail = &source[source.len() - 2..];
                    if tail[0].card.rank.value() == tail[1].card.rank.value() + 1
                        && tail[0].card.suit.is_red() != tail[1].card.suit.is_red()
                    {
                        continue;
                    }
                    let before = table.game.clone();
                    transfer(&mut table, from, 2, to);
                    assert!(table.game.zone(from).last().unwrap().face_up);
                    checkpoint(&table)?;
                    table.undo();
                    assert_eq!(table.game.view(), before.view());
                    saw_flip = true;
                    break;
                }
            }
            if saw_flip && saw_vacant_deal {
                break;
            }
        }
        assert!(saw_flip && saw_vacant_deal, "{id}");
    }
    Ok(())
}

#[test]
fn packed_stock_profiles_keep_visibility_layout_and_full_rows() -> std::io::Result<()> {
    for (id, height, open, rows, has_cell) in [
        ("gypsy", 3, 1, 10, false),
        ("yeast-dough", 3, 3, 10, false),
        ("nomad", 4, 4, 9, true),
    ] {
        let mut table = GenericTable::new(id, 0)?;
        let initial = table.game.clone();
        let spec = initial.spec();
        let columns = spec.zones_of(ZoneRole::Tableau);
        let homes = spec.zones_of(ZoneRole::Foundation);
        let cell = spec.first_of(ZoneRole::Cell);
        let stock = spec.first_of(ZoneRole::Stock).unwrap();
        assert_eq!(columns.len(), 8);
        assert_eq!(homes.len(), 8);
        assert_eq!(cell.is_some(), has_cell);
        assert_eq!(initial.zone(stock).len(), rows * 8);
        assert!(spec.first_of(ZoneRole::Waste).is_none());
        for (i, &home) in homes.iter().enumerate() {
            assert_eq!(
                spec.zones[home.index()].fixed_suit,
                Some(solgame_core::Suit::ALL[i / 2])
            );
        }
        for &column in &columns {
            let cards = initial.zone(column);
            assert_eq!(cards.len(), height);
            assert!(cards[..height - open].iter().all(|c| !c.face_up));
            assert!(cards[height - open..].iter().all(|c| c.face_up));
        }
        if let Some(cell) = cell {
            assert!(initial.zone(cell).is_empty());
            assert_eq!(spec.zones[cell.index()].capacity, Some(1));
        }
        for (left, span) in [(0., 1000.), (-280., 1560.)] {
            board::set_visible_span(left, span);
            for zone in &initial.view().zones {
                hit(&table, zone.id, zone.cards.len().saturating_sub(1));
            }
        }
        for row in 0..rows {
            let cards: Vec<_> = table
                .game
                .zone(stock)
                .iter()
                .rev()
                .take(8)
                .map(|c| c.instance)
                .collect();
            let spot = hit(&table, stock, table.game.zone(stock).len() - 1);
            table.activate(spot);
            assert_eq!(table.game.move_count(), row + 1);
            for (&column, instance) in columns.iter().zip(cards) {
                let top = table.game.zone(column).last().unwrap();
                assert!(top.face_up);
                assert_eq!(top.instance, instance);
            }
        }
        assert!(!table.game.can_apply(Action::DealRow));
        assert!(table.game.zone(stock).is_empty());
        checkpoint(&table)?;
        for _ in 0..rows {
            table.undo();
        }
        assert_eq!(table.game.view(), initial.view());
    }
    board::set_visible_span(0., 1000.);
    Ok(())
}

#[test]
fn packed_stock_routes_check_runs_flips_and_nomad_cell() -> std::io::Result<()> {
    use solgame_core::Rank;
    let mut saw_packed = false;
    let mut saw_loose = false;
    let mut saw_flip = false;
    let mut saw_vacancy = false;
    let mut saw_home = false;
    let mut saw_takeback = false;
    for seed in 0..1024 {
        let yeast = GenericTable::new("yeast-dough", seed)?;
        let ys = yeast.game.spec().zones_of(ZoneRole::Tableau);
        for col in ys {
            let tail = &yeast.game.zone(col)[1..];
            let (bottom, top) = (tail[0].card, tail[1].card);
            let packed = bottom.rank.value() == top.rank.value() + 1
                && bottom.suit.is_red() != top.suit.is_red();
            assert_eq!(yeast.game.can_lift(col, 2), packed);
            saw_packed |= packed;
            saw_loose |= !packed;
        }
        if !saw_flip {
            let mut table = GenericTable::new("gypsy", seed)?;
            if let Some(Action::Move { from, to, count: 1 }) = table
                .game
                .legal_actions()
                .into_iter()
                .find(|a| matches!(a, Action::Move { count: 1, .. }))
            {
                transfer(&mut table, from, 1, to);
                assert!(table.game.zone(from).last().unwrap().face_up);
                saw_flip = true;
            }
        }
        if !saw_vacancy {
            let mut table = GenericTable::new("yeast-dough", seed)?;
            if let Some(Action::Move { from, to, count: 3 }) = table
                .game
                .legal_actions()
                .into_iter()
                .find(|a| matches!(a, Action::Move { count: 3, .. }))
            {
                transfer(&mut table, from, 3, to);
                assert!(table.game.zone(from).is_empty());
                let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
                let spot = hit(&table, stock, table.game.zone(stock).len() - 1);
                table.activate(spot);
                assert_eq!(table.game.zone(from).len(), 1);
                checkpoint(&table)?;
                saw_vacancy = true;
            }
        }
        if !saw_home || !saw_takeback {
            let mut table = GenericTable::new("nomad", seed)?;
            let spec = table.game.spec();
            let cols = spec.zones_of(ZoneRole::Tableau);
            let homes = spec.zones_of(ZoneRole::Foundation);
            let cell = spec.first_of(ZoneRole::Cell).unwrap();
            let ace = cols.iter().find_map(|&col| {
                let card = table.game.zone(col).last()?.card;
                (card.rank == Rank::Ace).then_some((col, card.suit))
            });
            if let Some((source, suit)) = ace {
                let same: Vec<_> = homes
                    .iter()
                    .copied()
                    .filter(|home| spec.zones[home.index()].fixed_suit == Some(suit))
                    .collect();
                let wrong = *homes
                    .iter()
                    .find(|home| spec.zones[home.index()].fixed_suit != Some(suit))
                    .unwrap();
                assert!(!table.game.can_apply(move_cards(source, 1, wrong)));
                transfer(&mut table, source, 1, same[0]);
                assert!(!table.game.can_apply(move_cards(same[0], 1, wrong)));
                transfer(&mut table, same[0], 1, same[1]);
                transfer(&mut table, same[1], 1, cell);
                assert!(!table.game.can_apply(move_cards(source, 1, cell)));
                transfer(&mut table, cell, 1, same[0]);
                assert!(table.game.zone(cell).is_empty());
                if let Some(&target) = cols
                    .iter()
                    .find(|&&col| table.game.can_apply(move_cards(same[0], 1, col)))
                {
                    transfer(&mut table, same[0], 1, target);
                    saw_takeback = true;
                }
                checkpoint(&table)?;
                saw_home = true;
            }
        }
        if saw_packed && saw_loose && saw_flip && saw_vacancy && saw_home && saw_takeback {
            break;
        }
    }
    assert_eq!(
        (
            saw_packed,
            saw_loose,
            saw_flip,
            saw_vacancy,
            saw_home,
            saw_takeback
        ),
        (true, true, true, true, true, true)
    );
    Ok(())
}
