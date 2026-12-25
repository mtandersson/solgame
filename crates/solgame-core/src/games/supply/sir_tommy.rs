use crate::games::prelude::*;
const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sir-tommy", "Sir Tommy", None);
pub const SIR_TOMMY: &str = IDENTITY.key;

pub fn sir_tommy() -> Arc<GameSpec> {
    let mut zones =
        ZoneSpec::row("parking", Tableau, Layout::FanDown, 4, (0, 1)).collect::<Vec<_>>();
    zones.extend(
        ZoneSpec::row("foundation", Foundation, Layout::Pile, 4, (0, 0))
            .map(|home| home.capacity(13)),
    );
    zones.push(ZoneSpec::new("feed", Reserve, Layout::Pile, (0, 0)).capacity(1));
    zones.push(ZoneSpec::stock((0, 0)));

    let unrestricted = Link::ANY;
    let mut rules = vec![MoveRule::single(
        Reserve,
        Tableau,
        unrestricted,
        EmptyAccepts::Any,
    )];
    rules.extend([Reserve, Tableau].map(|from| {
        MoveRule::single(
            from,
            Foundation,
            unrestricted.step(RankStep::Ascending),
            EmptyAccepts::Rank(Rank::Ace),
        )
    }));
    let spec = GameSpec {
        zones,
        deal: vec![DealStep::one_each(Reserve), DealStep::REST],
        rules,
        refill: Some(RefillRule::one(Stock, Reserve)),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sir_tommy, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::ReserveAndHomes),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Place the next card in one of four parking piles or send it straight home.",
        layout: "One card is visible in the feed. Four parking piles and four foundations start empty.",
        stock: "The next card is revealed when the feed card moves. There is no manual draw, skip or redeal.",
        tip: "When parking cards, leave the lower ranks accessible so they can get to the foundations first.",
        moves: &[
            "Put the feed card on any parking pile or a foundation that accepts its rank.",
            "Only the top card of a parking pile can go to a foundation; cards never move between parking piles.",
            "Each foundation starts with an Ace and grows one rank at a time, even across different suits.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["parking", "mixed foundations", "one-pass feed"],
}).also_called(&["Old Patience", "Try Again", "Numerica"]);
