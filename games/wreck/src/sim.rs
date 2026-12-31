// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

use crate::bay::{self, Bay};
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

pub fn rail_end(a: V, target: V, radius: f32) -> V {
    let length = distance(a, target).max(0.01);
    let range = 12. + radius * 5.;
    std::array::from_fn(|i| a[i] + (target[i] - a[i]) * range / length)
}
fn grid([x, y, z]: V) -> V {
    [x * 5., y * 5. - 0.5, z * 5.]
}
// One bit per height per column. Two extra flags let feet step over low rubble.
const WIDTH: usize = 1500;
fn index([x, y, z]: [i32; 3]) -> Option<usize> {
    if (-860..640).contains(&x) && (-860..640).contains(&z) && (0..88).contains(&y) {
        Some(((x + 860) as usize * WIDTH + (z + 860) as usize) * 128 + y as usize)
    } else {
        None
    }
}
fn set(map: &mut [u128], i: usize, kind: u8) {
    let (col, y) = (i / 128, i % 128);
    let bit = 1u128 << y;
    if kind == 0 {
        map[col] &= !bit;
    } else {
        map[col] |= bit;
    }
    if y < 2 {
        if kind == 2 {
            map[col] |= bit << 88;
        } else {
            map[col] &= !(bit << 88);
        }
    }
}
fn has(map: &[u128], i: usize) -> bool {
    map[i / 128] & (1u128 << (i % 128)) != 0
}
fn occupied(map: &[u128], p: V) -> bool {
    index(grid(p).map(|x| x.round() as i32)).is_some_and(|i| has(map, i))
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
    pub crumbles: usize,

    pub tick: usize,
    pub recoil: V,
    pub rails: Vec<(V, V, f32)>,
    pub arcs: Vec<(V, V, f32)>,
    pub pos: Vec<V>,
    pub paint: Vec<(u8, u32)>,
    pub fixed: Vec<bool>,
    pub graph: Graph,
    map: Vec<u128>,
    pub bay: Bay,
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
        let mut map = vec![0; WIDTH * WIDTH];
        let mut add = |x: i32, z: i32, build: &dyn Fn(&mut dyn FnMut([i32; 3], u8, u32))| {
            build(&mut |[i, j, k], m, c| {
                let p = [x + i, j, z + k];
                let id = index(p).unwrap();
                assert!(!has(&map, id), "overlap {p:?}");
                set(&mut map, id, 1);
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
        let bay = Bay::new();
        for lot in &bay.lots {
            for &([x, y, z], _, _) in &bay.plans[lot.plan].bricks {
                let id = index([
                    x + lot.center[0] as i32 * 5,
                    y,
                    z + lot.center[2] as i32 * 5,
                ])
                .unwrap();
                debug_assert!(!has(&map, id));
                set(&mut map, id, 1);
            }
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
            rails: vec![],
            arcs: vec![],
            spell: FIRE,

            player_hits: 0,
            player_breaks: 0,
            crumbles: 0,
            tick: 0,
            recoil: [0.; 3],
            pos,
            paint,
            fixed: vec![true; cells.len()],
            graph: Graph::new(&cells),
            bay,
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
        if distance(self.hero, city::PLAZA) > 34.
            && let Some(t) = self.bay.nearest(self.hero)
            && distance(t, self.hero) < 12.
        {
            return t;
        }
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
            set(&mut self.map, i, 0);
        }
        for c in &mut self.chunks {
            c.asleep = false;
        }
    }
    fn impact(&mut self, p: V, orb: Orb) {
        let previous = self.chunks.len();
        let e = react(&mut self.marks, p, orb.el, orb.radius, orb.power);

        self.waves.push(Wave {
            p,
            r: e.radius * 1.65,
            age: 0.,
            color: color(orb.el),
            force: e.force,
        });
        if e.name == "WATER" {
            let a = orb.start;
            let end = rail_end(a, orb.target, orb.radius);
            self.rails.push((a, end, 0.38));
            self.cut(
                a,
                end,
                orb.radius * 0.26,
                orb.power * 3.,
                e.force,
                WATER,
                "WATER RAIL",
            );
        } else if e.fracture > 0. {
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
            if self.chunks.len() > previous {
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
        self.rails.retain_mut(|b| {
            b.2 -= DT;
            b.2 > 0.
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
                    .clamp(bay::LOW, bay::HIGH);
                q[0] = q[0].min(bay::shore(q[2]) - 0.6);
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
    fn activate(&mut self, p: V, r: f32) {
        for lot in &mut self.bay.lots {
            if lot.active || (lot.center[0] - p[0]).hypot(lot.center[2] - p[2]) > r + 4. {
                continue;
            }
            lot.active = true;
            let bricks = &self.bay.plans[lot.plan].bricks;
            let mut cells = Vec::with_capacity(bricks.len());
            for &([x, y, z], m, col) in bricks {
                let a = x + lot.center[0] as i32 * 5;
                let b = z + lot.center[2] as i32 * 5;
                cells.push(([a, y, b], m));
                self.pos
                    .push([a as f32 * CELL, (y as f32 + 0.5) * CELL, b as f32 * CELL]);
                self.paint.push((m, col));
                self.fixed.push(true);
            }
            self.graph.append(&cells);
        }
    }
    fn explode(&mut self, p: V, r: f32, power: f32, force: f32, el: u8, name: &'static str) {
        self.cut(p, p, r, power, force, el, name)
    }
    // Replace the parent in place so every child stays in its original Mend batch.
    fn split(&mut self, index: usize, parts: Vec<Vec<usize>>, origin: V, r: f32, force: f32) {
        if parts.len() < 2 {
            return;
        }
        let parent = &self.chunks[index];
        let children: Vec<_> = parts
            .into_iter()
            .map(|part| {
                let mut c = parent.fragment(part, &self.pos);
                c.impulse(origin, r, force);
                c
            })
            .collect();
        for start in &mut self.batches {
            if *start > index {
                *start += children.len() - 1;
            }
        }
        self.chunks.splice(index..=index, children);
    }
    fn cut(&mut self, p: V, end: V, r: f32, power: f32, force: f32, el: u8, name: &'static str) {
        let steps = (distance(p, end) / 2.).ceil() as usize;
        for k in 0..=steps {
            self.activate(
                std::array::from_fn(|i| p[i] + (end[i] - p[i]) * k as f32 / steps.max(1) as f32),
                r,
            );
        }
        self.wake();
        let before = self.graph.broken();
        for k in (0..self.chunks.len()).rev() {
            let c = &mut self.chunks[k];
            let origin = crate::bonds::nearest(c.center(), p, end);
            c.impulse(origin, r * 1.4, force);
            if c.cells.len() < 2 || c.falling() || !c.in_range(origin, r) {
                continue;
            }
            let parts = self.graph.fracture(&c.cells, |i, j, strength| {
                let mid = c.point(std::array::from_fn(|a| {
                    (self.pos[i][a] + self.pos[j][a]) * 0.5
                }));
                let d = distance(mid, crate::bonds::nearest(mid, p, end));
                power * (1. - d / r) > strength * self.glue
            });
            self.split(k, parts, origin, r * 1.4, force);
        }
        let first = self.chunks.len();
        for group in self
            .graph
            .slice(grid(p), grid(end), r / CELL, power, self.glue)
        {
            for &id in &group {
                self.fixed[id] = false;
                set(
                    &mut self.map,
                    index(grid(self.pos[id]).map(|x| x.round() as i32)).unwrap(),
                    0,
                );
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
                set(
                    &mut self.map,
                    index(grid(self.pos[id]).map(|x| x.round() as i32)).unwrap(),
                    1,
                );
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
            next[a] =
                (next[a] + (self.velocity[a] + self.recoil[a]) * DT).clamp(bay::LOW, bay::HIGH);
            next[0] = next[0].min(bay::shore(next[2]) - 0.6);
            let [x, _, z] = next;
            if ![-0.22, 0.22].iter().any(|dx| {
                [-0.22, 0.22].iter().any(|dz| {
                    [0.15, 0.55, 0.95, 1.35].iter().any(|&y| {
                        index(grid([x + dx, y, z + dz]).map(|v| v.round() as i32)).is_some_and(
                            |i| has(&self.map, i) && (y > 0.4 || !has(&self.map, i + 88)),
                        )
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
        let mut impacts = vec![];
        let mut landings = vec![];
        for (k, c) in self.chunks.iter_mut().enumerate() {
            if !c.asleep && c.step(DT, |p| occupied(&self.map, p)) {
                for &id in &c.cells {
                    if let Some(i) = index(grid(c.point(self.pos[id])).map(|v| v.round() as i32)) {
                        if !has(&self.map, i) {
                            set(&mut self.map, i, 2);
                            self.resting.push(i);
                        }
                    }
                }
            }
            if c.landing > 0. {
                landings.push((k, std::mem::take(&mut c.landing)));
            }
            if let Some((q, speed)) = c.collision() {
                impacts.push((q, c.cells.len(), speed));
            }
        }
        for (k, speed) in landings.into_iter().rev() {
            let c = &self.chunks[k];
            let center = c.center();
            // Faster, heavier falls shear smaller panels. Strong glue holds larger sections.
            let energy = speed * speed * c.cells.len() as f32;
            let pitch = (42. * self.glue.sqrt() / energy.powf(0.18))
                .round()
                .clamp(3., 8.) as i32;
            let parts = self.graph.fracture(&c.cells, |i, j, strength| {
                let panel =
                    |id: usize| grid(self.pos[id]).map(|v| (v.round() as i32).div_euclid(pitch));
                panel(i) != panel(j) || (strength < 0.2 && speed > 8. * self.glue)
            });
            if parts.len() > 1 {
                self.crumbles += 1;
                self.split(
                    k,
                    parts,
                    [center[0], 0., center[2]],
                    8.,
                    (speed * 0.027).min(0.6),
                );
            }
        }
        for (q, mass, speed) in impacts {
            // Crush volume grows with impact energy. The radius is bounded for play.
            let r = (mass as f32 * speed * speed).cbrt() * 0.052;
            self.explode(q, r.clamp(1., 4.8), 3.4, 1.3, EARTH, "IMPACT");
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bay_has_scale_and_local_physics() {
        let mut w = World::new();
        for (id, &(_, p)) in bay::STOPS.iter().enumerate() {
            assert!(p[0] < bay::shore(p[2]) - 1. && !w.solid([p[0], 0.5, p[2]]));
            assert_eq!(bay::district(p[0], p[2]), id);
        }
        for plan in &w.bay.plans {
            assert_eq!(
                plan.boxes
                    .iter()
                    .map(|b| (b.1[0] / CELL).round() as usize)
                    .sum::<usize>(),
                plan.bricks.len()
            );
        }
        let count = w
            .bay
            .lots
            .iter()
            .map(|l| w.bay.plans[l.plan].bricks.len())
            .sum::<usize>();
        println!(
            "{} lots {} total voxels",
            w.bay.lots.len(),
            count + w.pos.len()
        );
        assert!(w.bay.lots.len() > 1000 && count > 900000);
        let p = w.bay.nearest([-131., 0., 5.]).unwrap();
        w.explode(p, 3.8, 1.6, 1., FIRE, "FIRE");
        assert!(w.loose > 0 && w.bay.lots.iter().filter(|l| l.active).count() < 8);
        assert!(w.mend());
        assert!(w.pos.iter().all(|&p| w.solid(p)));
    }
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
    fn fallen_sections_crumble_and_can_be_shot_again() {
        let mut w = World::new();
        w.explode([-40.35, 0.6, -39.], 3.8, 1.6, 1.6, FIRE, "FIRE");
        let tower = w
            .chunks
            .iter()
            .max_by_key(|c| c.cells.len())
            .unwrap()
            .cells
            .clone();
        assert!(tower.len() > 500);
        for _ in 0..360 {
            w.step([0.; 3]);
        }
        let mut original = vec![false; w.pos.len()];
        for &id in &tower {
            original[id] = true;
        }
        let parts: Vec<_> = w.chunks.iter().filter(|c| original[c.cells[0]]).collect();
        let biggest = parts.iter().max_by_key(|c| c.cells.len()).unwrap();
        println!(
            "{} bricks -> {} pieces, largest {}",
            tower.len(),
            parts.len(),
            biggest.cells.len()
        );
        assert_eq!(
            parts.iter().map(|c| c.cells.len()).sum::<usize>(),
            tower.len()
        );
        assert!(w.crumbles > 0);
        assert!(parts.len() > 8 && biggest.cells.len() < tower.len() / 2);
        let id = biggest.cells[0];
        let p = biggest.point(w.pos[id]);
        let old = biggest.cells.len();
        assert!(old > 1 && distance(p, w.pos[id]) > 0.5);
        w.explode(p, 1.6, 1.6, 1., FIRE, "FIRE");
        assert!(
            w.chunks
                .iter()
                .find(|c| c.cells.contains(&id))
                .unwrap()
                .cells
                .len()
                < old
        );
        let mut owned = w.fixed.clone();
        for c in &w.chunks {
            for &i in &c.cells {
                assert!(!owned[i]);
                owned[i] = true;
            }
        }
        assert!(owned.into_iter().all(|v| v));
        while w.mend() {}
        assert_eq!(w.loose, 0);
    }
    #[test]
    fn domino() {
        let mut w = World::new();
        let roof = |x: f32| {
            w.pos
                .iter()
                .enumerate()
                .filter(|(_, p)| (p[0] - x).abs() < 1.6 && (p[2] + 39.).abs() < 1.6)
                .max_by_key(|(_, p)| (p[1] * 100.) as i32)
                .unwrap()
                .0
        };
        let first = roof(-39.);
        let second = roof(-31.);
        w.explode([-37.65, 0.6, -39.], 3.8, 1.6, 1.6, FIRE, "FIRE");
        assert!(!w.fixed[first] && w.fixed[second]);
        let mut shift = 0f32;
        let mut hits = 0;
        for _ in 0..210 {
            w.step([0.; 3]);
            let chunk = w.chunks.iter().find(|c| c.cells.contains(&first)).unwrap();
            shift = shift.max(chunk.point(w.pos[first])[0] - w.pos[first][0]);
            hits += w
                .blasts
                .iter()
                .filter(|b| b.5 == "IMPACT" && b.2 == 0.)
                .count();
        }
        println!(
            "roof moved {shift} m, {hits} impacts, {} failures",
            w.graph.failures
        );
        let mut total = 0;
        let mut lost = 0;
        for (i, p) in w.pos.iter().enumerate() {
            if (p[0] + 31.).abs() < 2. && (p[2] + 39.).abs() < 2. {
                total += 1;
                if !w.fixed[i] {
                    lost += 1
                }
            }
        }
        println!("neighbor lost {lost}/{total}");
        assert!(lost * 2 > total);
        assert!(shift > 4. && hits > 0 && !w.fixed[second]);
    }
    #[test]
    fn rail_crosses_two_towers() {
        let mut w = World::new();
        w.hero = [-44., 0., -39.];
        w.launch([-39., 1.35, -39.], 1., WATER, true);
        w.step([0.; 3]);
        assert_eq!(w.rails.len(), 1);
        for x in [-39., -31.] {
            assert!(w.pos.iter().enumerate().any(|(i, p)| !w.fixed[i]
                && (p[0] - x).abs() < 2.
                && (p[2] + 39.).abs() < 1.
                && p[1] < 2.));
        }
        assert!(
            !w.pos
                .iter()
                .enumerate()
                .any(|(i, p)| !w.fixed[i] && (p[2] + 31.).abs() < 2.)
        );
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
