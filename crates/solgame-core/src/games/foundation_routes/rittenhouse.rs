use super::builders::link;
use super::two_way::{
    finished, onto_columns, table, up_and_down, whatever_the_suits, Kind, Supply,
};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rittenhouse", "Rittenhouse", None);

pub fn rittenhouse() -> Arc<GameSpec> {
    let homes = up_and_down().map(Kind::empty);
    let mut spec = table(IDENTITY, 2, Supply::None, homes);
    whatever_the_suits(&mut spec, &[]);
    spec.zones.extend(ZoneSpec::columns(9));
    let columns = spec.zones_of(Tableau);
    for (at, home) in spec.zones_of(Foundation).into_iter().enumerate() {
        let below = at + usize::from(at >= 4);
        let others = (0..9).filter(|&column| column != 4 && column != below);
        spec.zones[home.index()].closed_to = Some(ClosedTo {
            piles: others.map(|column| columns[column]).collect(),
            until: ClosedUntil::Never,
        });
    }
    spec.deal.push(DealStep::RowsSendingHome {
        role: Tableau,
        rows: 12,
        sent: SentHome::AfterRow,
    });
    lay_out(
        &mut spec,
        Foundation,
        row(4, (0., 0.)).chain(row(4, (5., 0.))),
    );
    lay_out(&mut spec, Tableau, row(9, (0., 1.25)));
    let either = link(RankStep::Adjacent, SuitRule::Any);
    spec.rules
        .push(onto_columns(Tableau, either, EmptyAccepts::Any));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, rittenhouse, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Every column plays only to the foundation above it, except for the one in the middle.",
        layout: "The deck is dealt in rows onto nine open columns. After each row, the cards that fit go to the foundations. Four foundations stand over the left columns and four over the right ones.",
        objective: "Build the four foundations on the left up from Ace to King and the four on the right down from King to Ace, whatever the suits.",
        stock: "All cards are dealt at the start. There is no stock.",
        moves: &[
            "A card goes to the foundation right above its own column. Cards in the middle column can go to any foundation.",
            "Build the columns up or down whatever the suit, one card at a time.",
            "Any card can fill an empty column.",
        ],
        tip: "The middle column plays to all foundations. Keep it short, and bring cards there that are wanted on the other side.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up or down", "own foundations", "all cards open"],
});
