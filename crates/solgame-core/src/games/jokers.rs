//! Two jokers for a game that is won by filling its foundations.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Rank;

use ZoneRole::{Cell, Discard, Foundation, Tableau, Waste};

const JOKERS: u8 = 2;

/// The game with two jokers and a place at `grid` for the ones no longer needed.
/// They are not part of the win.
pub(crate) fn with_jokers(
    game: Arc<GameSpec>,
    identity: BuiltinIdentity,
    grid: (u8, u8),
) -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(game);
    spec.id = GameId::new(identity.key);
    spec.title = identity.title.into();
    spec.rules_revision = 1;
    spec.shuffle_revision = 1;
    spec.jokers = JOKERS;
    let equal = Link {
        rank: RankStep::Equal,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    // Last, so that all other piles keep their numbers.
    spec.zones.push(
        ZoneSpec::new("jokers", Discard, Layout::Pile, grid)
            .capacity(JOKERS)
            .empty_override(EmptyAccepts::Rank(Rank::Joker))
            .onto_override(equal),
    );
    for from in [Tableau, Waste, Cell] {
        if spec.first_of(from).is_some() {
            spec.rules.push(MoveRule {
                from,
                to: Discard,
                max_run: MaxRun::One,
                run: equal,
                onto: equal,
                empty: EmptyAccepts::Rank(Rank::Joker),
            });
        }
    }
    spec.win = WinRule::CountIn {
        role: Foundation,
        count: 52 * u16::from(spec.decks),
    };
    spec.validate().expect("built-in joker game is valid");
    Arc::new(spec)
}
