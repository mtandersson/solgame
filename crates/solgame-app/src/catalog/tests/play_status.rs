use super::*;
use solgame_app::history::{AttemptId, Deal, Win};

fn record(variant: Variant, serial: u64) -> Win {
    let mut bytes = [0; 28];
    bytes[..8].copy_from_slice(&serial.to_le_bytes());
    Win {
        attempt: AttemptId::from_bytes(&bytes).unwrap(),
        deal: Deal {
            variant: variant.history_variant(),
            shuffle_version: 1,
            seed: serial,
        },
        elapsed_ms: 10,
        moves: 3,
        score: None,
    }
}

fn games(picker: &mut Catalog, status: PlayStatus) -> Vec<Variant> {
    let at = PlayStatus::ALL.iter().position(|&s| s == status).unwrap();
    picker.choose_status(at + 1);
    assert_eq!(picker.status_position(), at + 1);
    assert_eq!(picker.status_count(status), Some(picker.matches.len()));
    picker.matches.iter().map(|&i| VARIANTS[i]).collect()
}

#[test]
fn status_filters_follow_history_saves_and_the_deal_on_the_table() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-play-status-{}", std::process::id()));
    let history = History::new(dir.clone());
    history.record(record(crate::spider_spec("freecell"), 1))?;
    history.record_abandoned(record(crate::spider_spec("freecell"), 2))?;
    history.record_lost(record(Variant::from_favorite_key("yukon").unwrap(), 3))?;
    history.record_abandoned(record(Variant::from_favorite_key("pyramid").unwrap(), 4))?;
    let summary = history.summary();
    std::fs::remove_dir_all(&dir)?;

    let mut picker = Catalog::new(Variant::DRAW_ONE);
    picker.stats = Some(Ok(summary?));
    let saved = VARIANTS
        .iter()
        .position(|&v| v == Variant::from_favorite_key("russian").unwrap())
        .unwrap();
    picker.saved[saved] = true;
    picker.unfinished[saved] = true;
    // A save that cannot be continued now still means the game was started.
    let parked = VARIANTS
        .iter()
        .position(|&v| v == crate::spider_spec("bakers"))
        .unwrap();
    picker.unfinished[parked] = true;
    picker.mark_live(crate::spider_spec("spider-1suit"));

    let started = games(&mut picker, PlayStatus::Started);
    assert_eq!(started.len(), 6);
    assert_eq!(
        games(&mut picker, PlayStatus::Won),
        [crate::spider_spec("freecell")]
    );
    let not_won = games(&mut picker, PlayStatus::NotWon);
    assert_eq!(not_won.len(), VARIANTS.len() - 1);
    assert!(!not_won.contains(&crate::spider_spec("freecell")));
    let going = games(&mut picker, PlayStatus::InProgress);
    assert_eq!(going.len(), 2);
    assert!(
        going.contains(&Variant::from_favorite_key("russian").unwrap())
            && going.contains(&crate::spider_spec("spider-1suit"))
    );
    let fresh = games(&mut picker, PlayStatus::Unplayed);
    assert_eq!(fresh.len() + started.len(), VARIANTS.len());
    assert!(started.iter().all(|v| !fresh.contains(v)));
    Ok(())
}

#[test]
fn status_combines_with_category_search_and_favorites_and_clears() {
    let mut picker = Catalog::new(Variant::DRAW_ONE);
    picker.stats = Some(Ok(Summary::default()));
    let spider = picker
        .families
        .iter()
        .position(|&f| f == Family::Spider)
        .unwrap();
    let not_won = PlayStatus::ALL.len();
    picker.choose_status(not_won);
    assert_eq!(picker.matches.len(), VARIANTS.len());
    // The status stays when the category changes, and its count follows.
    picker.choose_filter(FIRST_FAMILY + spider);
    assert_eq!(picker.status, Some(PlayStatus::NotWon));
    let spiders = picker.matches.len();
    assert!(spiders > 0 && spiders < VARIANTS.len());
    assert_eq!(picker.status_count(PlayStatus::Unplayed), Some(spiders));
    picker.query = "four".into();
    picker.rebuild();
    assert!(picker.matches.len() < spiders);
    // Counts for the other statuses do not depend on the chosen one.
    picker.choose_status(PlayStatus::ALL.len() - 1);
    assert!(picker.matches.is_empty());
    assert!(picker.status_count(PlayStatus::NotWon) > Some(0));
    picker.query.clear();
    picker.choose_status(0);
    assert_eq!((picker.status, picker.matches.len()), (None, spiders));

    picker.favorites = VARIANTS
        .iter()
        .map(|&v| v == Variant::from_favorite_key("yukon").unwrap())
        .collect();
    picker.choose_filter(1);
    picker.choose_status(not_won);
    assert_eq!(picker.matches.len(), 1);
}

#[test]
fn unreadable_history_is_not_reported_as_not_started() {
    let mut picker = Catalog::new(Variant::DRAW_ONE);
    picker.stats = Some(Err(()));
    picker.mark_live(Variant::DRAW_ONE);
    picker.choose_status(1);
    assert!(picker.matches.is_empty() && picker.status_unreadable());
    assert_eq!(picker.status_count(PlayStatus::Unplayed), None);
    // Saves do not depend on history.
    assert_eq!(
        games(&mut picker, PlayStatus::InProgress),
        [Variant::DRAW_ONE]
    );
}

#[test]
fn every_filter_has_its_own_space_in_both_layouts() {
    for size in [
        vec2(1000., 685.),
        vec2(1600., 1040.),
        vec2(640., 360.),
        vec2(640., 480.),
        vec2(720., 1100.),
    ] {
        let picker = Catalog::new(Variant::DRAW_ONE);
        let layout = Frame::new(size).layout;
        let filters: Vec<_> = (0..picker.filter_count())
            .map(|i| layout.rail(i))
            .chain((0..STATUS_CHIPS).map(|i| layout.chip(i)))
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
