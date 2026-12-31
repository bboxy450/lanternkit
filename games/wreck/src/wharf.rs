// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

pub fn build(seed: u32, mut emit: impl FnMut([i32; 3], u8, u32)) {
    let kind = seed % 3;
    let stall = kind == 2;
    let stripe = [0xed3934, 0x00b7aa, 0xff9829, 0x3476d3][(seed / 3 % 4) as usize];
    let cream = 0xffe7ae;
    let timber = 0x824430;
    let w: i32 = if stall { 8 } else { 10 };
    let d: i32 = if stall { 6 } else { 8 };
    let eave = [13, 18, 10][kind as usize] + (seed / 12 % 3) as i32;

    for x in -w..=w {
        let tooth = (x + w) % 7;
        let top = eave
            + match kind {
                0 => tooth * 2 / 3,
                1 => 0,
                _ => (w - x.abs()) / 2,
            };
        for z in -d..=d {
            for y in 0..top {
                let corner = x.abs() == w && z.abs() == d;
                let (mat, rgb) = if stall {
                    if y == 0 {
                        (1, 0xbd7541)
                    } else if corner || z == -d {
                        (1, timber)
                    } else if z == d && y <= 4 {
                        (1, if y == 4 { cream } else { 0x187c84 })
                    } else {
                        continue;
                    }
                } else if x.abs() != w && z.abs() != d {
                    continue;
                } else if z == d && x.abs() <= 4 && y < 9 {
                    (1, if y % 3 == 0 { 0x185461 } else { 0x277582 })
                } else if y < 2 || y == eave - 1 {
                    (0, cream)
                } else if !corner
                    && (3..=6).contains(&(y % 8))
                    && (if z.abs() == d { x } else { z }) % 4 != 0
                {
                    if y % 8 == 6 {
                        (3, 0x61b5c9)
                    } else {
                        (3, 0x254660)
                    }
                } else if kind == 1 {
                    (
                        0,
                        if (x + z + y * 3).rem_euclid(5) == 0 {
                            0xc65b3b
                        } else {
                            0xa53c2b
                        },
                    )
                } else {
                    (
                        1,
                        if x % 4 == 0 || z % 5 == 0 {
                            0x397882
                        } else {
                            0x78aaac
                        },
                    )
                };
                emit([x, y, z], mat, rgb);
            }
            let roof = if stall { stripe } else { 0x344758 };
            emit([x, top, z], 2, roof);
            // Lap the rising courses so the roof joins along faces.
            if stall && z != -d && x.abs() % 2 == 0 && x.abs() < w
                || kind == 0 && x.abs() < w && tooth * 2 / 3 > (tooth - 1) * 2 / 3 && z.abs() < d
            {
                emit([x, top - 1, z], 2, roof);
            }
            if kind == 1 && (x.abs() == w || z.abs() == d) {
                let rise = if z == d && x.abs() <= 5 { 3 } else { 1 };
                for i in 1..=rise {
                    emit([x, top + i, z], 0, if i == rise { cream } else { 0xaa3926 });
                }
            }
            if kind == 0 && tooth == 0 && x > -w {
                for y in top + 1..=top + 4 {
                    emit([x, y, z], 3, 0x89dfe5);
                }
            }
        }
    }

    if kind == 1 {
        for x in 5..=7 {
            for z in -6..=-4 {
                for i in 1..=7 {
                    emit([x, eave + i, z], 0, if i == 6 { cream } else { 0x933727 });
                }
            }
        }
    }
    if stall {
        // Enamel fish over the counter, tail to the left.
        for (i, row) in [
            "#...####...",
            "##.######..",
            "########o##",
            "##.#######.",
            "#...####...",
        ]
        .iter()
        .enumerate()
        {
            for (j, pixel) in row.bytes().enumerate() {
                if pixel != b'.' {
                    emit(
                        [j as i32 - 5, eave + 5 + i as i32, d],
                        2,
                        if pixel == b'o' { 0x172c42 } else { 0xf34639 },
                    );
                }
            }
        }
        for x in -6..=6 {
            emit([x, 5, d], 1, if x % 3 == 0 { 0xef6246 } else { 0xa2ebf2 });
        }
    }
    let span = if kind == 0 { 5 } else { w };
    for x in -span..=span {
        let cloth = if (x + span) / 2 % 2 == 0 {
            stripe
        } else {
            cream
        };
        for i in 1..=5 {
            emit([x, 10 - i / 2, d + i], 1, cloth);
            if i % 2 == 0 {
                emit([x, 11 - i / 2, d + i], 1, cloth);
            }
        }
        emit([x, 7, d + 5], 1, cloth);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn waterfront_blocks() {
        let mut profiles = BTreeSet::new();
        for seed in (0..36).chain([u32::MAX]) {
            let mut voxels = BTreeSet::new();
            build(seed, |p @ [x, y, z], m, c| {
                assert!(x.abs() <= 13 && z.abs() <= 13 && y >= 0);
                assert!(m <= 6 && c <= 0xffffff);
                assert!(voxels.insert(p), "duplicate {p:?}");
            });
            assert!((1..=2300).contains(&voxels.len()));
            profiles.insert(voxels.clone());
            let mut stack: Vec<_> = voxels.iter().copied().filter(|p| p[1] == 0).collect();
            while let Some(p) = stack.pop() {
                if voxels.remove(&p) {
                    for axis in 0..3 {
                        for step in [-1, 1] {
                            let mut q = p;
                            q[axis] += step;
                            stack.push(q);
                        }
                    }
                }
            }
            assert!(voxels.is_empty(), "floating {:?}", voxels.first());
        }
        assert!(profiles.len() >= 9);
    }
}
