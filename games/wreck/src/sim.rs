// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

use crate::magic::*;
use crate::{beacon, bonds::Graph, city, flight::Orb, grove, keep, lodge, rubble::Chunk};
pub type V = [f32; 3];
pub const DT: f32 = 1. / 60.;
pub const CELL: f32 = 0.2;
pub const CASTLE: V = [-2., 1.4, -4.5];
pub const OAK: V = [-4., 1., 3.];
pub const TARGETS: [V; 7] = [
    CASTLE,
    OAK,
    [2., 1., -5.],
    [-8., 1., 0.],
    [8., 1., -2.],
    [6., 1., 6.],
    [0., 2., -8.],
];

fn grid([x, y, z]: V) -> V {
    [x * 5., y * 5. - 0.5, z * 5.]
}
fn index([x, y, z]: [i32; 3]) -> Option<usize> {
    if (-265..100).contains(&x) && (-265..100).contains(&z) && (0..88).contains(&y) {
        Some(((x + 265) * 365 + z + 265) as usize * 88 + y as usize)
    } else {
        None
    }
}
fn occupied(map: &[u8], p: V) -> bool {
    index(grid(p).map(|x| x.round() as i32)).is_some_and(|i| map[i] != 0)
}

pub struct Runner {
    pub pos: V,
    pub yaw: f32,
    pub stride: f32,
    pub kick: V,
    pub fired: usize,
}
pub struct Wave {
    pub p: V,
    pub r: f32,
    pub age: f32,
    pub color: u32,
    pub force: f32,
}
pub struct World {
    pub runners: Vec<Runner>,
    pub waves: Vec<Wave>,
    pub marks: Vec<Mark>,
    pub spell: u8,
    pub player_hits: usize,
    pub player_breaks: usize,

