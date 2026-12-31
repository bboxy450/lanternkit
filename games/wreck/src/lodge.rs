// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

/// Ember Lodge, in 20 cm blocks. The open arch faces +Z.
pub fn build(mut emit: impl FnMut([i32; 3], u8, u32)) {
    let beam = (1, 0x58302a);
    let glow = (6, 0xffc054);
    for x in -11i32..=11 {
        let a = x.abs();
        let deck = 19 - a;
        for z in -9i32..=9 {
            let b = z.abs();
            if (a == 9 && b <= 7) || (b == 7 && a < 9) {
                // Fold both elevations onto the same half-timbered window bay.
                let u = if b == 7 { a } else { b };
                let bay = (u - if b == 7 { 6 } else { 4 }).abs();
                for y in 0..deck {
                    let (mat, rgb) = if z == 7 && a <= 2 && y <= 8 - a / 2 {
                        continue;
                    } else if y < 2 {
                        (
                            0,
                            if (x + z + y).rem_euclid(3) == 0 {
                                0x786873
                            } else {
                                0x99858a
                            },
                        )
                    } else if bay <= 2 && (4..=8).contains(&y) {
                        if bay == 0 || y == 6 { beam } else { glow }
                    } else if y >= 12 && a + (y - 14).abs() <= 2 {
                        glow
                    } else if u == 0
                        || bay == 3
                        || matches!(y, 3 | 9 | 11)
                        || (y > 11 && (a == y - 11 || a == 0 || y == deck - 1))
                    {
                        beam
                    } else {
                        (1, if y % 2 == 0 { 0xe5ad70 } else { 0xf3c686 })
                    };
                    emit([x, y, z], mat, rgb);
                }
            }

            // Replace both roof courses under the flue so the masonry seats on the gable slope.
            if (5..=7).contains(&x) && (-4..=-2).contains(&z) {
                if x != 6 || z != -3 {
                    for y in deck..=22 {
                        emit(
                            [x, y, z],
                            0,
                            if y == 22 {
                                0x493841
                            } else if (x + y + z) % 3 == 0 {
                                0xae6751
                            } else {
                                0x905149
                            },
                        );
                    }
                }
                continue;
            }
            // A continuous underside joins the stair-stepped shingles face to face.
            emit([x, deck, z], beam.0, beam.1);
            let seam = (z + a % 2).rem_euclid(4);
            let tile = if a == 0 || b == 9 {
                0xf4773c
            } else if seam == 0 {
                0x9e3026
            } else if a % 2 == 0 {
                0xe54a25
            } else {
                0xc83820
            };
            emit([x, deck + 1, z], 2, tile);
        }
    }
    for side in [-1, 1] {
        for y in 2..=8 {
            emit([side * 3, y, 8], beam.0, beam.1);
        }
        for x in 4..=8 {
            emit([side * x, 3, 8], 1, 0x844229);
        }
        for z in -6i32..=6 {
            if z.abs() >= 2 {
                emit([side * 10, 3, z], 1, 0x844229);
            }
        }
    }
    for x in -3..=3 {
        emit([x, 9, 8], 1, 0x844229);
    }
}

#[test]
fn shell_is_unique_bounded_and_connected() {
    use std::collections::HashSet;
    let mut blocks = HashSet::new();
    build(|p @ [x, y, z], mat, rgb| {
        assert!(x.abs() <= 11 && z.abs() <= 9 && (0..23).contains(&y));
        assert!(mat <= 6 && rgb <= 0xffffff);
        assert!(blocks.insert(p), "duplicate {p:?}");
    });
    assert!(blocks.len() <= 2300);
    println!("{} voxels", blocks.len());
    let mut stack = vec![[9, 0, 7]];
    assert!(blocks.remove(&stack[0]));
    while let Some(p) = stack.pop() {
        for axis in 0..3 {
            for step in [-1, 1] {
                let mut q = p;
                q[axis] += step;
                if blocks.remove(&q) {
                    stack.push(q);
                }
            }
        }
    }
    assert!(blocks.is_empty(), "disconnected {:?}", blocks.iter().next());
}

#[test]
fn open_entry_lit_bays_and_steep_roof() {
    let mut house = std::collections::HashMap::new();
    build(|p, m, _| {
        house.insert(p, m);
    });
    for x in -2..=2 {
        for y in 0..8 {
            for z in -6..=9 {
                assert!(!house.contains_key(&[x, y, z]));
            }
        }
    }
    for side in [-1, 1] {
        assert_eq!(house[&[side * 5, 5, 7]], 6);
        assert_eq!(house[&[9, 7, side * 3]], 6);
        for x in 0..=11 {
            assert_eq!(house[&[side * x, 20 - x, 0]], 2);
        }
    }
    assert_eq!(house[&[5, 22, -3]], 0);
    assert!(!house.contains_key(&[6, 22, -3]));
}
