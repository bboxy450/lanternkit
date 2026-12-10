# Lanternkit

A game is a wasm file. Lanternkit plays it on a Mac or an iPhone, and lets you change it while
it runs.

- **Cartridges** are wasm modules on [bboxy450-wasm](https://github.com/bboxy450/bboxy450-singularity/tree/main/crates/bboxy450-wasm):
  they draw boxes in a lit world plus rectangles and text, read the pointer and keys, and keep
  their whole world in one block of bytes the engine holds. Any language that builds wasm will
  do; `games/horde` is Rust.
- **Change it while it runs.** `make run` builds the cartridge and rebuilds it when you save a
  source file. The new code takes over the running world when the world's shape is unchanged,
  so you tune a rule and the horde keeps coming. Change the shape and it starts over.
- **Hold Backspace to rewind**: the engine keeps the last 30 seconds of worlds.
- **iPhone**: `make ios` installs on a simulator. On iOS the cartridge runs as Pulley bytecode,
  because iOS apps may not make memory executable; on the Mac it is compiled to machine code.
  The phone reads the cartridge from the Mac's disk, so `make cart` swaps it on the phone too.

| Command | What it does |
|---|---|
| `make run` | play `CART` (default `games/horde`) in a window |
| `make shot` | render 10 s of `CART` headless to `target/shot.png` |
| `make test` | build three variants of horde and check a running world survives a rule change, and restarts on a shape change |
| `make ios` | build, install and launch on the `lanternkit-iphone` simulator; screenshot to `target/ios.png` |

The engine is `src/main.rs`: window, input, building, swapping, rewind. Drawing is
`bboxy450_wasm::render` (one pass: instanced boxes with light and fog, then rectangles and
text), the same renderer that shows a wasm artifact inside a bboxy document.
