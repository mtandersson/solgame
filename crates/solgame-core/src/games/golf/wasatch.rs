use super::robert::robert;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("wasatch", "Wasatch", None);

pub fn wasatch() -> Arc<GameSpec> {
    let mut game = robert();
    let spec = Arc::make_mut(&mut game);
    spec.rename(IDENTITY);
    if let Some(stock) = &mut spec.stock {
        *stock = StockPolicy {
            draw: 3,
            redeals: Redeals::Unlimited,
        };
    }
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wasatch, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SingleTarget),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Robert with three cards at a time and redeals without end.",
        layout: "One random card starts the foundation. The other 51 cards are the stock.",
        tip: "Every card you play changes which cards come up in the next round. When nothing fits, look at what one card less would do.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one foundation", "draw three", "no redeal limit"],
    navigation: Navigation::Piles,
});
