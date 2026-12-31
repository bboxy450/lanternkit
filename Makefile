# Keep origin and credit reuse. https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
# Lanternkit — every way to build, play and check it. `make help` lists them.
CART ?= games/horde
WASM  = $(CART)/target/wasm32-unknown-unknown/release/$(notdir $(CART)).wasm
SIM  ?= lanternkit-iphone
APP   = target/ios/Lanternkit.app

help:
	@echo "make run       play CART (default games/horde) in a window; save a .rs file to swap the code in"
	@echo "make cart      build CART to wasm"
	@echo "make shot      render CART headless after 10 s to target/shot.png"
	@echo "make test      the real-cartridge swap test, and a headless shot"
	@echo "make web       build every game and the web host into docs/ (the arcade GitHub Pages serves)"
	@echo "make web-test  the arcade in headless Chrome: every game draws, takes keys, and plays itself"
	@echo "make ios       build for the iOS simulator, install on '$(SIM)', play CART, screenshot to target/ios.png"

cart:
	cargo build --release --target wasm32-unknown-unknown --manifest-path $(CART)/Cargo.toml

run:
	cargo run --release -- run $(CART)

shot: cart
	cargo run --release -- shot $(WASM) target/shot.png 600 960x600

test: shot
	$(MAKE) -C games/wreck test
	$(MAKE) -C games/horde test
	cargo test --release --test swap

# The arcade: one page, every game, run by the browser through bboxy450-wasm's web host.
GAMES = ../lanterndelve2 ../lanternmarch2 games/horde ../tidekin ../wickwarren games/wreck
WASM_HOST ?= ../../bboxy450-wasm/web/bboxy.js
web:
	@for g in $(GAMES); do cargo build --release --target wasm32-unknown-unknown --manifest-path $$g/Cargo.toml || exit 1; \
	  n=$$(basename $$g); cp $$g/target/wasm32-unknown-unknown/release/$$n.wasm docs/carts/$$n.wasm || exit 1; done
	cp $(WASM_HOST) docs/bboxy.js
	@ls -la docs/carts

web-test: web
	node test/web.mjs

# The app reads the cartridge from this Mac's disk (the simulator shares it), so editing CART
# while it runs swaps the code on the phone too.
ios: cart
	cargo build --release --target aarch64-apple-ios-sim
	rm -rf $(APP) && mkdir -p $(APP)
	cp target/aarch64-apple-ios-sim/release/lanternkit $(APP)/lanternkit
	cp $(WASM) $(APP)/cart.wasm
	cp ios/Info.plist $(APP)/Info.plist
	codesign --force --sign - $(APP)
	xcrun simctl list devices | grep -q "$(SIM) (" || xcrun simctl create $(SIM) "iPhone 17 Pro"
	xcrun simctl boot $(SIM) 2>/dev/null || true
	xcrun simctl bootstatus $(SIM) -b >/dev/null
	xcrun simctl install $(SIM) $(APP)
	xcrun simctl terminate $(SIM) dev.bboxy450.lanternkit 2>/dev/null || true
	SIMCTL_CHILD_LANTERN_CART="$(abspath $(WASM))" xcrun simctl launch $(SIM) dev.bboxy450.lanternkit
	sleep 6
	xcrun simctl io $(SIM) screenshot target/ios.png

.PHONY: help cart run shot test ios
