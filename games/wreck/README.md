# Wild Wreck

[Play Wild Wreck](https://bboxy450.github.io/lanternkit/?game=wreck)

Start in the plaza. Pick a tower and hit the same ground-floor support twice,
first with **3 Oil**, then with **1 Fire**. Watch the floors above it. Five NPC
wizards circle you and fire at one another, so their shots can trigger your marks too.

## Controls

| Action | Keys or touch |
| --- | --- |
| Next district | B or tap the district name. Damage persists during travel. |
| Move | WASD, arrows or the lower-left pad |
| Orbit and zoom | Q/E to turn, Z to zoom in, X to zoom out |
| Pick a spell | Press 1–7 or tap the bottom bar |
| Cast | Hold on the target to charge, then release. Hold and release Space for a game-picked target. |
| Change glue strength | G cycles through 0.55×, 1× and 2.4× |
| Repair | M mends the last batch of rubble. Step clear if you’re standing in the gap. |
| Rebuild the city | R resets the game |
| Toggle autoplay | P or Auto/Stop |

After **5 seconds** without input, autoplay takes over again. Move, aim a
shot or select a spell to take control. The five NPCs keep playing either way.

## Bay districts

Ride from Downtown to Painted Row, Sunset, The Piers and Old Town. The street grid connects them on foot. The shoreline and buildings are generated from original plans inspired by San Francisco.

**1 Fire** bursts on contact. Aim low on the side facing the next tower to start a chain reaction. **2 Water** cuts through successive walls along the dotted sightline, reaching 20–31 m. **7 Air** sends a broad pressure wave through the street. Charge to widen the effect.

## Spell combinations

Read each row in impact order. A hit consumes the newest mark less than
2.6 m away. Marks last 6 seconds. Aim by hand to keep both shots together.

| Cast in order | Result |
| --- | --- |
| 3 Oil → 1 Fire or 5 Storm | Explosion expands the blast and breaks more bonds. |
| 2 Water → 5 Storm | Conduct arcs to NPCs within 8 m and blasts their positions. |
| 2 Water → 4 Frost, or reverse | Freeze leaves ice without a shove or fracture. Any next hit on ice triggers Shatter, doubling force and fracture. |
| 2 Water → 1 Fire | Steam spreads the push wider but weakens fracture. |
| 1 Fire → 2 Water | Scald boosts fracture by 50%. |
| 1 Fire → 4 Frost, or reverse | Quench still pushes but causes no direct fracture. |

Use **6 Earth** for a tight strike on a support or **7 Air** for a wide shove.

## Physics and performance

Towers fall when the remaining bonds can’t carry the load above a cut.
Upper floors also tip when their weight moves beyond the surviving support bounds. Tall sections turn toward the cut under gravity. Their mass and impact speed set the crush radius. The simulation approximates each fall with one hinge and up to five impact events per section.

A fallen tower breaks into panels and loose bricks. Harder falls produce smaller panels, and strong glue holds more of each wall together. Hit the rubble with Fire or cut through it with the Water rail. Mend returns the pieces to their original positions.

Bricks are 20 cm voxels. Outer lots share a plan until hit, then keep individual bonds. Falling chunks collide with the fixed city and
settled rubble. Two chunks in flight can pass through each other.

The simulation runs at most five 1/60-second steps per frame, so heavy
collapses can slow game time. Intact vertical runs share drawing work.
Loose bricks draw individually. Reset to clear the debris.

## Headless checks

From the repository root, run `make -C games/wreck test` for Rust tests and
bounded Yarn/TLC checks of cast buffering, brick ownership and idle control. The formal
check needs Java and downloads the pinned TLC jar if missing.
For the whole arcade in headless Chrome, run `make web-test` with the
[sibling games](../../README.md) checked out.

Wild Wreck is part of [Lanternkit](https://github.com/bboxy450/lanternkit)
by Boxy and contributors. Element reactions adapted from
[Lanterndelve 2](https://github.com/bboxy450/lanterndelve2).
[Keep the origin and credit reuse](https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md).
