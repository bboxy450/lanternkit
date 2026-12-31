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
    for y in 1..=3 {
        for i in -3i32..=3 {
            for j in -3i32..=3 {
                if i.abs().max(j.abs()) == 3 || i == 0 && j == 0 {
                    put([i, height + y, j], 0, band);
                }
            }
        }
    }
    for y in 4..=9 {
        put(
            [0, height + y, 0],
            if y == 9 { 6 } else { 1 },
            if y == 9 { 0xff4938 } else { 0x77839a },
        );
    }
}
