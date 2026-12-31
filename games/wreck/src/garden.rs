// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

/// Garden bungalow in 20 cm blocks. The front walk faces +Z.
pub fn build(seed: u32, mut emit: impl FnMut([i32; 3], u8, u32)) {
    let (siding, roof, door) = [
        (0x72b6ad, 0xb54d38, 0xa03532),
        (0xf2be74, 0x42556b, 0x207577),
        (0x9abadd, 0x644958, 0xd15133),
        (0xe69d89, 0x426360, 0x345487),
    ][seed as usize % 4];
    let trim = 0xffecc5;
    for x in -10i32..=10 {
        let a = x.abs();
        let height = 13 - a / 3;
        for z in -10i32..=4 {
            let b = (z + 3).abs();
            if (a == 9 && b <= 6) || (b == 6 && a < 9) {
                let bay = if a == 9 { b } else { (a - 6).abs() };
                for y in 0..height {
                    let (mat, color) = if z == 3 && a <= 1 && y < 8 {
                        if y == 6 { (3, 0xffcb72) } else { (1, door) }
                    } else if y == 0 {
                        (0, 0x897c76)
                    } else if bay <= 2 && (3..=7).contains(&y) {
                        if bay == 2 || y == 3 || y == 7 {
                            (1, trim)
                        } else {
                            (3, if y == 6 { 0x99dbed } else { 0x397595 })
                        }
                    } else if a == 9 && b == 6 || y == 9 {
                        (1, trim)
                    } else {
                        (1, siding)
                    };
                    emit([x, y, z], mat, color);
                }
            }
            emit([x, height, z], 2, roof);
            // Close each step so adjacent tile courses share a face.
            if a > 0 && a % 3 == 0 {
                emit([x, height + 1, z], 2, roof);
            }
            if seed & 4 != 0 && (4..=8).contains(&x) && (-8..=0).contains(&z) {
                emit(
                    [x, height + 1 + (a % 3 == 0) as i32, z],
                    3,
                    if z % 4 == 0 || x == 6 {
                        0x7098ba
                    } else {
                        0x203658
                    },
                );
            }
        }
    }
    if seed & 8 == 0 {
        for x in -7..=-6 {
            for z in -7..=-6 {
                for y in 13..=16 {
                    emit([x, y, z], 0, if y == 16 { 0x513b39 } else { 0xa24e3c });
                }
            }
        }
    }
    for x in -4i32..=4 {
        for z in 4..=8 {
            emit([x, 9, z], 2, roof);
        }
        for z in 4..=7 {
            emit([x, 0, z], 1, 0xa57451);
        }
        if x.abs() == 3 {
            for y in 1..9 {
                emit([x, y, 7], 1, trim);
            }
        }
    }
    for x in -2..=2 {
        for z in 8..=13 {
            emit([x, 0, z], 0, 0xc6b9a0);
        }
    }
    if seed & 1 == 0 {
        for y in 0..6 {
            emit([-10, y, 7], 5, 0x755039);
        }
        for dx in -2i32..=2 {
            for dz in -2i32..=2 {
                for dy in -2i32..=2 {
                    if dx * dx + dy * dy + dz * dz <= 7 {
                        emit(
                            [-10 + dx, 8 + dy, 7 + dz],
                            4,
                            if dy > 0 { 0x9ac84e } else { 0x549440 },
                        );
                    }
                }
            }
        }
    }
    for side in [-1, 1] {
        for x in 4..=12 {
            if x % 2 == 0 {
                emit(
                    [side * x, 3, 12],
                    4,
                    if x % 4 == 0 { 0xff7880 } else { 0xffd860 },
                );
            }
            for z in 11..=12 {
                for y in 0..3 {
                    emit(
                        [side * x, y, z],
                        4,
                        if y == 2 { 0x7bab49 } else { 0x39734a },
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn bounded_grounded_lots() {
        let mut sizes = HashSet::new();
        for seed in 0..16 {
            let mut blocks = HashSet::new();
            build(seed, |p @ [x, y, z], m, c| {
                assert!(x.abs() <= 13 && z.abs() <= 13 && y >= 0);
                assert!(m <= 6 && c <= 0xffffff);
                assert!(blocks.insert(p), "duplicate {p:?}");
            });
            assert!(
                !blocks.is_empty() && blocks.len() <= 1500,
                "{seed}: {}",
                blocks.len()
            );
            sizes.insert(blocks.len());
            let mut stack: Vec<_> = blocks.iter().copied().filter(|p| p[1] == 0).collect();
            while let Some(p) = stack.pop() {
                if blocks.remove(&p) {
                    for axis in 0..3 {
                        for step in [-1, 1] {
                            let mut q = p;
                            q[axis] += step;
                            stack.push(q);
                        }
                    }
                }
            }
            assert!(blocks.is_empty(), "floating blocks for {seed}");
        }
        assert!(sizes.len() >= 8);
    }
}
