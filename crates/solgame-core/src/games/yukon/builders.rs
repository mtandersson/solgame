//! Common recipes for Yukon-style tableaus, feeds, and openings.

use std::sync::Arc;

use crate::engine::klondike;
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Suit;

pub(super) const ANY: Link = Link {
    rank: RankStep::Any,
    colour: ColourRule::Any,
    suit: SuitRule::Any,
};

pub(super) fn row_stock_yukon(identity: BuiltinIdentity, columns: u8, open: bool) -> Arc<GameSpec> {
    use ZoneRole::{Stock, Tableau};
    let mut spec = wide_yukon(identity);
    spec.zones
        .retain(|zone| zone.role != Tableau || zone.grid.0 < columns);
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Foundation {
            zone.grid.0 += 1;
        }
    }
    spec.zones
        .push(ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)));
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
        DealStep::Rest {
            role: Stock,
            face_up: false,
        },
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
    checked(spec)
}

pub(super) fn opening<const N: usize>(columns: [(u8, u8); N]) -> DealStep {
    DealStep::OpenTails {
        role: ZoneRole::Tableau,
        columns: columns.into(),
    }
}

pub(super) fn renamed(source: Arc<GameSpec>, identity: BuiltinIdentity) -> GameSpec {
    let mut spec = Arc::unwrap_or_clone(source);
    spec.id = GameId::new(identity.key);
    spec.title = identity.title.into();
    // These recipes take cards home permanently; the older variants keep their own rules.
    spec.rules.retain(|rule| rule.from != ZoneRole::Foundation);
    spec
}

pub(super) fn checked(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in Yukon rules are valid");
    Arc::new(spec)
}

pub(super) fn wide_yukon(identity: BuiltinIdentity) -> GameSpec {
    let mut spec = renamed(klondike::yukon(), identity);
    spec.decks = 2;
    spec.zones = (0..10)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect();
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
