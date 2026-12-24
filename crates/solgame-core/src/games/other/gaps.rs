use std::sync::Arc;

use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, FocusPolicy, Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameId, GameSpec, Layout, WinRule, ZoneRole, ZoneSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gaps", "Gaps", None);
pub const GAPS: &str = IDENTITY.key;

pub fn gaps() -> Arc<GameSpec> {
    let mut zones = (0..52)
        .map(|i| {
            ZoneSpec::new(
                format!("grid{}", i + 1),
                ZoneRole::Tableau,
                Layout::Pile,
                (i % 13, i / 13),
            )
            .capacity(1)
        })
        .collect::<Vec<_>>();
    // The vacant Stock slot is the shared manual redeal control, not a card supply.
    zones.push(ZoneSpec::new(
        "redeal",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 4),
    ));
    zones.push(ZoneSpec::new(
        "aces",
        ZoneRole::Discard,
        Layout::Pile,
        (12, 4),
    ));

    let spec = GameSpec {
        id: GameId::new(IDENTITY.key),
        title: IDENTITY.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        }],
        rules: vec![],
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        flip_exposed: false,
        win: WinRule::SuitedGapRows { redeals: 2 },
    };
    spec.validate().expect("built-in Gaps rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, gaps, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::FourByThirteen),
        activation: Activation::SelectThenPlace,
        focus: FocusPolicy::ColumnsAndStock,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Slide cards into gaps and make four suited rows.",
        layout: "Thirteen open slots per row, four rows. The Aces are set aside, leaving four gaps.",
        stock: "When no move remains, use Redeal (D). You can do this twice.",
        tip: "Control which suit starts a row by choosing the Two that goes into its first slot.",
        objective: "Build each row from Two through King in one suit, with its gap at the right.",
        moves: &[
            "Put any Two in a gap at the start of a row.",
            "For other gaps, move the next card in the same suit as its immediate left neighbor.",
            "A redeal keeps only consecutive suited cards correctly placed from the start of each row.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["montana", "spaces", "grid", "suit sequences", "two redeals"],
    navigation: Navigation::Piles,
});
