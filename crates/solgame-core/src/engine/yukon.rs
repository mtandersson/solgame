//! Open-tableau Yukon recipes. A carried suffix is face-up, not necessarily
//! ordered; only its bottom card must fit the destination.

use std::sync::Arc;

use super::{klondike, spec::*};
use crate::{Rank, Suit};

pub const BRISBANE: &str = "brisbane";
pub const QUEENIE: &str = "queenie";
pub const MOOSEHIDE: &str = "moosehide";
pub const ODESSA: &str = "odessa";
pub const DOUBLE_YUKON: &str = "double-yukon";
pub const YUKON_CELLS: &str = "yukon-cells";
pub const RUSSIAN_POINT: &str = "russian-point";
pub const HAWAIIAN: &str = "hawaiian";

const ANY: Link = Link {
    rank: RankStep::Any,
    colour: ColourRule::Any,
    suit: SuitRule::Any,
};

pub fn brisbane() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = renamed(klondike::yukon(), BRISBANE, "Brisbane");
    spec.deal = vec![
        DealStep::Heights {
            role: Tableau,
            heights: vec![0, 1, 2, 3, 4, 5, 6],
            face_up_tail: 0,
        },
        DealStep::Heights {
            role: Tableau,
            heights: vec![5, 5, 5, 4, 4, 4, 4],
            face_up_tail: 5,
        },
    ];
    for rule in &mut spec.rules {
        if rule.from == Tableau && rule.to == Tableau {
            rule.onto.colour = ColourRule::Any;
        }
    }
    checked(spec)
}

pub fn queenie() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::yukon(), QUEENIE, "Queenie");
    spec.zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    spec.deal = vec![
        opening([(1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6), (7, 7)]),
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    spec.deal_row = Some(DealRowRule {
        to: ZoneRole::Tableau,
        require_no_empty: false,
        width: DealRowWidth::AllowFinalPartial,
    });
    checked(spec)
}

pub fn moosehide() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::yukon(), MOOSEHIDE, "Moosehide");
    for rule in &mut spec.rules {
        if rule.from == ZoneRole::Tableau && rule.to == ZoneRole::Tableau {
            rule.onto = Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Different,
            };
        }
    }
    checked(spec)
}

pub fn odessa() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::russian(), ODESSA, "Odessa");
    spec.deal = vec![opening([
        (6, 3),
        (8, 5),
        (8, 5),
        (8, 5),
        (8, 5),
        (8, 5),
        (6, 3),
    ])];
    checked(spec)
}

pub fn double_yukon() -> Arc<GameSpec> {
    let mut spec = wide_yukon(DOUBLE_YUKON, "Double Yukon");
    spec.deal = vec![opening(std::array::from_fn::<_, 10, _>(|index| {
        (6 + index.min(8) as u8, 6)
    }))];
    checked(spec)
}

pub fn yukon_cells() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::yukon(), YUKON_CELLS, "Yukon Cells");
    spec.zones.extend((0..2).map(|i| {
        ZoneSpec::new(
            format!("cell{}", i + 1),
            ZoneRole::Cell,
            Layout::Pile,
            (i, 0),
        )
        .capacity(1)
    }));
    let feed = single_card_feed(&spec, ZoneRole::Cell, EmptyAccepts::Rank(Rank::King));
    spec.rules.extend(feed);
    spec.rules
        .extend([ZoneRole::Tableau, ZoneRole::Cell].map(|from| MoveRule {
            from,
            to: ZoneRole::Cell,
            max_run: MaxRun::One,
            run: ANY,
            onto: ANY,
            empty: EmptyAccepts::Any,
        }));
    checked(spec)
}

pub fn russian_point() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::russian(), RUSSIAN_POINT, "Russian Point");
    spec.zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    spec.deal = vec![
        opening([(1, 1), (3, 1), (5, 1), (7, 1), (5, 1), (3, 1), (1, 1)]),
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    spec.deal_row = Some(DealRowRule {
        to: ZoneRole::Tableau,
        require_no_empty: false,
        width: DealRowWidth::AllowFinalPartial,
    });
    checked(spec)
}

pub fn hawaiian() -> Arc<GameSpec> {
    let mut spec = wide_yukon(HAWAIIAN, "Hawaiian");
    spec.zones.push(ZoneSpec::new(
        "reserve",
        ZoneRole::Reserve,
        Layout::Pile,
        (0, 0),
    ));
    spec.deal = vec![
        DealStep::BatchEach {
            role: ZoneRole::Reserve,
            count: 54,
            face_up: true,
        },
        opening([(5, 5); 10]),
    ];
    spec.flip_exposed = false;
    spec.rules
        .iter_mut()
        .filter(|rule| rule.to == ZoneRole::Tableau)
        .for_each(|rule| rule.empty = EmptyAccepts::Any);
    let feed = single_card_feed(&spec, ZoneRole::Reserve, EmptyAccepts::Any);
    spec.rules.extend(feed);
    checked(spec)
}

pub const LEXINGTON_HARP: &str = "lexington-harp";
pub const BRUNSWICK: &str = "brunswick";
pub const MISSISSIPPI: &str = "mississippi";
pub const GRIFFON: &str = "griffon";

pub fn lexington_harp() -> Arc<GameSpec> {
    row_stock_yukon(LEXINGTON_HARP, "Lexington Harp", 8, false)
}

pub fn brunswick() -> Arc<GameSpec> {
    row_stock_yukon(BRUNSWICK, "Brunswick", 8, true)
}

pub fn mississippi() -> Arc<GameSpec> {
    row_stock_yukon(MISSISSIPPI, "Mississippi", 7, false)
}

pub fn griffon() -> Arc<GameSpec> {
    row_stock_yukon(GRIFFON, "Griffon", 7, true)
}

fn row_stock_yukon(id: &str, title: &str, columns: u8, open: bool) -> Arc<GameSpec> {
    use ZoneRole::{Stock, Tableau};
    let mut spec = wide_yukon(id, title);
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
    });
    spec.flip_exposed = true;
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Tableau) {
        rule.empty = EmptyAccepts::Any;
    }
    checked(spec)
}

fn opening<const N: usize>(columns: [(u8, u8); N]) -> DealStep {
    DealStep::OpenTails {
        role: ZoneRole::Tableau,
        columns: columns.into(),
    }
}

fn renamed(source: Arc<GameSpec>, id: &str, title: &str) -> GameSpec {
    let mut spec = Arc::unwrap_or_clone(source);
    spec.id = GameId::new(id);
    spec.title = title.into();
    // These recipes take cards home permanently; the older variants keep their own rules.
    spec.rules.retain(|rule| rule.from != ZoneRole::Foundation);
    spec
}

fn checked(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in Yukon rules are valid");
    Arc::new(spec)
}

fn wide_yukon(id: &str, title: &str) -> GameSpec {
    let mut spec = renamed(klondike::yukon(), id, title);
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

fn single_card_feed(spec: &GameSpec, from: ZoneRole, tableau_empty: EmptyAccepts) -> [MoveRule; 2] {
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
