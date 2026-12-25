use super::*;
use crate::ui::history_dialog::{HISTORY_CLOSE, HISTORY_FILTER, HISTORY_GAME, HISTORY_VIEW};
#[test]
fn compact_chrome_leaves_playable_panels_clear_at_narrow_and_nominal_widths() {
    use solgame_app::board::{BoardLayout, TableauView};

    struct Dense;
    impl TableauView for Dense {
        fn column_count(&self) -> usize {
            1
        }
        fn face_up(&self, _: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
            std::iter::repeat_n(true, 13)
        }
    }

    for screen in [vec2(640., 720.), vec2(W, H)] {
        let viewport = Viewport::new(screen, vec2(W, H));
        let visible = viewport::visible();
        let screen_point =
            |point: Vec2| (point - vec2(visible.x, visible.y)) * (screen.x / visible.w);
        for tool in [chrome::Tool::New, chrome::Tool::Help, chrome::Tool::Draw] {
            assert!(tool
                .rect()
                .contains(viewport.pointer(screen_point(tool.rect().center()))));
        }

        let mut draw_three = GenericTable::new("klondike-draw3", 42).unwrap();
        draw_three.draw();
        let waste = draw_three.game.spec().first_of(ZoneRole::Waste).unwrap();
        let fan = GenericBoard::new(&draw_three.game, generic_layout(&draw_three))
            .card_rects(&draw_three.game, waste);
        assert!(fan[0].top() > chrome::HEADER);
        for layout in [
            BoardLayout::KLONDIKE,
            BoardLayout::FREECELL,
            BoardLayout::SEAHAVEN,
            BoardLayout::EIGHT_OFF,
            BoardLayout::SPIDER,
            BoardLayout::SPIDERETTE,
        ] {
            assert!(layout.top > chrome::HEADER);
            let last = layout.column(&Dense, 0)[12];
            assert!(last.bottom() < chrome::message_top());
            let near_bottom = vec2(last.center().x, last.bottom() - 0.5);
            assert_eq!(
                layout.hit_tableau(&Dense, viewport.pointer(screen_point(near_bottom))),
                Some((0, 12))
            );
        }
        assert!(
            solgame_app::pyramid_board::pyramid_rects().all(|(_, card)| {
                card.top() > chrome::HEADER && card.bottom() < chrome::message_top()
            })
        );
    }
}

#[test]
fn history_and_checkpoint_screens_fit_every_window_shape() {
    let inside = |panel: Rect, parts: &[Rect]| {
        for part in parts {
            assert!(
                panel.contains(part.point()) && panel.contains(part.point() + part.size()),
                "{part:?} leaves {panel:?}"
            );
        }
    };
    let mut history = vec![
        HISTORY_CLOSE,
        HISTORY_VIEW,
        HISTORY_FILTER,
        HISTORY_GAME,
        history_replay::BUTTON,
        statistics::RESET,
        statistics::ALL,
        statistics::row(0),
        statistics::row(statistics::ROWS - 1),
        history_replay::row(0),
        history_replay::row(history_replay::PAGE - 1),
    ];
    inside(HISTORY_PANEL, &history);
    history.push(HISTORY_PANEL);
    viewport::assert_modal_fits(
        |client| {
            viewport::ModalFrame::at(
                client,
                HISTORY_PANEL.size(),
                HISTORY_PANEL.h,
                HISTORY_PANEL.point(),
            )
        },
        &history,
    );
    let checkpoint = [CHECKPOINT_PANEL, CHECKPOINT_CANCEL, CHECKPOINT_CONFIRM];
    inside(CHECKPOINT_PANEL, &checkpoint[1..]);
    viewport::assert_modal_fits(
        |client| {
            viewport::ModalFrame::at(
                client,
                CHECKPOINT_PANEL.size(),
                CHECKPOINT_PANEL.h,
                CHECKPOINT_PANEL.point(),
            )
        },
        &checkpoint,
    );
}

#[test]
fn checkpoint_buttons_use_the_dialog_pointer_not_the_board_pointer() {
    let confirm = CHECKPOINT_CONFIRM.center();
    let outside = vec2(-50., -50.);
    // A board-space point over Confirm does nothing if the dialog pointer is elsewhere.
    let press = |mouse, dialog_mouse| {
        let (command, cancelled) = checkpoint_input(
            Some(CheckpointCommand::Save),
            false,
            false,
            false,
            true,
            mouse,
            dialog_mouse,
        );
        (command.is_some(), cancelled)
    };
    assert_eq!(press(confirm, outside), (false, true));
    assert_eq!(press(outside, confirm), (true, false));
}

#[test]
fn header_targets_never_overlap_toolbar_or_each_other() {
    let header = [
        MODE_RECT,
        catalog::BUTTON,
        HISTORY_RECT,
        HELP_RECT,
        appearance_panel::BUTTON,
        SAVE_RECT,
        RESUME_RECT,
    ];
    for (index, rect) in header.iter().enumerate() {
        assert!(rect.y + rect.h < chrome::HEADER);
        assert!(rect.x + rect.w < W);
        for other in header.iter().skip(index + 1) {
            assert!(!rect.overlaps(other));
        }
    }
}

