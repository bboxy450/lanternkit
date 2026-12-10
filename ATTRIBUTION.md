# Lanternkit — Source Attribution and Reuse

Project: **Lanternkit**, a player for bboxy450-wasm game cartridges on macOS and iOS.
Canonical source: local until published (planned: https://github.com/bboxy450/lanternkit).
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

**Slop respectfully. Keep the credit attached.**
