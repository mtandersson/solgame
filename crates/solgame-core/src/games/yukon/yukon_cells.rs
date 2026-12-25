use super::builders::{renamed, single_card_feed, ANY};
use crate::engine::klondike;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("yukon-cells", "Yukon Cells", None);
pub const YUKON_CELLS: &str = IDENTITY.key;

pub fn yukon_cells() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::yukon(), IDENTITY);
    spec.zones
        .extend(ZoneSpec::row("cell", Cell, Layout::Pile, 2, (0, 0)).map(|cell| cell.capacity(1)));
    let feed = single_card_feed(&spec, Cell, EmptyAccepts::Rank(Rank::King));
    spec.rules.extend(feed);
    spec.rules
        .extend([Tableau, Cell].map(|from| MoveRule::single(from, Cell, ANY, EmptyAccepts::Any)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, yukon_cells, CatalogDetails {
    desktop: DesktopProfile::columns(Strip::TwoCellsSeven),
    family: Family::Yukon,
    rules: RuleText {
        summary: "Give a trapped top card a temporary home in one of two cells.",
        layout: "The seven columns use the regular Yukon deal. The two cells and four foundations start empty.",
        tip: "Keep a cell free when you need to lift the top card to expose a useful tail.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["Yukon", "two cells", "open suffix"],
});
