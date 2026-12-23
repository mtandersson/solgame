# Illustrated card faces

Card art by Adrian Kennard (CC0 1.0), adapted by CardMeister (Unlicense).
See the [original art and CC0 notice](https://www.me.uk/cards/) and
[CardMeister art attribution and license](https://github.com/cardmeister/cardmeister.github.io/blob/0ce99ba7d497ffdcd25d6c0c4133f1193ab4fb6b/README.md).

The two lossless PNG strips were cropped from a rasterization of the 52
default Full faces at CardMeister commit 0ce99ba7d497ffdcd25d6c0c4133f1193ab4fb6b.
Rasterization kept the original default faces, near-white cards and
transparent corners, omitting only the optional decorative SVG shadow.
No generator code is included.

Both files are 1612×342. The first is Spades, Hearts; the second is Diamonds,
Clubs. Each row orders Ace to King. Cells measure 124×171 pixels including two
transparent pixels of padding on each side of each 120×167 face. The source full
atlas SHA-256 is a46be5820a9db964bbb5d4ff73436d21e88066c5844e30732303f65888db3405.

## Additional optional decks

- **Woodcut**, by SONDLecT, CC0 1.0; historical illustrated courts, with
  normalized corner labels for small boards. See [derivation](provenance/woodcut.md)
  and [court-image sources](provenance/UPSTREAM-SOURCES.md).
- **Ornamental**, by Nicu Buculei, dedicated to the public domain/CC0. See
  [provenance](provenance/ornamental.md).
- **Retro Pixel**, by [KereneL](https://kerenel.itch.io/pixelart-cards), CC0
  1.0. See [source and transforms](provenance/pixel-atlas-manifest.json).
- **Cartoon**, by safe-acid, CC0 1.0, used as exported PNGs only. See
  [provenance](provenance/cartoon.md).

All optional decks have 52 faces. Backs can be chosen independently. They
are embedded compressed, with textures decoded on demand, and include no
editable project, typeface files or runtime downloads.

## English Pattern and Wikimedia Commons backs

The original Wikimedia SVGs live in `artwork/english-pattern/` at the repository root.
Run `scripts/build-english-pattern.sh` to regenerate the three PNG atlases.
The build also extracts the 52 faces and six backs as compressed SVGs.
At display widths above 120 pixels for faces or 180 pixels for backs,
Solgame renders the paths with resvg and caches a texture up to 480 pixels
wide per design. Smaller cards, stacked corner labels and cards waiting
for a texture use the PNG atlases. Other decks keep their existing renderer.

Both sources are available under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).

- [English pattern playing cards deck PLUS CC0](https://commons.wikimedia.org/wiki/File:English_pattern_playing_cards_deck_PLUS_CC0.svg)
  by Linux_dr, using artwork by Dmitry Fomin, Guy Vandegrift and Loren Osborn.
  The four Royal backs are Osborn's designs. Blue frame uses Vandegrift's back.
  Source SVG SHA-256 `d9f4fafd2a90cf37f7f7523dffae819fed99c9e7d547f4ddd1b7baa4d8770c22`.
- [Back09](https://commons.wikimedia.org/wiki/File:Back09.svg) by Nicu Buculei
  via Open Clip Art Library supplies Four suits.
  Source SVG SHA-256 `a6f057a5a9011a9027209108928ae80e92642f5937d7b16f9e416e4d8b3c74c7`.

Rendered with librsvg 2.63.4 and ImageMagick 7.1.2. Hide the green layer1
of the English sheet, render at native resolution and crop 5070×2850 at
(24, 15). Split into 390×570 cells in reading order and trim transparent
margins. Cells 0–25 and 26–51 form english-sh.png and english-dc.png
using the face dimensions and padding above. Jokers and the blank are omitted.

For backs/commons.png, use cells 56–59 followed by 52 and Back09 rendered
at 480 pixels wide. Each back occupies 180×251 pixels with two pixels of
transparent padding on every side. All three PNGs use 8-bit channels.
