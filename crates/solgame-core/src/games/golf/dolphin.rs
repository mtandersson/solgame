use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dolphin", "Dolphin", None);

pub fn dolphin() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau};
    let mut spec = GameSpec::named(IDENTITY);
    spec.zones = (0..4)
        .map(|i| ZoneSpec::new(format!("cell{}", i + 1), Cell, Layout::Pile, (i, 0)).capacity(1))
        .collect();
    spec.zones
        .push(ZoneSpec::new("foundation1", Foundation, Layout::Pile, (6, 0)).capacity(52));
    spec.zones.extend(ZoneSpec::columns(8));
    spec.deal = vec![DealStep::Heights {
        role: Tableau,
        heights: vec![7, 7, 7, 7, 6, 6, 6, 6],
        face_up_tail: 7,
    }];
    let rule = |from, to, rank| MoveRule {
        from,
        to,
        max_run: MaxRun::One,
        run: Link::ANY,
        onto: Link { rank, ..Link::ANY },
        empty: EmptyAccepts::Any,
    };
    spec.rules = vec![
        rule(Tableau, Foundation, RankStep::AscendingWrap),
        rule(Cell, Foundation, RankStep::AscendingWrap),
        rule(Tableau, Cell, RankStep::Never),
    ];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dolphin, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "One foundation up through all 52 cards, with four cells to help.",
        layout: "Eight columns hold 52 open cards: the first four have seven and the others six. Four cells and the only foundation start empty.",
        objective: "Bring all cards onto one foundation, up by one rank at a time, whatever the suits. Any card can start it, and an Ace goes on a King.",
        tip: "Start with a rank whose next cards lie near the ends. A cell is best spent on a card that comes soon.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["one foundation", "four cells", "open cards"],
    navigation: Navigation::Piles,
});
