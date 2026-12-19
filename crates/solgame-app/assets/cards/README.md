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

All four packs have 52 faces only; existing backs remain independent. They
are embedded compressed, with textures decoded on demand, and include no
editable project, typeface files or runtime downloads.
