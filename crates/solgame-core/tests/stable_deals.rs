//! Deals and play must not change for a given seed: saves hold only the seed
//! and the actions. These fingerprints were recorded while the engines that
//! came before the shared rules engine still agreed with it move for move.
use std::sync::Arc;

use solgame_core::engine::{
    freecell::{bakers, eight_off, freecell, seahaven},
    golf::golf,
    klondike::{easthaven, klondike, russian, thoughtful, whitehead, yukon},
    pyramid::pyramid,
    spider::spider,
    Game as _, GameSpec, Redeals, RuleGame,
};
use solgame_core::DrawProfile;

/// FNV-1a, so that the recorded values do not depend on the standard library.
struct Hash(u64);
impl Hash {
    fn byte(&mut self, byte: u8) {
        self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
    }
    fn board(&mut self, game: &RuleGame) {
        for zone in game.view().zones {
            self.byte(zone.cards.len() as u8);
            for card in zone.cards {
                self.byte(card.card.rank as u8);
                self.byte(card.card.suit as u8);
                self.byte(u8::from(card.face_up));
            }
        }
        self.byte(game.outcome() as u8);
    }
}

/// The opening board, and every board and set of legal actions along a fixed
/// line of play from it.
fn fingerprint(spec: &Arc<GameSpec>) -> (u64, u64) {
    let (mut deals, mut play) = (Hash(0xcbf2_9ce4_8422_2325), Hash(0xcbf2_9ce4_8422_2325));
    for seed in [0, 1, 5, 42, u64::MAX] {
        let mut game = RuleGame::new(Arc::clone(spec), seed).unwrap();
        deals.board(&game);
        let opening = game.clone();
        let mut rng = seed;
        for _ in 0..300 {
            // Sorted, so that only the set of actions matters.
            let mut legal: Vec<_> = game
                .legal_actions()
                .into_iter()
                .map(|action| (format!("{action:?}"), action))
                .collect();
            legal.sort_by(|a, b| a.0.cmp(&b.0));
            for (name, _) in &legal {
                name.bytes().for_each(|byte| play.byte(byte));
            }
            if legal.is_empty() {
                break;
            }
            rng = rng.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            game.apply(legal[((rng >> 32) as usize) % legal.len()].1)
                .unwrap();
            play.board(&game);
        }
        while game.undo() {}
        assert_eq!(game, opening, "seed {seed}");
    }
    (deals.0, play.0)
}

#[test]
fn seeded_deals_and_play_stay_as_recorded() {
    let games = [
        klondike(1),
        klondike(3),
        thoughtful(DrawProfile::One, Redeals::Unlimited),
        thoughtful(DrawProfile::Three, Redeals::Unlimited),
        whitehead(),
        easthaven(),
        yukon(),
        russian(),
        freecell(),
        bakers(),
        eight_off(),
        seahaven(),
        golf(),
        pyramid(),
        spider(false),
        spider(true),
    ];
    let actual: Vec<_> = games
        .iter()
        .map(|spec| {
            let (deals, play) = fingerprint(spec);
            (spec.id.as_str().to_owned(), deals, play)
        })
        .collect();
    let recorded = [
        (
            "klondike-draw1",
            11_849_323_382_972_865_032,
            4_329_105_701_243_776_268,
        ),
        (
            "klondike-draw3",
            11_849_323_382_972_865_032,
            3_042_580_578_069_428_636,
        ),
        (
            "thoughtful-draw1",
            18_248_353_330_089_869_991,
            6_806_514_378_940_110_042,
        ),
        (
            "thoughtful",
            18_248_353_330_089_869_991,
            10_846_160_914_495_719_579,
        ),
        (
            "whitehead",
            18_248_353_330_089_869_991,
            17_082_939_667_759_497_916,
        ),
        (
            "easthaven",
            11_606_010_462_054_041_444,
            5_600_203_293_397_449_403,
        ),
        (
            "yukon",
            17_649_942_599_655_891_006,
            6_890_351_132_696_844_152,
        ),
        (
            "russian",
            17_649_942_599_655_891_006,
            9_212_930_467_247_133_838,
        ),
        (
            "freecell",
            1_135_024_604_154_968_941,
            16_798_023_372_749_206_818,
        ),
        (
            "bakers",
            1_135_024_604_154_968_941,
            14_244_671_520_261_164_583,
        ),
        (
            "eight-off",
            9_829_121_420_573_412_311,
            4_412_746_633_776_620_064,
        ),
        (
            "seahaven-towers",
            14_093_373_067_169_485_667,
            2_878_357_543_580_416_157,
        ),
        (
            "golf-non-wrapping",
            16_290_186_597_903_186_127,
            5_044_706_237_670_125_837,
        ),
        (
            "pyramid-single-pass",
            14_577_184_766_593_675_797,
            13_678_959_330_237_948_362,
        ),
        (
            "spider-1suit",
            14_278_920_671_202_426_819,
            2_844_048_876_471_091_092,
        ),
        (
            "spider-2suit",
            1_202_956_400_729_173_379,
            11_948_805_567_152_393_873,
        ),
    ]
    .map(|(id, deals, play)| (id.to_owned(), deals, play));
    assert_eq!(actual, recorded);
}
