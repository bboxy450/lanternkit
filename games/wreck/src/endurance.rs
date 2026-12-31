// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

fn check_ownership(w: &crate::sim::World) {
    let mut owned = w.fixed.clone();
    let mut loose = 0;
    for chunk in &w.chunks {
        for &id in &chunk.cells {
            assert!(!owned[id], "cell {id} owned twice at tick {}", w.tick);
            owned[id] = true;
            loose += 1;
        }
    }
    assert_eq!(loose, w.loose);
    assert_eq!(owned.len(), w.pos.len());
    assert!(owned.into_iter().all(|present| present));
}

#[test]
fn city_endures_repeated_duels_and_repairs() {
    use crate::{magic, sim};

    let mut w = sim::World::city();
    let finite = |p: sim::V| assert!(p.into_iter().all(f32::is_finite), "{p:?}");

    for round in 0..4 {
        for spell in 0..magic::ELEMENTS.len() {
            w.spell = spell as u8;
            w.cast(w.target(round + spell), 1.);
            for _ in 0..90 {
                let before = w.loose;
                w.step([0.; 3]);
                if w.loose != before {
                    check_ownership(&w);
                }
                finite(w.hero);
                finite(w.velocity);
                finite(w.recoil);
                assert!(w.yaw.is_finite() && w.stride.is_finite());
                assert_eq!(w.runners.len(), 5);
                for npc in &w.runners {
                    finite(npc.pos);
                    finite(npc.kick);
                    assert!(npc.yaw.is_finite() && npc.stride.is_finite());
                }
                for wave in &w.waves {
                    assert!(wave.color <= 0xffffff);
                }
                for orb in &w.orbs {
                    finite(orb.pos);
                }
                for chunk in &w.chunks {
                    finite(chunk.point(w.pos[chunk.cells[0]]));
                    assert!(chunk.yaw().is_finite());
                }
                // One cast every 90 ticks plus one NPC shot every 33 ticks.
                // Marks last six seconds. Storms can arc to all five runners.
                assert!(w.orbs.len() <= 8);
                assert!(w.marks.len() <= 24);
                assert!(w.arcs.len() <= 20);
                assert!(w.waves.len() <= 24);
                assert!(w.blasts.len() <= 36);
            }
        }
        let before = w.loose;
        assert!(w.mend());
        assert!(w.loose < before);
        check_ownership(&w);
    }
    assert!(w.runners.iter().all(|npc| npc.fired >= 14));
    // A shot at the far side of the expanded map may still be in flight.
    assert_eq!(
        w.player_hits + w.orbs.iter().filter(|o| o.player).count(),
        4 * magic::ELEMENTS.len()
    );
    for _ in 0..300 {
        if !w.orbs.iter().any(|o| o.player) {
            break;
        }
        w.step([0.; 3]);
    }
    check_ownership(&w);
    assert_eq!(w.player_hits, 4 * magic::ELEMENTS.len());
    assert!(w.player_breaks > 0);
}
