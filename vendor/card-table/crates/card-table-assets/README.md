# card-table-assets

No default artwork. Opt in at compile time, e.g. `features = ["classic-faces", "crown-back"]` or the equivalent `palace-deck`. Add `illustrated-faces` or `neutral-back` independently. Cargo features are additive: applications that need distinct distributions should build each application separately. Downloading the source package still downloads its files; a compiled binary does not embed unselected PNGs.

Each feature exposes a function returning a renderer-neutral `AtlasSet<'static, 52>` (fronts) or `AtlasSet<'static, 1>` (back). No window or decoding is needed to read descriptors. Supply any compatible atlas of your own to the same renderer; see [art and license provenance](assets/PROVENANCE.md).
