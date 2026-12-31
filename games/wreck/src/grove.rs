// Wild Wreck • Keep this notice and credit Lanternkit on reuse.
// https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
use std::collections::BTreeMap;

pub fn build(seed: u32, mut emit: impl FnMut([i32; 3], u8, u32)) {
    let mut tree = BTreeMap::new();
    let mut bark = |x, y, z| {
        let shade = [0x593629, 0x764632, 0x925938][(x + 2 * z + y / 4 + 18) as usize % 3];
        tree.insert([x, y, z], (5, shade));
    };

    // Eight bits select the silhouette. Thick overlapping rings let the trunk bend.
    let form = (seed.wrapping_mul(0x9e3779b9) >> 24) as i32;
    let height = 16 + (form & 3);
    let lean = if form & 4 == 0 { 1 } else { -1 };
    let axis = |y| match y {
        3..=6 => lean,
        11..=14 => -lean,
        _ => 0,
    };
    let arms = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    for y in 0..=height {
        let x = axis(y);
        bark(x, y, 0);
        for (dx, dz) in arms {
            bark(x + dx, y, dz);
            if y < 3 {
                bark(x + dx - dz, y, dz + dx);
            }
        }
    }

    let mut crowns = vec![[0, height, 0]];
    for (i, (dx, dz)) in arms.into_iter().enumerate() {
        let long = (form >> (4 + i)) & 1;
        for r in 2..=4 + long {
            bark(dx * r, 0, dz * r);
            if r <= 3 {
                bark(dx * r, 1, dz * r);
            }
            if r >= 3 {
                bark(dx * r - dz, 0, dz * r + dx);
            }
        }

        // Stagger the forks, stepping up and out separately to keep face contact.
        let mut y = height - 10 + (i as i32 * 3 + (form >> 3 & 1)) % 5;
        let mut x = axis(y);
        let mut z = 0;
        for r in 1..=4 + long {
            x += dx;
            z += dz;
            bark(x, y, z);
            if r == 3 {
                x -= dz * lean;
                z += dx * lean;
                bark(x, y, z);
            }
            y += 1;
            bark(x, y, z);
        }
        crowns.push([x, y, z]);
    }

    let tint = (seed % 9) * 0x020100;
    for [x, y, z] in crowns {
        for (dy, r, cut, color) in [
            (-1, 2, 2, 0x386046),
            (0, 3, 4, 0x42865a),
            (1, 2, 3, 0x80ac48),
            (2, 1, 1, 0xbada58),
        ] {
            for a in -r..=r {
                for b in -r..=r {
                    if i32::abs(a) + i32::abs(b) <= cut {
                        tree.entry([x + a, y + dy, z + b])
                            .or_insert((4, color + tint));
                    }
                }
            }
        }
    }
    for (pos, (material, color)) in tree {
        emit(pos, material, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_form_is_bounded_and_rooted() {
        for form in 0..256u32 {
            // Multiplication by an odd number permutes the high byte.
            let seed = form << 24;
            let mut remaining = std::collections::HashSet::new();
            build(seed, |p @ [x, y, z], m, c| {
                assert!(x.abs() <= 9 && z.abs() <= 9 && (0..26).contains(&y));
                assert!(matches!(m, 4 | 5) && c <= 0xffffff);
                assert!(remaining.insert(p), "duplicate {p:?}");
            });
            assert!(remaining.len() <= 620);
            assert!(remaining.remove(&[0, 0, 0]));
            let mut stack = vec![[0, 0, 0]];
            while let Some(p) = stack.pop() {
                for axis in 0..3 {
                    for step in [-1, 1] {
                        let mut q = p;
                        q[axis] += step;
                        if remaining.remove(&q) {
                            stack.push(q);
                        }
                    }
                }
            }
            assert!(remaining.is_empty(), "detached voxels for {seed}");
        }
    }

    #[test]
    fn seed_changes_size_shape_and_leaf_color() {
        let oak = |seed| {
            let mut leaves = BTreeMap::new();
            build(seed, |p, m, c| {
                if m == 4 {
                    leaves.insert(p, c);
                }
            });
            leaves
        };
        let (a, b) = (oak(0), oak(1));
        assert_eq!(a, oak(0));
        assert_ne!(a.len(), b.len());
        assert_ne!(a.values().max(), b.values().max());
        assert!(a.keys().any(|p| !b.contains_key(p)));
    }
}