#[test]
fn checkpoint_mouse_route_uses_same_confirmation_and_consumes_dismissal() {
    let center = |r: Rect| vec2(r.x + r.w / 2., r.y + r.h / 2.);
    for (rect, command, save_key, resume_key) in [
        (SAVE_RECT, CheckpointCommand::Save, true, false),
        (RESUME_RECT, CheckpointCommand::Resume, false, true),
    ] {
        let press =
            |pending, mouse| checkpoint_input(pending, false, false, false, true, mouse, mouse);
        let initial = press(None, center(rect));
        assert!(
            initial
                == checkpoint_input(
                    None,
                    save_key,
                    resume_key,
                    false,
                    false,
                    Vec2::ZERO,
                    Vec2::ZERO
                )
        );
        assert!(initial == (Some(command), false));
        assert!(press(Some(command), center(CHECKPOINT_CONFIRM)) == initial);
        assert!(press(Some(command), center(CHECKPOINT_CANCEL)) == (None, true));
        assert!(press(Some(command), center(rect)) == (None, true));
        assert!(press(Some(command), vec2(30., 297.)) == (None, true));
        assert!(
            checkpoint_input(None, false, false, false, false, center(rect), center(rect))
                == (None, false)
        );
    }
}

#[test]
fn key_and_filtered_mouse_share_route_and_modal_close_only() {
    let center = |r: Rect| vec2(r.x + r.w / 2., r.y + r.h / 2.);
    for rect in [
        catalog::BUTTON,
        HISTORY_RECT,
        HISTORY_CLOSE,
        HISTORY_VIEW,
        HELP_RECT,
        ui::help_dialog::HELP_CLOSE,
    ] {
        assert!(shortcut(true, false, Vec2::ZERO, rect));
        assert!(shortcut(false, true, center(rect), rect));
        assert!(!shortcut(false, false, center(rect), rect));
    }
    assert!(!shortcut(false, true, center(HISTORY_RECT), HISTORY_CLOSE));
    assert!(!shortcut(false, true, center(HISTORY_CLOSE), HISTORY_RECT));
}
#[test]
fn two_suit_spider_checkpoint_replaces_only_after_confirmation() -> std::io::Result<()> {
    use solgame_core::engine::Game as _;
    let mut table = GenericTable::new("klondike-draw3", 42)?;
    table.draw();
    let klondike = table.save()?;
    let root = std::env::temp_dir().join(format!("solgame-two-suit-router-{:?}", klondike.attempt));
    let path = root.join("checkpoint");
    let store = Store::new(path.clone());
    let history = Ok(History::new(root.join("history")));

    let start = GenericTable::new("spider-2suit", 42)?;
    let mut played = GenericTable::new("spider-2suit", 42)?;
    played.execute(EngineAction::DealRow).unwrap();
    let checkpoint = played.save()?;
    store.save_generic(&klondike)?;
    store.save_generic(&checkpoint)?;

    let mut pending = Dialogs::new(host::WindowId(1));
    assert!(!accept_checkpoint(&mut pending, CheckpointCommand::Resume));
    assert_eq!(table.save()?.attempt, klondike.attempt);
    assert!(accept_checkpoint(&mut pending, CheckpointCommand::Resume));
    PreparedCheckpoint::load(&store, &history, false)
        .unwrap()
        .install(&mut table);
    let active = &mut table;
    assert_eq!(active.game.spec().id.as_str(), "spider-2suit");
    assert_eq!(active.game.seed(), 42);
    let mut dealt = start.game.clone();
    dealt.apply(EngineAction::DealRow).unwrap();
    assert_eq!(active.game.view(), dealt.view());
    assert_eq!(active.save()?.attempt, checkpoint.attempt);
    active.undo();
    assert_eq!(active.game.view(), start.game.view());

    let mut corrupt = std::fs::read(&path)?;
    corrupt.pop();
    std::fs::write(&path, &corrupt)?;
    assert!(PreparedCheckpoint::load(&store, &history, false).is_err());
    // An unreadable slot is never overwritten.
    assert!(store.save_generic(&klondike).is_err());
    Ok(())
}

