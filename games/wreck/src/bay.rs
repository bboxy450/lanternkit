// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

// Repeated house plans are inspired by neighbourhood building kits in Tiny SF.
// Each occupied plot has its own bricks and bonds from its first hit onward.
use crate::{
    garden, grove,
    magic::distance,
    painted,
    sim::{CELL, V},
    wharf,
};
pub const HALF: i32 = 18;
pub const LOW: f32 = -170.;
pub const HIGH: f32 = 124.;
pub const STOPS: [(&str, V); 5] = [
    ("DOWNTOWN", [-23., 0., -23.]),
    ("PAINTED ROW", [-75., 0., -19.]),
    ("SUNSET", [-131., 0., 5.]),
    ("THE PIERS", [85., 0., -35.]),
    ("OLD TOWN", [0.; 3]),
];
pub fn district(x: f32, z: f32) -> usize {
    if x > 77. {
        3
    } else if x < -103. || z > 61. {
        2
    } else if x < -51. || z < -51. || x > 13. || z > 13. {
        1
    } else if z > -11. && x > -27. {
        4
    } else {
        0
    }
}
pub fn shore(z: f32) -> f32 {
    103. + 8. * (z * 0.041).sin() + 5. * (z * 0.098).cos()
}
pub type Cell = ([i32; 3], u8, u32);
pub struct Plan {
    pub bricks: Vec<Cell>,
    pub boxes: Vec<(V, V, u32, u8)>,
}
pub struct Lot {
    pub center: V,
    pub plan: usize,
    pub active: bool,
}
pub struct Bay {
    pub plans: Vec<Plan>,
    pub lots: Vec<Lot>,
}
impl Bay {
    pub fn new() -> Self {
        let mut plans = vec![];
        for i in 0..64u32 {
            let mut bricks = vec![];
            let seed = i.wrapping_mul(0x9e3779b9);
            let mut emit = |p, m, c| bricks.push((p, m, c));
            match i / 16 {
                0 => painted::build(seed, &mut emit),
                1 => garden::build(seed, &mut emit),
                2 => wharf::build(seed, &mut emit),
                _ => grove::build(seed, &mut emit),
            }
            // Coalesce neighbouring bricks of identical paint for drawing only.
            bricks.sort_by_key(|&([x, y, z], _, _)| (y, z, x));
            let mut boxes = vec![];
            let mut j = 0;
            while j < bricks.len() {
                let ([x, y, z], m, c) = bricks[j];
                let mut k = j + 1;
                while k < bricks.len() && bricks[k] == ([x + (k - j) as i32, y, z], m, c) {
                    k += 1;
                }
                let width = CELL * (k - j) as f32;
                boxes.push((
                    [
                        x as f32 * CELL + 0.5 * (width - CELL),
                        y as f32 * CELL + 0.1,
                        z as f32 * CELL,
                    ],
                    [width - 0.001, 0.199, 0.199],
                    c,
                    m,
                ));
                j = k;
            }
            plans.push(Plan { bricks, boxes });
        }
        let mut lots = vec![];
        for i in -HALF..=HALF {
            for j in -HALF..=HALF {
                let x = (8 * i - 23) as f32;
                let z = (8 * j - 23) as f32;
                if i.abs() <= 4 && j.abs() <= 4 || x > shore(z) - 2.8 {
                    continue;
                }
                let mut n =
                    (i as u32).wrapping_mul(0x9e3779b9) ^ (j as u32).wrapping_mul(0x85ebca6b);
                n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
                let park = n % 13 == 0 || j == 9 && i < 0;
                let base = if park {
                    48
                } else {
                    match district(x, z) {
                        3 => 32,
                        2 => 16,
                        _ => 0,
                    }
                };
                lots.push(Lot {
                    center: [x, 0., z],
                    plan: base + ((n >> 10) % 16) as usize,
                    active: false,
                });
            }
        }
        Self { plans, lots }
    }
    pub fn nearest(&self, p: V) -> Option<V> {
        self.lots
            .iter()
            .filter(|l| !l.active)
            .min_by(|a, b| distance(p, a.center).total_cmp(&distance(p, b.center)))
            .map(|l| [l.center[0], 1., l.center[2]])
    }
}
