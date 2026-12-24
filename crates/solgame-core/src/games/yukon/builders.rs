//! Common recipes for Yukon-style tableaus, feeds, and openings.

use std::sync::Arc;

use crate::engine::klondike;
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::games::spider::table::ROWS;
use crate::Suit;

pub(super) const ANY: Link = Link::ANY;

pub(super) fn row_stock_yukon(identity: BuiltinIdentity, columns: u8, open: bool) -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = wide_yukon(identity);
    spec.zones
        .retain(|zone| zone.role != Tableau || zone.grid.0 < columns);
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Foundation {
            zone.grid.0 += 1;
        }
    }
    spec.zones.push(ZoneSpec::stock((0, 0)));
    spec.deal = vec![
        // Lay the triangular undercards first, then expose one full finishing row.
        DealStep::Heights {
            role: Tableau,
            heights: (0..columns).collect(),
            face_up_tail: if open { columns } else { 0 },
        },
        DealStep::OneEach {
            role: Tableau,
            face_up: true,
        },
        DealStep::REST,
    ];
    spec.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::AllowFinalPartial,
        per_pile: 1,
        redeals: 0,
    });
    spec.flip_exposed = true;
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Tableau) {
        rule.empty = EmptyAccepts::Any;
    }
    spec.finish()
}

pub(super) fn opening<const N: usize>(columns: [(u8, u8); N]) -> DealStep {
    DealStep::OpenTails {
        role: ZoneRole::Tableau,
        columns: columns.into(),
    }
}

/// Seven columns dealt this way, and a stock that deals a row at a time.
pub(super) fn deal_rows(spec: &mut GameSpec, opening: DealStep) {
    spec.zones.push(ZoneSpec::stock((0, 0)));
    spec.deal = vec![opening, DealStep::REST];
    spec.deal_row = Some(ROWS);
}

pub(super) fn fill_gaps_with_any(spec: &mut GameSpec) {
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.empty = EmptyAccepts::Any;
        }
    }
}

pub(super) fn renamed(source: Arc<GameSpec>, identity: BuiltinIdentity) -> GameSpec {
    let mut spec = Arc::unwrap_or_clone(source);
    spec.rename(identity);
    // These recipes take cards home permanently; the older variants keep their own rules.
    spec.rules.retain(|rule| rule.from != ZoneRole::Foundation);
    spec
}

pub(super) fn wide_yukon(identity: BuiltinIdentity) -> GameSpec {
    let mut spec = renamed(klondike::yukon(), identity);
    spec.decks = 2;
    spec.zones = ZoneSpec::columns(10).collect();
    spec.zones.extend((0..8).map(|home| {
        ZoneSpec::new(
            format!("foundation{}", home + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (home, 0),
        )
        .capacity(13)
        .fixed_suit(Suit::ALL[usize::from(home) % Suit::ALL.len()])
    }));
    spec
}

pub(super) fn single_card_feed(
    spec: &GameSpec,
    from: ZoneRole,
    tableau_empty: EmptyAccepts,
) -> [MoveRule; 2] {
    [ZoneRole::Tableau, ZoneRole::Foundation].map(|to| {
        let template = spec
            .rules
            .iter()
            .find(|rule| rule.from == ZoneRole::Tableau && rule.to == to)
            .expect("Yukon routes exist");
        MoveRule {
            from,
            to,
            max_run: MaxRun::One,
            run: ANY,
            onto: template.onto,
            empty: if to == ZoneRole::Tableau {
                tableau_empty
            } else {
                template.empty
            },
        }
    })
}
