use crate::games::klondike::table::{Table, ALTERNATING, SAME_COLOUR, SAME_SUIT};
use crate::games::prelude::*;

use ZoneRole::{Foundation, Tableau};

fn up(link: Link) -> Link {
    Link {
        rank: RankStep::Ascending,
        ..link
    }
}

/// Two red and two black foundations are built up in one colour. The other four take
/// whole runs in alternating colours, two of them from a red King and two from a
/// black one.
///
/// Every rank has as many red cards as black ones, so no other mix can be finished.
pub(super) fn by_colour(table: Table, identity: BuiltinIdentity) -> Arc<GameSpec> {
    let mut spec = table.spec(identity);
    collect_runs(&mut spec, ALTERNATING);
    for (i, home) in homes(&mut spec) {
        home.first_colour = Some(if i % 4 < 2 {
            CardColour::Red
        } else {
            CardColour::Black
        });
    }
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Foundation) {
        rule.onto = up(SAME_COLOUR);
    }
    spec.finish()
}

/// One foundation of each suit is built up from the Ace, and one takes a whole run.
pub(super) fn by_suit(table: Table, identity: BuiltinIdentity) -> Arc<GameSpec> {
    let mut spec = table.spec(identity);
    collect_runs(&mut spec, SAME_SUIT);
    for (i, home) in homes(&mut spec) {
        home.fixed_suit = Some(Suit::ALL[i % 4]);
    }
    spec.finish()
}

fn collect_runs(spec: &mut GameSpec, link: Link) {
    spec.collect = Some(CollectRule {
        from: Tableau,
        to: Foundation,
        len: 13,
        link,
        across: false,
    });
    for (i, home) in homes(spec) {
        home.runs_only = i >= 4;
    }
}

fn homes(spec: &mut GameSpec) -> impl Iterator<Item = (usize, &mut ZoneSpec)> {
    let zones = spec.zones.iter_mut();
    zones.filter(|zone| zone.role == Foundation).enumerate()
}