#[test]
fn new_klondike_keeps_choice_and_undo_pauses_without_replaying() {
    use solgame_core::engine::assist::safe_foundation_action;
    let deal = |seed| GenericTable::new("klondike-draw1", seed).unwrap();
    let seed = (0..256)
        .find(|&seed| safe_foundation_action(&deal(seed + 1).game).is_some())
        .unwrap();
    let mut table = deal(seed);
    let mut confirm = None;
    table.toggle_autoplay();
    assert!(table.autoplay_enabled() && table.autoplay);
    let old_attempt = table.attempt_state().0;
    assert!(!command(&mut table, Action::New, &mut confirm));
    assert_eq!(table.attempt_state().0, old_attempt);
    assert!(command(&mut table, Action::New, &mut confirm));
    assert_ne!(table.attempt_state().0, old_attempt);
    assert_eq!(table.game.seed(), seed + 1);
    assert_eq!(table.game.move_count(), 0);
    table.tick_finish();
    assert_eq!(table.game.move_count(), 0);
    assert!(table.autoplay_enabled() && table.autoplay);

    table.tick_autoplay();
    assert_eq!(table.game.move_count(), 1);
    assert!(!command(&mut table, Action::Undo, &mut confirm));
    assert!(table.autoplay_enabled());
    assert!(!table.autoplay);
    table.tick_autoplay();
    assert_eq!(table.game.move_count(), 0);
    assert!(AutoIndicator::new(table.autoplay_enabled(), table.autoplay) == AutoIndicator::Paused);

    // Explicit Off from a paused run, then a confirmed fresh deal stays Off.
    assert!(!command(&mut table, Action::Auto, &mut confirm));
    assert!(!table.autoplay_enabled());
    assert!(!command(&mut table, Action::New, &mut confirm));
    assert!(command(&mut table, Action::New, &mut confirm));
    table.tick_autoplay();
    assert_eq!(table.game.move_count(), 0);
    assert!(!table.autoplay_enabled() && !table.autoplay);
}

#[test]
fn a_command_ends_a_finish_run_even_when_it_is_then_cancelled() {
    use solgame_core::engine::assist::finish_plan;
    let mut table = GenericTable::new("klondike-draw1", 5).unwrap();
    let tableau = table.game.spec().zones_of(ZoneRole::Tableau);
    let homes = table.game.spec().zones_of(ZoneRole::Foundation);
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    // Play the shared winning deal until Finish has something to do.
    for token in
        include_str!("../../../solgame-core/tests/fixtures/seed-5.replay").split_whitespace()
    {
        if finish_plan(&table.game).is_some_and(|plan| plan.len() > 1) {
            break;
        }
        let action = match token.split_once('>') {
            None => EngineAction::Draw,
            Some((from, to)) => {
                let (name, index) = from.split_once('.').map_or((from, None), |(n, i)| {
                    (n, Some(i.parse::<usize>().unwrap() - 1))
                });
                let zone = |name: &str| match name {
                    "W" => waste,
                    "C" | "D" | "H" | "S" => *homes
                        .iter()
                        .find(|zone| {
                            table.game.spec().zones[zone.index()]
                                .fixed_suit
                                .is_some_and(|suit| format!("{suit:?}").starts_with(name))
                        })
                        .unwrap(),
                    n => tableau[n.parse::<usize>().unwrap() - 1],
                };
                let (from, to) = (zone(name), zone(to));
                let count = index.map_or(1, |index| table.game.zone(from).len() - index);
                EngineAction::Move {
                    from,
                    to,
                    count: count as u8,
                }
            }
        };
        table.execute(action).unwrap();
    }
    let mut confirm = None;
    assert!(!command(&mut table, Action::Finish, &mut confirm));
    assert!(table.is_finishing());
    assert!(!command(&mut table, Action::New, &mut confirm));
    assert!(confirm == Some(Action::New));
    assert!(!table.is_finishing());
}

#[test]
fn shared_catalog_launch_inherits_auto_but_shared_resume_does_not_arm_it() {
    let mut table = GenericTable::new("klondike-draw1", 0).unwrap();
    let variant = solgame_app::spec_game::SpecGame::from_id("alaska").unwrap();
    replace_catalog_deal(&mut table, variant);
    table.inherit_autoplay(true, true);
    assert!(table.autoplay_enabled() && table.autoplay);
    assert!(AutoIndicator::new(table.autoplay_enabled(), table.autoplay) == AutoIndicator::On);
    table.inherit_autoplay(true, false);
    table.advance_autoplay(100., false);
    assert!(table.autoplay_enabled() && !table.autoplay);
    assert_eq!(table.game.move_count(), 0);
    assert!(AutoIndicator::new(table.autoplay_enabled(), table.autoplay) == AutoIndicator::Paused);
}

#[test]
fn catalog_switch_keeps_auto_across_game_families() {
    let mut table = GenericTable::new("klondike-draw1", 0).unwrap();
    let mut confirm = None;
    command(&mut table, Action::Auto, &mut confirm);
    let mut choice = table.autoplay_enabled();
    // These are the catalog replacement and inheritance calls made by the real input path.
    for variant in [
        spider_spec("freecell"),
        spider_spec("spiderette"),
        SpecGame::DRAW_THREE,
    ] {
        replace_catalog_deal(&mut table, variant);
        table.inherit_autoplay(choice, true);
        assert!(table.autoplay_enabled(), "{variant:?}");
    }
    assert_eq!(table.game.move_count(), 0);
    command(&mut table, Action::Auto, &mut confirm);
    choice = table.autoplay_enabled();
    assert!(!choice);
    replace_catalog_deal(&mut table, spider_spec("bakers"));
    table.inherit_autoplay(choice, true);
    table.advance_autoplay(1000., false);
    assert!(!table.autoplay_enabled() && !table.autoplay);
    assert_eq!(table.game.move_count(), 0);
}
