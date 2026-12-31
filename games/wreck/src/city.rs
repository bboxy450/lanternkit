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
    // A two-course footing carries concrete corner and centre columns.
    // Lay perimeter beams and a crossed floor joist at each storey.
    let height = stories * 6 + 2;
    for y in 0..=height {
        let bay = (y - 2).rem_euclid(6);
        for z in -8i32..=8 {
            for x in -8i32..=8 {
                let d = x.abs().max(z.abs());
                let side = x.abs().min(z.abs());
                let (m, c) = if y < 2 && (d >= 6 || x == 0 || z == 0) {
                    (0, 0x575971)
                } else if d == 7 && (side >= 6 || side == 2) {
                    (0, wall)
                } else if bay == 0 && (d == 7 || x == 0 && d < 7 || z == 0 && d < 7) {
                    (0, band)
                } else if y == height && d < 7 {
                    (2, wall)
                } else if d == 7 && y > 7 {
                    let on = (y / 6 * 13
                        + ((if x.abs() == 7 { z } else { x }) + 8) / 3 * 17
                        + n as i32 * 5
                        + (z < 0) as i32)
                        .rem_euclid(11)
                        < 3;
                    if bay == 1 || bay == 5 {
                        (0, wall)
                    } else if on {
                        (6, light)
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
    let peak = 5 + (n / 8) as i32;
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
            let top = peak - 2 * setback;
            for y in 1..=top {
                let (m, c) = if y == peak {
                    (6, light)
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
        tower(n, |[x, y, z], _, _| {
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
