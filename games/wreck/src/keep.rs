// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

const GOLD: (u8, u32) = (2, 0xffc34a);

fn ivory(x: i32, y: i32, z: i32) -> (u8, u32) {
    let shade = (x.div_euclid(2) * 3 + y * 7 + z.div_euclid(2) * 5).rem_euclid(4);
    (0, 0xfff1d6 - shade as u32 * 0x040404)
}

pub fn build(mut emit: impl FnMut([i32; 3], u8, u32)) {
    let mut put = |x, y, z, (material, rgb)| emit([x, y, z], material, rgb);

    // Half-block centre between -1 and 0 keeps the even spans symmetric.
    for front in [false, true] {
        let cz = if front { 10 } else { -11 };
        for x in -10i32..=9 {
            let d = x.max(-1 - x);
            let gate = front && d < 5;
            let sill = if gate && d < 3 { 8 - d } else { 0 };
            let top = if gate { 15 } else { 10 };
            for y in sill..top + (d / 2 % 2) * 2 {
                put(x, y, cz, ivory(x, y, cz));
            }
        }

        for cx in [-15, 14] {
            if front {
                for z in -6i32..=5 {
                    for y in 0..10 + (z.max(-1 - z) / 2 % 2) * 2 {
                        put(cx, y, z, ivory(cx, y, z));
                    }
                }
            }

            let eaves = if front { 17 } else { 20 };
            for dx in -5i32..=5 {
                for dz in -5i32..=5 {
                    let (x, z) = (cx + dx, cz + dz);
                    let r = dx.abs().max(dz.abs());
                    let sum = dx.abs() + dz.abs();
                    // Chamfered corners need both diagonal courses for face contact.
                    if r <= 4 && sum <= 6 && (r == 4 || sum >= 5) {
                        for y in 0..eaves {
                            let block = if sum == 4 && matches!(y, 5..=7 | 12..=14) {
                                (6, 0xffac42)
                            } else if y == eaves - 2 {
                                GOLD
                            } else {
                                ivory(x, y, z)
                            };
                            put(x, y, z, block);
                        }
                    }
                    for tier in 0..5 {
                        let width = 5 - tier;
                        if r <= width && sum <= width * 3 / 2 {
                            let y = eaves + tier * 2;
                            put(x, y, z, (2, 0x193a92));
                            put(x, y + 1, z, (2, 0x3367cb));
                        }
                    }
                }
            }
            let peak = eaves + 10;
            put(cx, peak, cz, GOLD);
            for h in 1..=3 {
                put(cx, peak + h, cz, if h == 3 { GOLD } else { (1, 0x854329) });
                for i in 1..=h + 1 {
                    put(cx - cx.signum() * i, peak + h, cz, (2, 0xd92d54));
                }
            }
        }
    }

    // Gilded crescent above the south arch, rows from the bottom up.
    for (row, mask) in [0b01110, 0b11000, 0b11000, 0b11000, 0b01110]
        .into_iter()
        .enumerate()
    {
        for i in 0..5 {
            if mask & (16 >> i) != 0 {
                put(i - 3, 9 + row as i32, 11, GOLD);
            }
        }
    }
}

#[test]
fn grounded_shell() {
    use std::collections::HashSet;
    let mut cells = HashSet::new();
    let mut low = [i32::MAX; 3];
    let mut high = [i32::MIN; 3];
    build(|p, material, rgb| {
        assert!(cells.insert(p), "duplicate {p:?}");
        assert!(material <= 6 && rgb <= 0xffffff);
        for i in 0..3 {
            low[i] = low[i].min(p[i]);
            high[i] = high[i].max(p[i]);
        }
    });
    assert_eq!(low, [-20, 0, -16]);
    assert_eq!(high, [19, 33, 15]);
    assert!(cells.len() <= 8000, "{} voxels", cells.len());

    let mut stack = vec![[-15, 0, -7]];
    while let Some(p) = stack.pop() {
        if cells.remove(&p) {
            for axis in 0..3 {
                for step in [-1, 1] {
                    let mut next = p;
                    next[axis] += step;
                    stack.push(next);
                }
            }
        }
    }
    assert!(cells.is_empty(), "detached {:?}", cells.iter().next());
}

#[test]
fn open_gate_and_court() {
    build(|[x, y, z], _, _| {
        assert!(!((-9..=8).contains(&x) && (-6..=5).contains(&z)));
        assert!(!((-3..=2).contains(&x) && z >= 6 && y < 6));
    });
}
