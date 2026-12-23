# Wikipedia rule comparison

Of 104 candidates in the catalog at `ab47df5` from the [Wikipedia solitaire index](https://en.wikipedia.org/wiki/List_of_solitaire_games), 78 have a [link in Solgame](../crates/solgame-app/src/wikipedia.rs). The other 26 are listed below. Each game name links to its implementation. Wikipedia links follow the index, including redirects to articles covering several variants.

The review compared the opening deal, legal moves, empty columns, stock and redeals where described. A link means the main rules fit the game or a documented variant. Scoring and every edge case have not been verified. In-game rules govern play.

## Golf matches a documented variant

In [Golf](../crates/solgame-core/src/games/golf/builders.rs), a Queen can follow a King. The [Wikipedia article](https://en.wikipedia.org/wiki/Golf_(patience)) stops play on a King in the strict rules, then explicitly lists Queen on King as a common variation. Solgame allows that variation and keeps Ace and King separate.

## 12 differences in the published rules

| Sources | How the rules differ |
| --- | --- |
| [Batsford](../crates/solgame-core/src/games/klondike/batsford.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Batsford_(card_game)) | The King reserve holds three cards in Solgame and one in the article. |
| [Beetle](../crates/solgame-core/src/games/spider/beetle.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Beetle_(solitaire)) | Solgame starts with 54 cards in the columns. The listed column heights total 44. |
| [Big Forty](../crates/solgame-core/src/games/forty_thieves/big_forty.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Big_Forty_(solitaire)) | Solgame uses one deck. The article uses this name for a two-deck game. |
| [Big Harp](../crates/solgame-core/src/games/klondike/big_harp.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Big_Harp_(solitaire)) | Solgame allows one pass. The article allows a second pass. |
| [Carpet](../crates/solgame-core/src/games/supply/carpet.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Carpet_(card_game)) | Solgame leaves gaps for manual waste placement. The article also fills from stock. |
| [Castles in Spain](../crates/solgame-core/src/games/streets_and_alleys/castles_in_spain.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Castles_in_Spain_(solitaire)) | Solgame moves one card at a time. A stack requires a spare empty column for each extra card. Wikipedia allows moving all or part of a sequence as a unit. |
| [Corona](../crates/solgame-core/src/games/forty_thieves/corona.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Corona_(card_game)) | Solgame fills from waste first. The article specifies the stock. |
| [Deuces](../crates/solgame-core/src/games/forty_thieves/deuces.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Deuces_(card_game)) | Solgame accepts any exposed single card in a gap. The article restricts the source to stock or waste. |
| [Pyramid](../crates/solgame-core/src/games/removal/pyramid.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Pyramid_(solitaire)) | The article allows pairing a fresh draw with the previous waste top. Solgame exposes only one waste card. |
| [Red and Black](../crates/solgame-core/src/games/forty_thieves/red_and_black.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Red_and_Black_(card_game)) | Solgame permits a run in a gap. The article fills it automatically. |
| [Three Shuffles and a Draw](../crates/solgame-core/src/games/fan/three_shuffles_and_a_draw.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Three_Shuffles_and_a_Draw_(solitaire)) | Solgame allows the draw before the last shuffle. The article places it after the shuffles. |
| [Vertical](../crates/solgame-core/src/games/pairing/vertical.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Vertical_(solitaire)) | Solgame deals a seventh card in the middle column and nine reserves. The article specifies six per column and ten reserves. |

## 14 descriptions with too little detail

These articles leave a rule unresolved. A fuller description could justify adding the link without changing the game.

| Sources | What needs confirmation |
| --- | --- |
| [Aces and Kings](../crates/solgame-core/src/games/foundation_routes/aces_and_kings.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Aces_and_Kings) | Solgame allows transfers between foundations. The article does not establish that move. |
| [Aces Square](../crates/solgame-core/src/games/pairing/aces_square.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Aces_Square_(solitaire)) | The Monte Carlo variant mentions matching suits but does not explain the Ace exception or the refill. |
| [Alaska](../crates/solgame-core/src/games/klondike/alaska.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Alaska_(solitaire)) | Yukon names Alaska without describing its two-way suited building. |
| [Auld Lang Syne](../crates/solgame-core/src/games/supply/auld_lang_syne.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Auld_Lang_Syne_(solitaire)) | Sir Tommy mentions the game without describing the four-card deals. |
| [Brigade](../crates/solgame-core/src/games/klondike/brigade.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Brigade_(solitaire)) | Flower Garden lists the name without the seven-column layout. |
| [Busy Aces](../crates/solgame-core/src/games/forty_thieves/busy_aces.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Busy_Aces_(solitaire)) | The article mentions the family but omits the twelve single-card columns. |
| [Fifteens](../crates/solgame-core/src/games/pairing/fifteens.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Fifteens_(solitaire)) | Elevens does not establish the groups and four-of-a-kind removals. |
| [Harp](../crates/solgame-core/src/games/klondike/harp.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Harp_(solitaire)) | The four passes match, but the article does not establish the single-card restriction. |
| [Lucas](../crates/solgame-core/src/games/forty_thieves/lucas.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Lucas_(solitaire)) | The article describes the starting deal but does not establish the extra pass. |
| [Raglan](../crates/solgame-core/src/games/klondike/raglan.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Raglan_(solitaire)) | The article mentions starting Aces but does not establish the changed column heights and six reserves. |
| [Stronghold](../crates/solgame-core/src/games/streets_and_alleys/stronghold.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Beleaguered_Castle) | The destination does not explain the additional holding cell. |
| [Super Flower Garden](../crates/solgame-core/src/games/fan/super_flower_garden.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Super_Flower_Garden_(solitaire)) | The destination does not describe this variant by name. |
| [Tens](../crates/solgame-core/src/games/pairing/tens.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Tens_(solitaire)) | Elevens mentions the target sum but omits the thirteen-card layout and quartets. |
| [Wildflower](../crates/solgame-core/src/games/flower_garden/wildflower.rs) · [Wikipedia](https://en.wikipedia.org/wiki/Wildflower_(solitaire)) | The article mentions sequence moves without establishing the limits on mixed suits. |

## Two names screened out before the comparison

The original name search also found [Double Klondike](https://en.wikipedia.org/wiki/Double_Klondike), a two-player game, and [Courtyard](https://en.wikipedia.org/wiki/Deuces_(solitaire)), which points to Deuces. Neither is included in the 104 candidates.