    pub tick: usize,
    pub recoil: V,
    pub arcs: Vec<(V, V, f32)>,
    pub pos: Vec<V>,
    pub paint: Vec<(u8, u32)>,
    pub fixed: Vec<bool>,
    pub graph: Graph,
    map: Vec<u8>,
    resting: Vec<usize>,
    batches: Vec<usize>,
    pub chunks: Vec<Chunk>,
    pub orbs: Vec<Orb>,
    pub blasts: Vec<(V, f32, f32, usize, u8, &'static str)>,
    pub hero: V,
    pub velocity: V,
    pub yaw: f32,
    pub stride: f32,
    pub loose: usize,
    pub glue: f32,
}
impl World {
    pub fn city() -> Self {
        let mut w = Self::new();
        w.hero = city::PLAZA;
        for i in 0..5 {
            let a = i as f32 * std::f32::consts::TAU / 5.;
            w.runners.push(Runner {
                pos: [-23. + a.cos() * 5., 0., -23. + a.sin() * 5.],
                yaw: a,
                stride: 0.,
                kick: [0.; 3],
                fired: 0,
            });
        }
        w
    }
    pub fn new() -> Self {
        let mut cells = Vec::new();
        let mut paint = Vec::new();
        let mut map = vec![0; 365 * 365 * 88];
        let mut add = |x: i32, z: i32, build: &dyn Fn(&mut dyn FnMut([i32; 3], u8, u32))| {
            build(&mut |[i, j, k], m, c| {
                let p = [x + i, j, z + k];
                let id = index(p).unwrap();
                assert!(map[id] == 0, "overlap {p:?}");
                map[id] = 1;
                cells.push((p, m));
                paint.push((m, c));
            });
        };
        add(0, -40, &|f| keep::build(f));
        add(-40, 0, &|f| lodge::build(f));
        add(40, -10, &|f| beacon::build(f));
        add(39, 39, &|f| lodge::build(f));
        for (n, (x, z)) in [
            (-20, 15),
            (-38, -28),
            (32, -36),
            (55, -27),
            (-54, 21),
            (-22, 48),
            (12, 57),
            (60, 13),
            (-60, -13),
            (15, -66),
            (34, -61),
            (-26, -63),
        ]
        .into_iter()
        .enumerate()
        {
            add(x, z, &|f| grove::build(n as u32 + 11, f));
        }
        for (n, &(x, z, _)) in city::BLOCKS.iter().enumerate() {
            add(x * 5, z * 5, &|f| city::tower(n, f));
        }
        // Vertical runs of like voxels can share a draw call until they split.
        let mut order: Vec<usize> = (0..cells.len()).collect();
        order.sort_unstable_by_key(|&i| {
            let [x, y, z] = cells[i].0;
            (x, z, y)
        });
        let cells: Vec<_> = order.iter().map(|&i| cells[i]).collect();
        let paint = order.iter().map(|&i| paint[i]).collect();
        let pos = cells
            .iter()
            .map(|&([x, y, z], _)| [x as f32 * CELL, (y as f32 + 0.5) * CELL, z as f32 * CELL])
            .collect();
        Self {
            runners: vec![],
            waves: vec![],
            marks: vec![],
            arcs: vec![],
            spell: FIRE,

            player_hits: 0,
            player_breaks: 0,
            tick: 0,
            recoil: [0.; 3],
            pos,
            paint,
            fixed: vec![true; cells.len()],
            graph: Graph::new(&cells),
            map,
            resting: vec![],
            batches: vec![],
            chunks: vec![],
            orbs: vec![],
            blasts: vec![],
            hero: [0.; 3],
            velocity: [0.; 3],
            yaw: 3.4,
            stride: 0.,
            loose: 0,
            glue: 1.,
        }
    }
    pub fn solid(&self, p: V) -> bool {
        occupied(&self.map, p)
    }
    pub fn target(&self, shot: usize) -> V {
        let mut sites = city::BLOCKS
            .iter()
            .map(|&(x, z, _)| [x as f32, 0.9, z as f32])
            .chain(TARGETS)
            .collect::<Vec<_>>();
        sites.sort_by(|&a, &b| distance(a, self.hero).total_cmp(&distance(b, self.hero)));
        sites[shot % 6]
    }
    pub fn cast(&mut self, target: V, charge: f32) {
        self.launch(target, charge, self.spell, true);
    }
    pub fn launch(&mut self, target: V, charge: f32, el: u8, player: bool) {
        let [x, _, z] = self.hero;
        self.yaw = (target[0] - x).atan2(target[2] - z);
        let mut orb = Orb::new([x, 1.35, z], target, charge);
        orb.el = el;
        orb.player = player;
        self.orbs.push(orb);
    }
    // The same voxel grid catches falling bricks on settled debris. Invalidate
    // the sparse list whenever a blast or repair changes their supports.
    fn wake(&mut self) {
        for i in self.resting.drain(..) {
            self.map[i] = 0;
        }
        for c in &mut self.chunks {
            c.asleep = false;
        }
    }
    fn impact(&mut self, p: V, orb: Orb) {
        let previous = self.loose;
        let e = react(&mut self.marks, p, orb.el, orb.radius, orb.power);

        self.waves.push(Wave {
            p,
            r: e.radius * 1.65,
            age: 0.,
            color: color(orb.el),
            force: e.force,
        });
        if e.fracture > 0. {
            self.explode(p, e.radius, e.fracture, e.force, orb.el, e.name);
        }
        if e.arc {
            for i in 0..self.runners.len() {
                let mut q = self.runners[i].pos;
                q[1] = 0.8;
                if distance(q, p) < 8. {
                    self.arcs.push((p, q, 0.36));
                    self.explode(q, 1.8, 1.2, 1.2, STORM, "CONDUCT");
                    self.waves.push(Wave {
                        p: q,
                        r: 3.,
                        age: 0.,
                        color: color(STORM),
                        force: 1.,
                    });
                }
            }
        }
        if orb.player {
            self.player_hits += 1;
            if self.loose > previous {
                self.player_breaks += 1;
            }
        }
    }
    fn duel(&mut self) {
        self.tick += 1;
        self.marks.retain_mut(|m| {
            m.life -= DT;
            m.life > 0.
        });
        self.arcs.retain_mut(|a| {
            a.2 -= DT;
            a.2 > 0.
        });
        for i in 0..self.runners.len() {
            let id = (i + 2 + (self.tick / 360) % 3) % 5;
            let mut target = self.runners[id].pos;
            target[1] = 0.8;
            let npc = &mut self.runners[i];
            let a = (self.tick as f32 * 0.46 * DT) + i as f32 * 1.257;
            let goal = [
                self.hero[0] + a.cos() * 5.6,
                0.,
                self.hero[2] + a.sin() * 5.6,
            ];
            let dx = goal[0] - npc.pos[0];
            let dz = goal[2] - npc.pos[2];
            let norm = dx.hypot(dz).max(0.2);
            let old = npc.pos;
            for axis in [0, 2] {
                let mut q = npc.pos;
                q[axis] = (q[axis] + DT * ((goal[axis] - q[axis]) * 3.9 / norm + npc.kick[axis]))
                    .clamp(-51., 14.);
                npc.kick[axis] *= 0.93;
                if ![0.3, 0.9, 1.3]
                    .iter()
                    .any(|&y| occupied(&self.map, [q[0], y, q[2]]))
                {
                    npc.pos = q;
                }
            }
            npc.stride += distance(npc.pos, old) * 4.;
            npc.yaw = (target[0] - npc.pos[0]).atan2(target[2] - npc.pos[2]);
            if self.tick >= 75 && (self.tick - 75) % 165 == i * 33 {
                let mut from = npc.pos;
                from[1] = 1.1;
                let mut orb = Orb::new(from, target, 0.64);
                orb.el = [
                    FIRE, AIR, EARTH, STORM, FIRE, OIL, FIRE, WATER, FROST, STORM,
                ][(i + npc.fired) % 10];
                npc.fired += 1;
                self.orbs.push(orb);
            }
        }
        for wave in &mut self.waves {
            let before = wave.age * 24.;
            wave.age += DT;
            let hit = |p: V, kick: &mut V| {
                let dx = p[0] - wave.p[0];
                let dz = p[2] - wave.p[2];
                let d = dx.hypot(dz);
                if d >= before && d < wave.age * 24. && d < wave.r {
                    let v = wave.force * 19. * (1. - d / wave.r) / d.max(0.12);
                    kick[0] += dx * v;
                    kick[2] += dz * v;
                }
            };
            hit(self.hero, &mut self.recoil);
            for npc in &mut self.runners {
                hit(npc.pos, &mut npc.kick);
            }
        }
        self.waves.retain(|w| w.age * 24. < w.r);
    }
    fn explode(&mut self, p: V, r: f32, power: f32, force: f32, el: u8, name: &'static str) {
        self.wake();
        for debris in &mut self.chunks {
            debris.impulse(p, r * 1.4, force);
        }
        let first = self.chunks.len();
        let before = self.graph.broken();
        for group in self.graph.blast(grid(p), r / CELL, power, self.glue) {
            for &id in &group {
                self.fixed[id] = false;
                self.map[index(grid(self.pos[id]).map(|x| x.round() as i32)).unwrap()] = 0;
            }
            self.loose += group.len();
            self.chunks.push(Chunk::new(group, &self.pos, p, force));
        }
        if first < self.chunks.len() {
            self.batches.push(first);
        }
        self.blasts
            .push((p, r, 0., self.graph.broken() - before, el, name));
    }
    pub fn mend(&mut self) -> bool {
        let Some(&first) = self.batches.last() else {
            return false;
        };
        // Keep the doorway open if the mage is standing in it.
        if self.chunks[first..]
            .iter()
            .flat_map(|c| &c.cells)
            .any(|&id| {
                let [x, y, z] = self.pos[id];
                y < 1.6 && (x - self.hero[0]).hypot(z - self.hero[2]) < 0.48
            })
        {
            return false;
        }
        self.wake();
        self.batches.pop();
        let mut returned = vec![false; self.pos.len()];
        for c in self.chunks.drain(first..) {
            for id in c.cells {
                self.fixed[id] = true;
                returned[id] = true;
                self.loose -= 1;
                self.map[index(grid(self.pos[id]).map(|x| x.round() as i32)).unwrap()] = 1;
            }
        }
        let cells: Vec<_> = self
            .pos
            .iter()
            .enumerate()
            .map(|(id, &p)| (grid(p).map(|x| x.round() as i32), self.paint[id].0))
            .collect();
        self.graph
            .rejoin(Graph::new(&cells), &returned, &self.fixed);
        self.blasts.clear();
        true
    }
    pub fn step(&mut self, dir: V) {
        self.duel();
        for a in [0, 2] {
            self.velocity[a] += (dir[a] * 5. - self.velocity[a]) * 0.22;
            self.recoil[a] *= 0.93;
            let mut next = self.hero;
            next[a] = (next[a] + (self.velocity[a] + self.recoil[a]) * DT).clamp(-51., 14.);
            let [x, _, z] = next;
            if ![-0.22, 0.22].iter().any(|dx| {
                [-0.22, 0.22].iter().any(|dz| {
                    [0.15, 0.55, 0.95, 1.35].iter().any(|&y| {
                        index(grid([x + dx, y, z + dz]).map(|v| v.round() as i32))
                            .is_some_and(|i| self.map[i] == 1 || self.map[i] == 2 && y > 0.4)
                    })
                })
            }) {
                self.hero = next;
            } else {
                self.velocity[a] = 0.;
            }
        }
        let [x, _, z] = self.velocity;
        self.stride += x.hypot(z) * DT * 3.;
        if x.hypot(z) > 0.2 {
            self.yaw = x.atan2(z);
        }
        self.blasts.retain_mut(|b| {
            b.2 += DT;
            b.2 < 1.2
        });
        for i in (0..self.orbs.len()).rev() {
            if let Some(p) = self.orbs[i].step(DT, |p| occupied(&self.map, p)) {
                let orb = self.orbs.swap_remove(i);
                self.impact(p, orb);
            }
        }
        for c in &mut self.chunks {
            if !c.asleep && c.step(DT, |p| occupied(&self.map, p)) {
                for &id in &c.cells {
                    if let Some(i) = index(grid(c.point(self.pos[id])).map(|v| v.round() as i32)) {
                        if self.map[i] == 0 {
                            self.map[i] = 2;
                            self.resting.push(i);
                        }
                    }
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn five_wizards_keep_running() {
        let mut w = World::city();
        let starts = w.runners.iter().map(|n| n.pos).collect::<Vec<_>>();
        for _ in 0..600 {
            w.step([0.; 3]);
        }
        assert_eq!(w.runners.len(), 5);
        for (i, n) in w.runners.iter().enumerate() {
            assert!(n.fired >= 3 && n.pos != starts[i]);
        }
        println!(
            "NPCs freed {} bricks, {} overloads",
            w.loose, w.graph.failures
        );
        assert!(w.loose > 0);
    }
    #[test]
    fn air_pushes_without_contact() {
        let mut w = World::new();
        let mut orb = Orb::new([0.; 3], [0.; 3], 1.);
        orb.el = AIR;
        w.impact([-2., 0., 0.], orb);
        for _ in 0..16 {
            w.step([0.; 3]);
        }
        assert!(w.hero[0] > 1.);
    }
    #[test]
    fn village() {
        let mut w = World::new();
        println!("{} bricks", w.pos.len());
        assert!(w.pos.len() > 10000);
        for _ in 0..300 {
            w.step([0.; 3]);
        }
        assert_eq!(w.loose, 0);
        for t in [CASTLE, OAK] {
            let last = w.loose;
            w.cast(t, 0.65);
            for _ in 0..75 {
                w.step([0.; 3]);
            }
            assert!(w.loose > last + 10, "{t:?} {}", w.loose);
        }
        assert_eq!(
            w.fixed.iter().filter(|&&f| !f).count(),
            w.chunks.iter().map(|c| c.cells.len()).sum::<usize>()
        );
    }
    #[test]
    fn repair_and_refracture() {
        let mut w = World::new();
        for t in [CASTLE, OAK] {
            w.cast(t, 1.);
            for _ in 0..60 {
                w.step([0.; 3]);
            }
        }
        let n = w.loose;
        assert!(w.mend() && w.loose < n && w.loose > 0);
        assert!(w.mend() && w.loose == 0 && w.chunks.is_empty());
        assert!(!w.mend());
        w.cast(OAK, 1.);
        for _ in 0..60 {
            w.step([0.; 3]);
        }
        assert!(w.loose > 20);
    }
    #[test]
    fn rubble_stacks_and_wakes() {
        let mut w = World::new();
        let p = w.pos.len();
        w.pos.extend([[0., 0.1, 3.], [0., 3., 3.]]);
        for i in p..p + 2 {
            w.chunks.push(Chunk::new(vec![i], &w.pos, [0.; 3], 0.));
        }
        for _ in 0..180 {
            w.step([0.; 3]);
        }
        let y = w.chunks[1].point(w.pos[p + 1])[1];
        assert!((y - 0.3).abs() < 0.02, "{y}");
        w.explode([0., 0., 3.], 1., 1., 1., FIRE, "FIRE");
        w.step([0.; 3]);
        assert!(w.chunks[1].point(w.pos[p + 1])[1] > y);
    }
    #[test]
    fn sustained_fire_and_recovery() {
        let mut w = World::new();
        for target in TARGETS.into_iter().cycle().take(14) {
            w.cast(target, 1.);
            for _ in 0..72 {
                w.step([0.; 3]);
            }
            for c in &w.chunks {
                for &id in &c.cells {
                    assert!(c.point(w.pos[id]).into_iter().all(f32::is_finite));
                }
            }
        }
        assert!(w.loose > 2200);
        while w.mend() {}
        assert_eq!(w.loose, 0);
        assert!(w.pos.iter().all(|&p| w.solid(p)));
        assert!(w.resting.is_empty());
    }
    #[test]
    fn real_facade() {
        let count = |charge, glue| {
            let mut w = World::new();
            w.glue = glue;
            w.cast(CASTLE, charge);
            for _ in 0..40 {
                w.step([0.; 3]);
            }
            println!(
                "charge {charge} glue {glue} broken {} loose {}",
                w.graph.broken(),
                w.loose
            );
            w.graph.broken()
        };
        let light = count(0., 1.);
        assert!(light > 0);
        assert!(count(1., 1.) > light);
        assert!(count(0., 2.4) < light);
    }
}
