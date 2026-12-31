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
    cells: Vec<([i32; 3], u8)>,
    pub failures: usize,
}

// Stone, timber, tile, glass, leaf, bark, light.
fn strength(m: u8) -> f32 {
    [0.40_f32, 0.35, 0.30, 0.18, 0.10, 0.32, 0.22]
        .get(m as usize)
        .copied()
        .unwrap_or(0.40)
}

// Distance to a blast centre or the nearest point along a water rail.
pub fn nearest(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    if a == b {
        return a;
    }
    let v: [f32; 3] = std::array::from_fn(|i| b[i] - a[i]);
    let t = ((0..3).map(|i| (p[i] - a[i]) * v[i]).sum::<f32>()
        / v.iter().map(|n| n * n).sum::<f32>())
    .clamp(0., 1.);
    std::array::from_fn(|i| a[i] + v[i] * t)
}
impl Graph {
    /// Supply one material per occupied voxel.
    pub fn new(cells: &[([i32; 3], u8)]) -> Self {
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
                    strength: strength(cells[i].1).min(strength(cells[j].1)),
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
            cells: cells.to_vec(),
            failures: 0,
        }
    }

    // Lots are separated by streets. Their graph indices stay stable on activation.
    pub fn append(&mut self, cells: &[([i32; 3], u8)]) {
        let mut more = Self::new(cells);
        let base = self.cells.len();
        for link in more.links.iter_mut().flatten() {
            *link += base;
        }
        for b in &mut more.bonds {
            b.ends = b.ends.map(|i| i + base);
        }
        self.links.append(&mut more.links);
        self.cells.append(&mut more.cells);
        self.bonds.append(&mut more.bonds);
    }

    // Rejoin only the recovered faces. Existing bonds retain their fatigue.
    pub fn rejoin(&mut self, plan: Self, returned: &[bool], fixed: &[bool]) {
        for (i, &back) in returned.iter().enumerate() {
            if back {
                self.links[i].clear();
            }
        }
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

    // Each loose component owns its remaining faces. Split only along failed ones.
    pub fn fracture(
        &mut self,
        ids: &[usize],
        mut fails: impl FnMut(usize, usize, f32) -> bool,
    ) -> Vec<Vec<usize>> {
        let mut cuts = vec![];
        for &i in ids {
            for &j in &self.links[i] {
                if i < j
                    && fails(
                        i,
                        j,
                        strength(self.cells[i].1).min(strength(self.cells[j].1)),
                    )
                {
                    cuts.push((i, j));
                }
            }
        }
        if cuts.is_empty() {
            return vec![];
        }
        self.broken += cuts.len();
        for (i, j) in cuts {
            self.links[i].retain(|&k| k != j);
            self.links[j].retain(|&k| k != i);
        }
        let mut seen = std::collections::HashSet::with_capacity(ids.len());
        let mut parts = vec![];
        for &i in ids {
            if !seen.insert(i) {
                continue;
            }
            let mut part = vec![i];
            let mut k = 0;
            while k < part.len() {
                for &j in &self.links[part[k]] {
                    if seen.insert(j) {
                        part.push(j);
                    }
                }
                k += 1;
            }
            parts.push(part);
        }
        parts
    }
    pub fn broken(&self) -> usize {
        self.broken
    }

    // A horizontal cut must carry the mass of every course above it.
    // The capacity of parallel columns adds, lateral joints redistribute load.
    fn overloaded(&self, group: &[usize]) -> Option<i32> {
        let mut bounds = [[
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ]; 88];
        let mut moments = [[0.; 2]; 88];
        let mut levels = [(0f32, 0f32); 88];
        for &id in group {
            let (p, m) = self.cells[id];
            let y = p[1] as usize;
            if y >= levels.len() {
                return None;
            }
            let weight = [1., 0.56, 0.64, 0.32, 0.06, 0.48, 0.28][m as usize];
            levels[y].0 += weight;
            moments[y][0] += weight * p[0] as f32;
            moments[y][1] += weight * p[2] as f32;
            for &other in &self.links[id] {
                if other == id || self.cells[other].0[1] < p[1] {
                    let b = &mut bounds[y];
                    for k in [0, 2] {
                        b[k] = b[k].min(p[k] as f32 - 0.5);
                        b[k + 1] = b[k + 1].max(p[k] as f32 + 0.5);
                    }
                    levels[y].1 += [180., 116., 80., 35., 10., 135., 30.][m as usize];
                }
            }
        }
        let mut moment = [0.; 2];
        let mut load = 0.;
        for (y, (mass, capacity)) in levels.into_iter().enumerate().rev() {
            load += mass;
            for k in 0..2 {
                moment[k] += moments[y][k];
            }
            // The centre of gravity must project inside the surviving bearings.
            let off_axis = load > 300.
                && (0..2).any(|k| {
                    moment[k] < bounds[y][2 * k] * load || moment[k] > bounds[y][2 * k + 1] * load
                });
            if (load > capacity || off_axis) && load > 0. {
                return Some(y as i32);
            }
        }
        None
    }
    #[cfg(test)]
    pub fn blast(
        &mut self,
        center: [f32; 3],
        radius: f32,
        power: f32,
        glue: f32,
    ) -> Vec<Vec<usize>> {
        self.slice(center, center, radius, power, glue)
    }
    pub fn slice(
        &mut self,
        center: [f32; 3],
        end: [f32; 3],
        radius: f32,
        power: f32,
        glue: f32,
    ) -> Vec<Vec<usize>> {
        if radius <= 0.0 || power <= 0.0 {
            return vec![];
        }
        let mut cuts = Vec::new();
        self.bonds.retain_mut(|bond| {
            let center = nearest(bond.midpoint, center, end);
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
        let mut seen = vec![0u8; self.links.len()];
        let mut detached = Vec::new();
        let mut pending = cuts;
        while let Some(start) = pending.pop() {
            if seen[start] != 0 {
                continue;
            }
            seen[start] = 1;
            let mut group = vec![start];
            let mut grounded = false;
            let mut cursor = 0;
            while cursor < group.len() {
                let i = group[cursor];
                cursor += 1;
                for &j in &self.links[i] {
                    grounded |= i == j;
                    if seen[j] == 0 {
                        seen[j] = 1;
                        group.push(j);
                    }
                }
            }
            if grounded && let Some(level) = self.overloaded(&group) {
                // Preserve the upper storeys as one body until impact.
                self.failures += 1;
                for &i in &group {
                    seen[i] = 0;
                }
                for &i in &group {
                    let [_, y, _] = self.cells[i].0;
                    if y < level {
                        continue;
                    }
                    self.links[i].retain(|&j| {
                        let b = self.cells[j].0[1];
                        let cut = i == j || b < level;
                        if cut {
                            if b < level || i <= j {
                                self.broken += 1;
                            }
                            pending.push(i);
                            pending.push(j);
                        }
                        !cut
                    });
                }
                for &i in &group {
                    if self.cells[i].0[1] == level - 1 {
                        self.links[i].retain(|&j| self.cells[j].0[1] < level);
                    }
                }
                continue;
            }
            if !grounded {
                for &i in &group {
                    seen[i] = 2;
                }
                detached.push(group);
            }
        }
        // Detached faces retain their adjacency but no longer receive fixed-world hits.
        self.bonds
            .retain(|b| seen[b.ends[0]] != 2 && self.links[b.ends[0]].contains(&b.ends[1]));
        detached
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_towers_carry_their_own_weight() {
        for n in 0..crate::city::BLOCKS.len() {
            let mut cells = vec![];
            crate::city::tower(n, |p, m, _| cells.push((p, m)));
            let g = Graph::new(&cells);
            assert_eq!(
                g.overloaded(&(0..cells.len()).collect::<Vec<_>>()),
                None,
                "tower {n}"
            );
        }
    }

    #[test]
    fn same_column_cuts_hold_four_stories_but_drop_ten_once() {
        for (tower, stories) in [(16, 4), (0, 10)] {
            assert_eq!(crate::city::BLOCKS[tower].2, stories);
            let mut cells = vec![];
            crate::city::tower(tower, |p, m, _| cells.push((p, m)));
            let mut g = Graph::new(&cells);

            // Cut only the eight inner column bearings. Twelve corner bearings
            // still connect the upper floors to the grounded base.
            let mut falling = vec![];
            for x in [-7., 7.] {
                for z in [-2., 2.] {
                    for hit in [[x, 2.5, z], [z, 2.5, x]] {
                        falling.extend(g.blast(hit, 0.4, 1., 1.).into_iter().flatten());
                    }
                }
            }
            if stories == 4 {
                assert_eq!(g.broken(), 8);
                assert_eq!(g.failures, 0);
                assert!(falling.is_empty());
            } else {
                assert_eq!(g.failures, 1);
                falling.sort_unstable();
                let above: Vec<_> = (0..cells.len()).filter(|&i| cells[i].0[1] >= 3).collect();
                assert_eq!(falling.len(), above.len());
                assert_eq!(falling, above);
                assert!(g.blast([0., 40., 0.], 30., 10., 1.).is_empty());
            }
        }
    }

    #[test]
    fn loss_of_one_bearing_overloads_the_other() {
        let mut cells = vec![([0, 0, 0], 0), ([10, 0, 0], 0)];
        for y in 1..=20 {
            for x in 0..=10 {
                cells.push(([x, y, 0], 0));
            }
        }
        let mut g = Graph::new(&cells);
        assert!(
            g.overloaded(&(0..cells.len()).collect::<Vec<_>>())
                .is_none()
        );
        let groups = g.blast([0., 0., 0.], 0.8, 2., 1.);
        assert!(g.failures > 0);
        assert!(groups.iter().map(Vec::len).sum::<usize>() > 210);
    }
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
