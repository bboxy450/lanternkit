// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

// Blocks are 8 m apart. Leave a plaza at the crossing and the old town to the southeast.
pub const PLAZA: [f32; 3] = [-23., 0., -23.];
pub const BLOCKS: [(i32, i32, usize); 32] = [
    (-39, -39, 10),
    (-31, -39, 7),
    (-23, -39, 11),
    (-15, -39, 8),
    (-7, -39, 12),
    (-39, -31, 9),
    (-31, -31, 11),
    (-23, -31, 6),
    (-15, -31, 9),
    (-7, -31, 7),
    (-39, -23, 12),
    (-31, -23, 7),
    (-15, -23, 5),
    (-7, -23, 8),
    (-39, -15, 8),
    (-31, -15, 6),
    (-23, -15, 4),
    (-47, -39, 5),
    (-47, -31, 8),
    (-47, -23, 6),
    (-47, -15, 4),
    (-47, -47, 7),
    (-39, -47, 5),
    (-31, -47, 9),
    (-23, -47, 6),
    (-15, -47, 4),
    (-7, -47, 7),
    (1, -39, 6),
    (1, -31, 9),
    (1, -23, 5),
    (-39, -7, 4),
    (-31, -7, 7),
];
pub fn tower(n: usize, mut put: impl FnMut([i32; 3], u8, u32)) {
    let stories = BLOCKS[n].2 as i32;
    let (wall, band, glass, light) = [
        (0x6b87ab, 0xc3d3ec, 0x265076, 0x67eeff),
        (0xaf6358, 0xffce92, 0x422f51, 0xffbd52),
        (0x476c80, 0x95e4cc, 0x273850, 0x6dfad5),
        (0x897395, 0xe9bdb3, 0x404269, 0xff8fa3),
        (0xb2ae9e, 0xf3e5bc, 0x274767, 0xffdd87),
    ][n % 5];
    let height = stories * 6 + 2;
    let landmark = n == 4;
    let terrace = match n % 3 {
        0 => 14,
        1 => height - 12,
        _ => height,
    };
    for y in 0..=height {
        let bay = (y - 2).rem_euclid(6);
        let r = if y > terrace && y < height { 6 } else { 7 };
        for z in -8i32..=8 {
            for x in -8i32..=8 {
                let d = x.abs().max(z.abs());
                let side = x.abs().min(z.abs());
                let pane = if x.abs() == d { z } else { x };
                let chamfer = y > 8 && y < height && n % 2 == 0;
                let (m, c) = if y < 2 && (d >= 6 || x == 0 || z == 0) {
                    (0, 0x575971)
                } else if y == height && d <= 7 {
                    if d == 7 { (0, band) } else { (2, wall) }
                } else if chamfer && d == r && side == r {
                    continue;
                } else if chamfer && d == r - 1 && side == d {
                    (0, wall)
                } else if y == terrace && d == 6 {
                    (0, band)
                } else if bay == 0 && d <= r && (d == r || x == 0 || z == 0) {
                    (
                        0,
                        if y <= 8 || n % 3 == 1 && !landmark {
                            band
                        } else {
                            wall
                        },
                    )
                } else if y < 8 {
                    // Hang the shops above the twenty structural bearings.
                    if d == 7 && (side >= 6 || side == 2) {
                        (0, wall)
                    } else if y == 7 && d == 8 && side <= 5 {
                        (2, band)
                    } else if d == 6 && y >= 4 {
                        if y == 7 {
                            (0, 0x303747)
                        } else if side == 2 {
                            (0, wall)
                        } else if side >= 3 {
                            (6, 0xffcf82)
                        } else {
                            (3, glass)
                        }
                    } else {
                        continue;
                    }
                } else if d == r {
                    let lit =
                        ((y - bay) / 6 * 13 + (pane + 7) / 3 * 17 + n as i32 * 5 + (z < 0) as i32)
                            .rem_euclid(11)
                            < 2;
                    if side == r - 1 || side == 2 && n % 3 != 0 || landmark && side == 0 {
                        (0, if landmark { band } else { wall })
                    } else if lit {
                        (6, light)
                    } else if pane < -2 {
                        (3, 0x477899)
                    } else {
                        (3, glass)
                    }
                } else {
                    continue;
                };
                put([x, y, z], m, c);
            }
        }
    }
    // Solid tile courses rise from the deck. Trace each stepped profile
    // by its distance from a peak, ridge, pair of peaks or offset terrace.
    let peak = if landmark { 13 } else { 6 + (n / 8) as i32 };
    for z in -6i32..=6 {
        for x in -6i32..=6 {
            let (a, b) = (x.abs(), z.abs());
            let setback = match n % 8 {
                0 => a.max(b),
                1 => (a + b + 1) / 2,
                2 => a.max(2 * (b - 3).max(0)),
                3 => b.max(2 * (a - 3).max(0)),
                4 => (a - 3).abs() + b,
                5 => (b - 3).abs() + a,
                6 => (x + 3).abs().max(b),
                _ => (z - 3).abs().max(a),
            };
            // A faceted spire above the eastern waterfront. Elsewhere
            // two louvred air handlers flank the lift penthouse.
            let vent = !landmark && (4..=5).contains(&a) && b <= 2;
            let top = if landmark {
                peak - 2 * a.max(b) - (a + b) / 2
            } else if vent {
                2
            } else {
                peak - 2 * setback
            };
            for y in 1..=top {
                let (m, c) = if y == peak {
                    (6, light)
                } else if landmark && a != 0 && b != 0 {
                    (3, glass)
                } else if vent && y == 2 && b % 2 == 0 {
                    (2, 0x323f51)
                } else if y == top {
                    (2, band)
                } else {
                    (2, wall)
                };
                put([x, height + y, z], m, c);
            }
        }
    }
}

#[test]
fn solid_roofs_support_distinct_stepped_crowns() {
    use std::collections::HashSet;
    let mut profiles = HashSet::new();
    for (n, &(_, _, stories)) in BLOCKS.iter().enumerate() {
        let deck = stories as i32 * 6 + 2;
        let mut roof = HashSet::new();
        let mut profile = [[0; 15]; 2];
        let mut count = 0;
        let mut storefront = false;
        let mut pane = Vec::new();
        tower(n, |[x, y, z], m, c| {
            if x == 1 && z == 7 && (9..14).contains(&y) {
                pane.push((m, c));
            }
            count += 1;
            storefront |= y == 5 && m == 3;
            assert!((0..88).contains(&y));
            if y >= deck {
                assert!(x.abs().max(z.abs()) <= 7);
                assert!(roof.insert([x, y - deck, z]));
                for (view, axis) in profile.iter_mut().zip([x, z]) {
                    let top = &mut view[(axis + 7) as usize];
                    *top = (*top).max(y - deck);
                }
            }
        });
        assert_eq!(pane.len(), 5);
        assert!(matches!(pane[0].0, 3 | 6) && pane.iter().all(|&cell| cell == pane[0]));
        assert!(storefront && count <= 6500, "tower {n}, {count} voxels");
        for x in -7..=7 {
            for z in -7..=7 {
                assert!(roof.contains(&[x, 0, z]), "open deck on tower {n}");
            }
        }
        for &[x, y, z] in &roof {
            assert!(y == 0 || roof.contains(&[x, y - 1, z]), "gap on tower {n}");
        }
        assert!(profile.iter().flatten().collect::<HashSet<_>>().len() >= 3);
        assert!(profiles.insert(profile), "repeated skyline on tower {n}");
    }
}
