use crate::games::prelude::*;
const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("australian-patience", "Australian Patience", None);
pub const AUSTRALIAN_PATIENCE: &str = IDENTITY.key;

pub fn australian_patience() -> Arc<GameSpec> {
    let mut zones = ZoneSpec::columns(7).collect::<Vec<_>>();
    zones.push(ZoneSpec::stock((0, 0)));
    zones.push(ZoneSpec::new("waste", Waste, Layout::Pile, (1, 0)));
    zones.extend(Suit::ALL.into_iter().enumerate().map(|(index, suit)| {
        ZoneSpec::new(
            format!("foundation{}", index + 1),
            Foundation,
            Layout::Pile,
            (3 + index as u8, 0),
        )
        .fixed_suit(suit)
        .capacity(13)
    }));

    let arbitrary_packet = Link::ANY;
    let build_down = arbitrary_packet
        .step(RankStep::Descending)
        .suits(SuitRule::Same);
    let build_up = build_down.step(RankStep::Ascending);
    let rules = [(Tableau, MaxRun::Unlimited), (Waste, MaxRun::One)]
        .into_iter()
        .flat_map(|(from, max_run)| {
            [
                MoveRule {
                    from,
                    to: Tableau,
                    max_run,
                    run: arbitrary_packet,
                    onto: build_down,
                    empty: EmptyAccepts::Rank(Rank::King),
                },
                MoveRule {
                    from,
                    to: Foundation,
                    max_run: MaxRun::One,
                    run: arbitrary_packet,
                    onto: build_up,
                    empty: EmptyAccepts::Rank(Rank::Ace),
                },
            ]
        })
        .collect();
    let spec = GameSpec {
        zones,
        deal: vec![DealStep::open(Tableau, vec![4; 7]), DealStep::REST],
        rules,
        stock: Some(StockPolicy::new(1, Redeals::Limited(0))),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, australian_patience, CatalogDetails {
    desktop: DesktopProfile::columns(Strip::SevenSuited),
    family: Family::Yukon,
    rules: RuleText {
        summary: "Move open packets even when the cards inside them are out of sequence.",
        layout: "Seven columns start with four open cards each. The 24 remaining cards form the stock; the waste and foundations start empty.",
        tip: "Keep an empty column for a King, and think twice before burying a useful waste card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations", "unordered groups", "same suit", "one pass"],
});
