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
            if x > crate::bay::shore(z) {
                emit(
                    [x, -0.1, z],
                    [TILE, 0.2, TILE],
                    [0x22627e, 0x205b78, 0x276984, 0x216686][n as usize % 4],
                );
                if n % 9 == 0 {
                    emit([x, 0.01, z], [0.09, 0.015, 0.82], 0x81baba);
                }
                continue;
            }
            if (x + 23.).abs() > 36.
                || ((z + 23.).abs() > 36. && lane(x, z) > 2.)
                || ((x < 5. && z < -19.) || (x < -3. && z < -11.) || (x < -27. && z < -3.))
                    && x > -52.
                    && z > -52.
            {
                let [px, _, pz] = crate::city::PLAZA;
                // Signed distance to the nearest street centre. Each street owns two tiles.
                let street = |v: f32| v.rem_euclid(8.) - 4.;
                let dx = street(x - px);
                let dz = street(z - pz);
                let road = |d: f32| (-TILE..TILE).contains(&d);
                let curb = |d: f32| (-2. * TILE..2. * TILE).contains(&d);
                let asphalt = [0x202940, 0x252e46, 0x28334a][n as usize % 3];
                if road(dx) != road(dz) {
                    let (across, along) = if road(dx) { (dx, dz) } else { (dz, dx) };
                    // Slice the tile across the road so paint and asphalt share one plane.
                    let mut strip = |start: f32, end: f32, color| {
                        let shift = (start + end - TILE) / 2.;
                        let width = end - start;
                        if road(dx) {
                            emit([x + shift, -0.14, z], [width, 0.28, TILE], color);
                        } else {
                            emit([x, -0.14, z + shift], [TILE, 0.28, width], color);
                        }
                    };
                    if curb(along) {
                        for k in 0..4 {
                            let step = TILE / 4.;
                            let start = k as f32 * step;
                            strip(
                                start,
                                start + step,
                                if k % 2 == 0 { 0x9098a4 } else { asphalt },
                            );
                        }
                    } else if (-TILE / 2. ..TILE / 2.).contains(&across) {
                        let mid = (TILE / 2. - across).clamp(0.125, TILE - 0.125);
                        strip(0., mid - 0.0625, asphalt);
                        strip(mid - 0.0625, mid + 0.0625, 0xc59b68);
                        strip(mid + 0.0625, TILE, asphalt);
                    } else {
                        strip(0., TILE, asphalt);
                    }
                } else {
                    let radius = (x - px).abs().max((z - pz).abs());
                    let color = if road(dx) {
                        asphalt
                    } else if crate::bay::district(x, z) == 2 {
                        grass
                    } else if curb(dx) || curb(dz) {
                        0x85929a
                    } else if radius < 4. {
                        if radius < 0.75 {
                            0xffc458
                        } else {
                            [0x356486, 0x5095ae][((i + j) & 1) as usize]
                        }
                    } else {
                        [0x68778b, 0x738194, 0x647486][n as usize % 3]
                    };
                    emit([x, -0.14, z], [TILE, 0.28, TILE], color);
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
    fn streets_are_flush_and_cross_both_ways() {
        let [x, _, z] = crate::city::PLAZA;
        let mut stripes = [0; 2];
        let mut lanes = [0; 2];
        let mut plaza = std::collections::BTreeSet::new();
        let mut area = 0.;
        draw(x, z, 7.5, |p, s, c| {
            assert_eq!(p[1] + s[1] / 2., 0.);
            area += s[0] * s[2];
            let axis = usize::from(s[0] > s[2]);
            match c {
                0x9098a4 => stripes[axis] += 1,
                0xc59b68 => lanes[axis] += 1,
                _ => {}
            }
            if (p[0] - x).abs().max((p[2] - z).abs()) < 2.5 {
                plaza.insert(c);
            }
        });
        assert!(stripes.iter().all(|&n| n >= 4));
        assert!(lanes.iter().all(|&n| n > 0));
        assert_eq!(plaza, [0x85929a, 0xffc458, 0x356486, 0x5095ae].into());
        assert!((area - (13. * 1.25_f32).powi(2)).abs() < 0.01);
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
