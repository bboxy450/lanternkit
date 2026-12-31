// Wild Wreck • Keep this notice and credit Lanternkit on reuse.
// https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
use std::collections::HashMap;

struct Bond {
    ends: [usize; 2],
    midpoint: [f32; 3],
    strength: f32,
}

/// Input indices stay fixed. A self-link anchors a ground voxel.
pub struct Graph {
    links: Vec<Vec<usize>>,
    bonds: Vec<Bond>,
    broken: usize,
}

impl Graph {
    /// Supply one material per occupied voxel.
    pub fn new(cells: &[([i32; 3], u8)]) -> Self {
        // Stone, timber, tile, glass, leaf, bark, light.
        let strength = |i: usize| {
            [0.40_f32, 0.35, 0.30, 0.18, 0.10, 0.32, 0.22]
                .get(cells[i].1 as usize)
                .copied()
                .unwrap_or(0.40)
        };
        let index: HashMap<_, _> = cells
            .iter()
            .enumerate()
            .map(|(i, &(p, _))| (p, i))
            .collect();
        let mut links = vec![Vec::new(); cells.len()];
        let mut bonds = Vec::new();
        for (i, &(p, _)) in cells.iter().enumerate() {
            let mut connect = |j: usize, midpoint| {
                links[i].push(j);
                if i != j {
                    links[j].push(i);
                }
                bonds.push(Bond {
                    ends: [i, j],
                    midpoint,
                    strength: strength(i).min(strength(j)),
                });
            };
            let center = p.map(|x| x as f32);
            if p[1] == 0 {
                connect(i, center);
            }
            for axis in 0..3 {
                let mut next = p;
                let Some(x) = p[axis].checked_add(1) else {
                    continue;
                };
                next[axis] = x;
                if let Some(&j) = index.get(&next) {
                    let mut midpoint = center;
                    midpoint[axis] += 0.5;
                    connect(j, midpoint);
                }
            }
        }
        Self {
            links,
            bonds,
            broken: 0,
        }
    }

    // Rejoin only the recovered faces. Existing bonds retain their fatigue.
    pub fn rejoin(&mut self, plan: Self, returned: &[bool], fixed: &[bool]) {
        for bond in plan.bonds {
            let [a, b] = bond.ends;
            if fixed[a] && fixed[b] && (returned[a] || returned[b]) {
                self.links[a].push(b);
                if a != b {
                    self.links[b].push(a);
                }
                self.bonds.push(bond);
            }
        }
    }

    pub fn broken(&self) -> usize {
        self.broken
    }

    pub fn blast(
        &mut self,
        center: [f32; 3],
        radius: f32,
        power: f32,
        glue: f32,
    ) -> Vec<Vec<usize>> {
        if radius <= 0.0 || power <= 0.0 {
            return vec![];
        }
        let mut cuts = Vec::new();
        self.bonds.retain_mut(|bond| {
            let d2: f32 = bond
                .midpoint
                .iter()
                .zip(center)
                .map(|(x, c)| (x - c).powi(2))
                .sum();
            if d2 >= radius * radius {
                return true;
            }
            bond.strength -= power * (1.0 - d2.sqrt() / radius) / glue.max(f32::EPSILON);
            if bond.strength > 0.0 {
                return true;
            }
            let [a, b] = bond.ends;
            self.links[a].retain(|&i| i != b);
            self.links[b].retain(|&i| i != a);
            cuts.extend(bond.ends);
            false
        });
        self.broken += cuts.len() / 2;
        if cuts.is_empty() {
            return vec![];
        }

        // Only components touching a cut can have lost support.
        let mut seen = vec![false; self.links.len()];
        let mut detached = Vec::new();
        for start in cuts {
            if seen[start] {
                continue;
            }
            seen[start] = true;
            let mut group = vec![start];
            let mut grounded = false;
            let mut cursor = 0;
            while cursor < group.len() {
                let i = group[cursor];
                cursor += 1;
                for &j in &self.links[i] {
                    grounded |= i == j;
                    if !seen[j] {
                        seen[j] = true;
                        group.push(j);
                    }
                }
            }
            if !grounded {
                for &i in &group {
                    self.links[i] = Vec::new();
                }
                detached.push(group);
            }
        }
        // Retire intact internal bonds without counting them as fractures.
        self.bonds.retain(|b| !self.links[b.ends[0]].is_empty());
        detached
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_needs_only_one_anchor_and_drops_once() {
        let mut g = Graph::new(&[
            ([0, 0, 0], 0),
            ([0, 1, 0], 0),
            ([1, 1, 0], 0),
            ([2, 1, 0], 0),
            ([2, 0, 0], 0),
        ]);
        assert!(g.blast([0.; 3], 0.4, 1., 1.).is_empty());
        assert_eq!(g.broken(), 1);
        let mut groups = g.blast([2., 0., 0.], 0.4, 1., 1.);
        assert_eq!(groups.len(), 1);
        groups[0].sort_unstable();
        assert_eq!(groups[0], [0, 1, 2, 3, 4]);
        assert!(g.blast([0.; 3], 10., 10., 1.).is_empty());
        assert_eq!(g.broken(), 2);
    }

    #[test]
    fn radius_and_glue_limit_fracture() {
        let cells = [
            ([5, 0, 0], 0),
            ([0, 0, 7], 0),
            ([-10, 0, 0], 4),
            ([0, 0, -1], 0),
        ];
        for (glue, expected) in [(0.5, 3), (1., 2), (2., 1), (3., 0)] {
            let mut g = Graph::new(&cells);
            assert_eq!(g.blast([0.; 3], 10., 1., glue).len(), expected);
            assert_eq!(g.broken(), expected);
        }
    }

    #[test]
    fn weaker_face_fatigues_in_either_order() {
        for materials in [[0, 3], [3, 0]] {
            let mut g = Graph::new(&[([0, 0, 0], materials[0]), ([0, 1, 0], materials[1])]);
            let hit = |g: &mut Graph| g.blast([0., 0.5, 0.], 0.4, 0.1, 1.);
            assert!(hit(&mut g).is_empty());
            assert_eq!(g.broken(), 0);
            assert_eq!(hit(&mut g), vec![vec![1]]);
            assert_eq!(g.broken(), 1);
        }
    }

    #[test]
    fn simultaneous_cuts_split_a_vertical_support_and_its_arm() {
        let mut g = Graph::new(&[([0, 0, 0], 0), ([0, 1, 0], 0), ([0, 1, -1], 0)]);
        let mut groups = g.blast([0., 1., 0.], 0.9, 1., 1.);
        groups.sort_unstable();
        assert_eq!(groups, vec![vec![1], vec![2]]);
        assert_eq!(g.broken(), 2);
    }

    #[test]
    fn no_diagonal_support_or_spontaneous_drop() {
        let mut g = Graph::new(&[
            ([0, 0, 0], 0),
            ([0, 1, 0], 0),
            ([1, 0, 0], 0),
            ([9, 9, 9], 0),
        ]);
        assert!(g.blast([0.; 3], 10., 0., 1.).is_empty());
        assert_eq!(g.blast([0., 0.5, 0.], 0.4, 1., 1.), vec![vec![1]]);
    }
}
