# Lanternkit — Source Attribution and Reuse

Project: **Lanternkit**, a player for bboxy450-wasm game cartridges on macOS, iOS and the web.
Canonical source: https://github.com/bboxy450/lanternkit
Copyright 2026 Boxy (bboxy450) and contributors.

Respectful slop: if you copy, adapt, translate or are inspired by this code, keep the origin
notice at the top of each file and credit it as "Copied from", "Adapted from", "Translated
from" or "Inspired by" Lanternkit, with its canonical URL.

What this project took from elsewhere:

- `ios/scene.m`: adapted from bboxy450-term-mobile `apps/ios/main.m`
  (https://github.com/bboxy450/bboxy450-term-mobile), its scene delegate for winit.
- `games/horde`: inspired by Lanterndelve (https://github.com/bboxy450/lanterndelve).
- Cartridges run and draw on bboxy450-wasm (https://github.com/bboxy450/bboxy450-singularity,
  `crates/bboxy450-wasm`, feature `render`; its renderer started here as `src/gpu.rs`), on
  wasmtime (Apache-2.0 WITH LLVM-exception) and wgpu.

- `docs/bboxy.js`: copied from bboxy450-wasm's `web/bboxy.js` (https://github.com/bboxy450/bboxy450-wasm),
  the web host; `make web` refreshes the copy. `docs/carts/*.wasm` are built from Lanterndelve 2
  (https://github.com/bboxy450/lanterndelve2), Lanternmarch 2 (https://github.com/bboxy450/lanternmarch2)
  and `games/horde`. The two sibling cartridges were copied from local builds of
  Tidekin (`../tidekin`, 7196a7af102e6a7dcd2785eb11772e6e2d42ef4a) and
  Wickwarren (`../wickwarren`, 20de25ead02b8942e55ef076be9f79c7a17bda06).
- `test/web.mjs`: the headless Chrome driver is adapted from Lanternmarch's `tools/shot.mjs`.

Licensed under the bboxy450 Software License 1.0-Draft (`LICENSE`).

**Slop respectfully. Keep the credit attached.**

## Horde

- Voxel models in `games/horde/src/art.rs` copied from [Lanterndelve 2](https://github.com/bboxy450/lanterndelve2), generated from [Lanterndelve](https://github.com/bboxy450/lanterndelve). See [the original MIT notice](games/horde/LICENSE-Lanterndelve.txt).
- Model placement and lighting adapted from Lanterndelve 2. The autonomous hero is inspired by both games. The predictive dodge logic is original to Lanternkit.
- The model export and verification scripts are adapted from Lanternkit's Tide, with upstream notices retained.

- Wild Wreck’s original fracture mechanics are inspired by [Teardown’s shape connectivity](https://www.teardowngame.com/modding/api.html) and [Blast’s bond graph](https://docs.omniverse.nvidia.com/kit/docs/blast-sdk/latest/docs/api/extensions/ext_stress.html).
  Its verification scripts and model are adapted from Lanternkit Horde.
  The repository license governs reuse. Credit for independent inspiration is a request.

- Wild Wreck’s seven elemental marks and reactions are adapted from [Lanterndelve 2](https://github.com/bboxy450/lanterndelve2), translated there from [Lanterndelve](https://github.com/bboxy450/lanterndelve). Wild Wreck applies them to terrain and force waves.

- Wild Wreck’s district kits are inspired by [Tiny SF](https://www.reddit.com/r/aigamedev/comments/1ykfftq/i_made_a_tiny_living_version_of_san_francisco_for/). The terrain weapons are inspired by Liero’s variety. All geometry and weapon behavior here are original to Lanternkit or credited above.

- Wild Wreck’s falling-panel fracture and repair logic originated in [Lanternkit](https://github.com/bboxy450/lanternkit/tree/main/games/wreck). Please retain the source notice when reusing it.
