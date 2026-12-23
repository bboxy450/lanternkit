# Lanternkit

A game is a wasm file. Lanternkit plays it on a Mac, an iPhone or a web page, and lets you change
it while it runs.

**[Play in the browser](https://bboxy450.github.io/lanternkit/)**: one page, every game.

| Game | What it is |
|---|---|
| [Lanterndelve 2](https://github.com/bboxy450/lanterndelve2) | the autobattler action RPG: you move, the hero fights by itself |
| [Lanternmarch 2](https://github.com/bboxy450/lanternmarch2) | the adventure map with card battles |
| `games/horde` | one hero against four gates, nine automatic skills and an Ash King every third wave |
| Tidekin | evolve a reef creature over six generations |
| Wickwarren | defend the Ember and take control of your minions |

Build the site with `make web` alongside sibling checkouts of `lanterndelve2`, `lanternmarch2`, `tidekin` and `wickwarren`.
The bar also links to the original [Lanterndelve](https://bboxy450.github.io/lanterndelve/)
and [Lanternmarch](https://bboxy450.github.io/lanternmarch/). On phones, tap the current title to switch games.

- **Cartridges** are wasm modules on [bboxy450-wasm](https://github.com/bboxy450/bboxy450-wasm):
  they draw boxes in a lit world plus rectangles and text, read the pointer and keys, and keep
  their whole world in one block of bytes the engine holds. Any language that builds wasm will
  do; `games/horde` is Rust.
- **Change it while it runs.** `make run` builds the cartridge and rebuilds it when you save a
  source file. The new code takes over the running world when the world's shape is unchanged,
  so you tune a rule and the horde keeps coming. Change the shape and it starts over.
- **Hold Backspace to rewind**: the engine keeps the last 30 seconds of worlds.
- **Game pads** play every cartridge, in the browser and on the Mac (gilrs): the host folds the pad in
  as keys and pointer (bboxy450-wasm's `Input::pad`), so a cart needs no pad code. The left stick and the
  cross are the arrows, the right stick moves a pointer (a small cross shows it) and A clicks; every
  button is also key `512 + n` (W3C standard layout) for a cart to bind. Not on iOS yet.
- **iPhone**: `make ios` installs on a simulator. On iOS the cartridge runs as Pulley bytecode,
  because iOS apps may not make memory executable; on the Mac it is compiled to machine code.
  The phone reads the cartridge from the Mac's disk, so `make cart` swaps it on the phone too.

| Command | What it does |
|---|---|
| `make run` | play `CART` (default `games/horde`; `CART=../lanterndelve2` for a game beside this folder) in a window |
| `make shot` | render 10 s of `CART` headless to `target/shot.png`. `LANTERN_PRESS="1700:i,1760:13"` presses keys at frames, `LANTERN_AT="x,y"` holds the pointer, `LANTERN_BOOT="..."` is a message on the cart's `boot` port (Lanterndelve 2: `seed hero [land] [level] [bot] [bare]`) |
| `make test` | build three variants of horde and check a running world survives a rule change, and restarts on a shape change |
| `make web` | build every game and bboxy450-wasm's web host into `docs/`, which GitHub Pages serves |
| `make web-test` | the arcade in headless Chrome: every game runs, draws, takes keys and plays itself; a scripted game pad starts Lanterndelve 2 |
| `make ios` | build, install and launch on the `lanternkit-iphone` simulator; screenshot to `target/ios.png` |

The engine is `src/main.rs`: window, input, building, swapping, rewind. Drawing is
`bboxy450_wasm::render` (instanced boxes with light and fog, or under a cart's `Look` the 3D pixel-art
finish with shadows; then rectangles and text), the same renderer that shows a wasm artifact inside a bboxy document.

Two hosts run the same cartridge. Natively, wasmtime runs it (Cranelift on the Mac, the Pulley
interpreter on iOS) and wgpu draws it: that is the engine under test. In the browser, the browser's
own WebAssembly runs it and `docs/bboxy.js` (copied from bboxy450-wasm's `web/`) provides the same
imports and draws the same picture in WebGL2. Each game's own tests drive the native host; `make
web-test` drives the web one.

## Horde

Survive the four gates. The hero moves, fires and learns skills automatically.
Use WASD, arrows or hold the pointer to steer. B toggles automatic movement.
Space dashes, E spends a full charge on a blast that clears incoming shots.
Choose a skill with 1–3 or tap its card before the first option is taken.
After falling, tap or press Space to retry. Close the window to stop.
