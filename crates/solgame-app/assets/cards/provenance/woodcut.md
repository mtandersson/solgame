# Woodcut playable face asset pack

- Source: SONDLecT / Woodcut playing cards, https://github.com/SONDLecT/woodcut-cards/tree/29f062e550f0b8add3a9ba31f706cc610e370b39
- Pinned source ZIP: https://codeload.github.com/SONDLecT/woodcut-cards/zip/29f062e550f0b8add3a9ba31f706cc610e370b39
- Verified ZIP SHA-256: `d3517b023cf43b37cb92d2b51bcebd34f43c73e6eaee00734fe1cd4beb26144c`.
- License: CC0 1.0 Universal. Included upstream legal text and source credits.
- All 52 faces are sourced from pinned `cards/<rank><suit>.svg`; no back, joker, bonus, colorized court or generator asset included.
- 40 pip cards (including aces), frames and ornaments are original upstream art. Twelve distinct court illustrations are traced from public-domain 19th-century English-pattern historical cards, with per-card provenance from the original author in `UPSTREAM-SOURCES.md`.
- Derived changes: removed only the exact `DICEBOX` wordmark text element on the A♠, keeping its spade, ornaments, and indices. For J/Q/K, removed only the old small bottom-right label, inset the original illustration vertically (y=49, height=252 in 250×350 coordinates; aspect ratio preserved), and added contrasting rank+suit labels at top left and inverted bottom right. The original black/red illustrated court source art is intact. No other visual element removed.
- Corner overlay rasterized with DejaVu Sans Bold from the build environment (font SHA-256 `a4c5bc453ca281d90ea079e596da7ae0dfeb5777497c29ec254e76d97ff6f890`); font files are not included. Rasterization uses libRsvg/Cairo oversampled to 500×700, then Pillow LANCZOS to 120×167. PNGs preserve intentional rounded-corner transparency, with 2 transparent pixels of padding on all four sides per tile.
- Two 1612×342 RGBA PNGs: Spades then Hearts; Diamonds then Clubs. Columns A,2…10,J,Q,K. Source rectangle x=2+124·rankIndex, y=2+171·row, width=120, height=167. Existing procedural overlapped-card bands may still be used with this deck.
- `woodcut-faces-sha256.csv` records each exact card ID and slot, plus the upstream SVG, normalized SVG, and decoded row-major 120×167 RGBA hashes. All 52 upstream/derived pixel hashes are distinct.
