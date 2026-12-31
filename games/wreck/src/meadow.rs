// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

const MOSS: [u32; 5] = [0x22633a, 0x267b46, 0x286b3b, 0x347a3c, 0x1e6945];
const STONE: [u32; 5] = [0xc4a584, 0xe9c998, 0xcea083, 0xffdfad, 0xb5a38f];

fn seed(x: i32, z: i32) -> u32 {
    let n = (x as u32).wrapping_mul(0x9e3779b9) ^ (z as u32).wrapping_mul(0x85ebca6b);
    let n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n ^ (n >> 15)
}

// Distance across each lane, with rounded ends at the doors.
fn lane(x: f32, z: f32) -> f32 {
    let main = z.clamp(-4., 15.);
    let bend = 1.15 * (main.max(0.) * std::f32::consts::TAU / 15.).sin();
    let fork = x.clamp(-8., 0.);
    let bow = 0.055 * fork * (fork + 8.);
    ((x - bend).hypot(z - main)).min((x - fork).hypot(z - bow) + 0.24)
}

/// Emit centered boxes with full extents in metres. All walking surfaces meet at y=0.
pub fn draw(cx: f32, cz: f32, range: f32, mut emit: impl FnMut([f32; 3], [f32; 3], u32)) {
    const TILE: f32 = 1.25;
    const STEP: f32 = TILE / 3.;
    let span = range.min(25.);
    let cells = |c: f32| {
        (c / TILE - span / TILE + 0.5).floor() as i32
            ..=(c / TILE + span / TILE + 0.5).floor() as i32
    };
    // Extend the lawn from the outer tile edges without overlapping the cobbles.
    if range > span {
        let x = (cx / TILE + 0.5).floor() * TILE;
        let z = (cz / TILE + 0.5).floor() * TILE;
        let edge = span + TILE / 2.;
        for sign in [-1., 1.] {
            let offset = sign * (edge + range / 2.);
            emit([x + offset, -0.14, z], [range, 0.28, 2. * edge], MOSS[0]);
            emit(
                [x, -0.14, z + offset],
                [2. * (edge + range), 0.28, range],
                MOSS[0],
            );
        }
    }
    for j in cells(cz) {
        for i in cells(cx) {
            let (x, z) = (i as f32 * TILE, j as f32 * TILE);
            let n = seed(i, j);
            let grass = MOSS[n as usize % MOSS.len()];
            if ((x < 5. && z < -19.) || (x < -3. && z < -11.) || (x < -27. && z < -3.))
                && x > -52.
                && z > -52.
            {
                let offset = |v: f32| ((v + 23. + 4.).rem_euclid(8.) - 4.).abs();
                let edge = offset(x).max(offset(z));
                let road = edge > 2.55;
                let tone = if road {
                    [0x252e48, 0x28334a, 0x30384e]
                } else {
                    [0x68778b, 0x738194, 0x647486]
                };
                emit([x, -0.14, z], [TILE, 0.28, TILE], tone[n as usize % 3]);
                for axis in [0, 1] {
                    let v = if axis == 0 { x } else { z };
                    let line = ((v + 19.) / 8.).round() * 8. - 19.;
                    if (v - line).abs() < TILE * 0.5
                        && n % 3 != 0
                        && offset(if axis == 0 { z } else { x }) < 2.9
                    {
                        if axis == 0 {
                            emit([line, 0.02, z], [0.09, 0.04, 0.66], 0xfabe58);
                        } else {
                            emit([x, 0.02, line], [0.66, 0.04, 0.09], 0xfabe58);
                        }
                    }
                }
                continue;
            }
            if x.abs() < 11. && z.abs() < 18. && lane(x, z) < 2.1 {
                // Recess the earth beneath individual stones so the joints stay dark.
                emit([x, -0.36, z], [TILE, 0.12, TILE], 0x564439);
                for b in -1..=1 {
                    for a in -1..=1 {
                        let p = x + a as f32 * STEP;
                        let q = z + b as f32 * STEP;
                        let h = seed(3 * i + a, 3 * j + b);
                        let d = lane(p, q);
                        let paved = d < 0.84 + (h % 8) as f32 * 0.055;
                        let (width, color) = if paved {
                            let wear = if d < 0.52 { 0.01 } else { 0.035 };
                            (STEP - wear, STONE[(h >> 8) as usize % STONE.len()])
                        } else {
                            (STEP, grass)
                        };
                        emit([p, -0.14, q], [width, 0.28, width], color);
                    }
                }
                continue;
            }
            emit([x, -0.14, z], [TILE, 0.28, TILE], grass);
            let p = x + ((n >> 8) & 15) as f32 * 0.05 - 0.375;
            let q = z + ((n >> 12) & 15) as f32 * 0.05 - 0.375;
            match n % 16 {
                0..=3 => {
                    let h = 0.14 + (n >> 28) as f32 * 0.009;
                    emit([p, h / 2., q], [0.07, h, 0.07], 0x55a859);
                    emit([p + 0.09, 0.055, q], [0.09, 0.11, 0.08], 0x38834e);
                    if n % 16 == 0 {
                        let bloom = if n & 16 == 0 { 0xffc857 } else { 0xe5a1fa };
                        emit([p, h + 0.045, q], [0.15, 0.09, 0.15], bloom);
                    }
                }
                4 => emit([p, 0.045, q], [0.22, 0.09, 0.16], 0x708783),
                5 => emit([p, 0.45 + (n >> 28) as f32 * 0.06, q], [0.055; 3], 0xfff58a),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuous_cobbles_to_both_doors() {
        let mut stones = Vec::new();
        draw(0., 0., 20., |p, s, c| {
            if STONE.contains(&c) {
                assert_eq!(p[1] + s[1] / 2., 0.);
                stones.push((p[0], p[2]));
            }
        });
        let near = |x: f32, z: f32| stones.iter().any(|&(p, q)| (p - x).hypot(q - z) < 0.34);
        for (x, z) in [(0., 15.), (0., 0.), (0., -4.), (-8., 0.)] {
            assert!(near(x, z));
        }
        for i in -40..=150 {
            let z = i as f32 / 10.;
            assert!(near(
                1.15 * (z.max(0.) * std::f32::consts::TAU / 15.).sin(),
                z
            ));
        }
        for i in -80..=0 {
            let x = i as f32 / 10.;
            assert!(near(x, 0.055 * x * (x + 8.)));
        }
    }

    #[test]
    fn stable_overlap_and_bounded_coverage() {
        let patch = |cx: f32, cz: f32, r: f32| {
            let mut boxes = Vec::new();
            draw(cx, cz, r, |p, s, c| {
                assert!(s.iter().all(|&v| v > 0.) && c <= 0xffffff);
                boxes.push((p, s, c));
            });
            assert!(boxes.len() < 6500);
            for x in [cx - r, cx + r] {
                for z in [cz - r, cz + r] {
                    assert!(boxes.iter().any(|(p, s, _)| (p[0] - x).abs() <= s[0] / 2.
                        && (p[2] - z).abs() <= s[2] / 2.
                        && p[1] < 0.));
                }
            }
            boxes.retain(|(p, _, _)| p[0].abs() < 10. && p[2].abs() < 10.);
            boxes
        };
        let center = patch(0., 0., 20.);
        assert_eq!(center, patch(2.2, -3.5, 48.));
        assert!(!center.is_empty());
        assert_eq!(center, patch(-4.75, 3.21, 25.));
    }
}
