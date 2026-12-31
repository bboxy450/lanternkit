// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

/// Two painted Victorians facing +Z, mirrored about the entry steps.
pub fn build(seed: u32, mut emit: impl FnMut([i32; 3], u8, u32)) {
    let paints = [
        (0xf39e95, 0x963f5b),
        (0x85d5c3, 0x23636a),
        (0xffcd75, 0xa24d33),
        (0xb69cdc, 0x574583),
        (0x86bde8, 0x334977),
    ];
    let cream = (1, 0xffefd0);
    let slate = (2, 0x42445b);
    let stone = (0, 0x948494);
    for side in [-1, 1] {
        let (paint, accent) = paints[((seed % 5) as usize + usize::from(side > 0)) % 5];
        let wall = (1, paint);
        let trim = (1, accent);
        let mut put = |x, y, z, (mat, rgb)| emit([side * x, y, z + 1], mat, rgb);
        let high = (seed & 1 == 0) == (side > 0);
        let eave = if high { 21 } else { 19 };
        let gable = high || seed & 2 != 0;
        for x in 1i32..=12 {
            let bay = (x - 8).abs();
            let front = match bay {
                0..=2 => 5,
                3 => 4,
                _ => 3,
            };
            let roof = eave + if gable { (x - 1).min(12 - x) } else { 0 };
            for y in 0..roof {
                let row = (y - 3).rem_euclid(8);
                let window = (3..19).contains(&y) && (2..=6).contains(&row);
                let glass = if row == 6 {
                    (6, 0xffce77)
                } else {
                    (3, 0x305675)
                };
                let siding = if y < 3 {
                    stone
                } else if y >= eave - 1 || row == 1 {
                    cream
                } else {
                    wall
                };
                let face = if gable && y >= eave {
                    match (x, y - eave) {
                        (6..=7, 1..=2) => glass,
                        (5 | 8, 1..=2) | (6..=7, 0 | 3) => trim,
                        _ => wall,
                    }
                } else if (2..=3).contains(&x) && (3..=9).contains(&y) {
                    if y == 9 { glass } else { trim }
                } else if window && (bay == 0 || bay == 2 || x == 2 || x == 3) {
                    glass
                } else if bay == 3 || x == 1 || x == 12 {
                    cream
                } else {
                    siding
                };
                put(x, y, front, face);
                if bay == 3 || bay == 2 {
                    put(x, y, front - 1, cream);
                }
                put(x, y, -7, if window && x % 4 < 2 { glass } else { siding });
                if x == 1 || x == 12 {
                    for z in -6..front {
                        put(
                            x,
                            y,
                            z,
                            if window && matches!(z, -5 | -4 | 0 | 1) {
                                glass
                            } else {
                                siding
                            },
                        );
                    }
                }
            }
            // Project the string courses and bracketed cornice around the bay.
            for y in [4, 12, eave - 1] {
                put(x, y, front + 1, if y == 12 { trim } else { cream });
            }
            if x % 2 == 0 {
                put(x, eave - 2, front + 1, trim);
            }
            for z in -8..=front + 1 {
                put(x, roof, z, if z == front + 1 { trim } else { slate });
            }
        }
        // Porch hood and turned posts above the stair cheeks.
        for x in 1..=4 {
            for z in 4..=6 {
                put(x, 10, z, if z == 6 { trim } else { slate });
            }
            if x == 1 || x == 4 {
                for y in 1..10 {
                    put(x, y, 6, if matches!(y, 2 | 8) { trim } else { cream });
                }
                for z in 4..=5 {
                    put(x, 7 - z, z, cream);
                }
            }
        }
        for step in 0..3 {
            for x in 1..=4 {
                for y in 0..=step {
                    put(x, y, 6 - step, stone);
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
    fn pairs_are_bounded_distinct_and_grounded() {
        let mut shapes = Vec::new();
        for seed in 0..20 {
            let mut left = HashSet::new();
            build(seed, |p @ [x, y, z], mat, rgb| {
                assert!(x.abs() <= 13 && z.abs() <= 13 && y >= 0);
                assert!(mat <= 6 && rgb <= 0xffffff);
                assert!(left.insert(p), "duplicate {p:?}");
            });
            assert!(left.len() <= 2600);
            if !shapes.contains(&left) {
                shapes.push(left.clone());
            }
            let mut stack: Vec<_> = left.iter().copied().filter(|p| p[1] == 0).collect();
            while let Some(p) = stack.pop() {
                if left.remove(&p) {
                    for axis in 0..3 {
                        for delta in [-1, 1] {
                            let mut q = p;
                            q[axis] += delta;
                            stack.push(q);
                        }
                    }
                }
            }
            assert!(left.is_empty(), "floating {left:?}");
        }
        assert_eq!(shapes.len(), 4);
    }
}
