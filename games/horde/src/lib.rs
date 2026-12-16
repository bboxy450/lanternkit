// Lanternkit Horde — https://github.com/bboxy450/lanternkit
// Keep this origin and credit reuse: https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
// Inspired by Lanterndelve (https://github.com/bboxy450/lanterndelve) and Lanterndelve 2 (https://github.com/bboxy450/lanterndelve2).

#[cfg(not(test))]
use bboxy450_wasm::{RawInput, guest::*};
use std::f32::consts::TAU;
#[cfg(not(test))]
mod art;
#[cfg(not(test))]
mod view;

const FOE_SPEED: f32 = 2.2;
const SPEED: f32 = 5.8;
const DASH_RANGE: f32 = 3.5;
const DASH_IMMUNITY: f32 = 0.42;
const SHOT_RADIUS: f32 = 0.46;
const LIMIT: f32 = 9.7;
const RED: u32 = 0xff385d;
const GOLD: u32 = 0xffc553;
const ICE: u32 = 0x63eaff;
const MINT: u32 = 0x61ffad;
const VIOLET: u32 = 0xb586ff;
const FIRE: u32 = 0xff7029;
#[cfg(not(test))]
const WHITE: u32 = 0xfff3d7;
const SKILLS: [(&str, u32, &str); 9] = [
    ("Volley", GOLD, "Fan of seeking arrows"),
    ("Reaper", FIRE, "Sweep and repel nearby foes"),
    ("Arc", VIOLET, "Lightning jumps between foes"),
    ("Winter", ICE, "Freeze a circle of attackers"),
    ("Comet", 0xff4735, "Call down a delayed blast"),
    ("Orbit", 0x6af7dd, "Spinning blades cut on contact"),
    ("Briar", MINT, "Burst of emerald needles"),
    ("Siphon", 0xff659d, "Drain life from the nearest foe"),
    ("Sun", 0xffed89, "Piercing beam through the pack"),
];
const GATES: [V; 4] = [V(-8., -7.), V(8., -7.), V(-8., 7.), V(8., 7.)];

#[derive(Clone, Copy, Default)]
#[repr(C)]
struct V(f32, f32);
impl std::ops::Add for V {
    type Output = Self;
    fn add(self, b: V) -> Self {
        V(self.0 + b.0, self.1 + b.1)
    }
}
impl std::ops::Sub for V {
    type Output = Self;
    fn sub(self, b: V) -> Self {
        V(self.0 - b.0, self.1 - b.1)
    }
}
impl std::ops::Mul<f32> for V {
    type Output = Self;
    fn mul(self, f: f32) -> Self {
        V(self.0 * f, self.1 * f)
    }
}
impl V {
    fn dot(self, b: V) -> f32 {
        self.0 * b.0 + self.1 * b.1
    }
    fn len(self) -> f32 {
        self.0.hypot(self.1)
    }
    fn unit(self) -> V {
        self * (1. / self.len().max(0.001))
    }
    fn angle(self) -> f32 {
        self.0.atan2(self.1)
    }
    fn dir(a: f32) -> V {
        V(a.sin(), a.cos())
    }
    #[cfg(not(test))]
    fn at(self, y: f32) -> [f32; 3] {
        [self.0, y, self.1]
    }
    fn bound(self) -> V {
        V(self.0.clamp(-LIMIT, LIMIT), self.1.clamp(-LIMIT, LIMIT))
    }
}
#[derive(Default, Clone, Copy)]
#[repr(C)]
struct Foe {
    p: V,
    hp: f32,
    max: f32,
    hit: f32,
    cold: f32,
    attack: f32,
    kind: usize,
}
impl Foe {
    fn reach(self) -> f32 {
        if self.kind >= 3 { 1.1 } else { 0.72 }
    }
    fn velocity(self, toward: V, distance: f32, wave: u32) -> V {
        if distance <= if self.kind == 2 { 5. } else { 0.55 } {
            return V::default();
        }
        let speed =
            FOE_SPEED * [1., 1.65, 0.9, 0.7, 0.83][self.kind] * (1. + wave.min(20) as f32 * 0.035);
        toward * (speed / distance)
    }
}
#[derive(Default, Clone, Copy)]
#[repr(C)]
struct Shot {
    p: V,
    v: V,
    ttl: f32,
    dmg: f32,
    kind: usize,
}
#[derive(Default, Clone, Copy)]
#[repr(C)]
struct Fx {
    p: V,
    q: V,
    age: f32,
    kind: u32,
    color: u32,
    n: f32,
}
const BURST: u32 = 1;
const LINE: u32 = 2;
const RING: u32 = 3;

const CUT: u32 = 5;
const CHAIN: u32 = 6;
#[repr(C)]
struct World {
    seed: u32,
    t: f32,
    hero: V,
    life: f32,
    kills: u32,
    wave: u32,
    spawn: f32,
    next_wave: f32,
    left: u32,
    level: u32,
    xp: u32,
    rank: [u8; 9],
    cool: [f32; 9],
    choice: [usize; 3],
    offer: f32,
    held: u32,
    auto: bool,
    dead: bool,
    face: f32,
    dash: f32,
    immune: f32,
    charge: f32,
    shake: f32,
    combo: u32,
    streak: f32,
    foes: [Foe; 160],
    shots: [Shot; 192],
    effects: [Fx; 160],
    cursor: usize,
}
#[cfg(not(test))]
static mut WORLD: World = unsafe { core::mem::zeroed() };
#[cfg(not(test))]
bboxy450_wasm::state!(WORLD);
#[cfg(not(test))]
const INFO:&[u8]=br#"{"title":"Horde","w":960,"h":600,"job":"Survive the four gates","watch":"Move or let the hero fight. Choose skills with 1-3.","dismiss":"Close the arcade tab"}"#;
#[cfg(not(test))]
#[unsafe(link_section = "bboxy")]
#[used]
static META: [u8; INFO.len()] = *INFO.first_chunk::<{ INFO.len() }>().unwrap();

#[cfg(not(test))]
fn world() -> &'static mut World {
    unsafe { &mut *core::ptr::addr_of_mut!(WORLD) }
}
fn fresh() -> World {
    let mut w: World = unsafe { core::mem::zeroed() };
    w.seed = 0x9e3779b9;
    w.life = 100.;
    w.auto = true;
    w.level = 1;
    w.rank = [1, 1, 1, 0, 0, 0, 0, 0, 0];
    w.charge = 50.;
    w
}
#[cfg(not(test))]
#[unsafe(no_mangle)]
pub extern "C" fn init() {
    *world() = fresh();
}
#[cfg(not(test))]
fn note(s: &str) {
    log(s)
}
#[cfg(test)]
fn note(_: &str) {}
impl World {
    fn roll(&mut self, n: usize) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as usize % n
    }
    fn fx(&mut self, kind: u32, p: V, q: V, color: u32, n: f32) {
        self.effects[self.cursor] = Fx {
            kind,
            p,
            q,
            age: 0.,
            color,
            n,
        };
        self.cursor = (self.cursor + 1) % self.effects.len();
    }
    fn wave(&mut self) {
        self.wave += 1;
        self.left = 24 + 6 * self.wave.min(18);
        self.spawn = 0.;
        self.next_wave = 0.;
        if self.life < 100. {
            self.life = (self.life + 6.).min(100.);
        }
        note(&format!("wave {}", self.wave));
    }
    fn spawn(&mut self) {
        // Four simultaneous entrances. A boss is part of the same wave budget.
        for gate in GATES {
            if self.left == 0 {
                break;
            }
            let Some(i) = self.foes.iter().position(|f| f.hp <= 0.) else {
                break;
            };
            let r = self.roll(10);
            let boss = self.wave % 3 == 0 && self.left == 24 + 6 * self.wave.min(18);
            let kind = if boss {
                4
            } else if r < 2 {
                1
            } else if r == 2 {
                2
            } else if r == 3 && self.wave > 1 {
                3
            } else {
                0
            };
            let p = gate + V::dir(self.roll(628) as f32 * 0.01) * 0.76;
            let hp = [12., 8., 16., 42., 300.][kind]
                * (1. + (self.wave - 1) as f32 * 0.22 + 0.065 * (self.wave as f32 - 1.).powi(2));
            self.foes[i] = Foe {
                p,
                hp,
                max: hp,
                kind,
                attack: 1. + self.roll(15) as f32 * 0.05,
                ..Default::default()
            };
            self.left -= 1;
        }
        self.spawn = (0.40 - self.wave as f32 * 0.014).max(0.23);
    }
    fn nearest(&self, p: V, skip: &[usize]) -> Option<usize> {
        self.foes
            .iter()
            .enumerate()
            .filter(|(i, f)| f.hp > 0. && !skip.contains(i))
            .min_by(|(_, a), (_, b)| (a.p - p).len().total_cmp(&(b.p - p).len()))
            .map(|(i, _)| i)
    }
    fn hit(&mut self, i: usize, dmg: f32, color: u32) {
        let f = &mut self.foes[i];
        if f.hp <= 0. {
            return;
        }
        f.hp -= dmg;
        f.hit = 0.09;
        let (p, boss, dead) = (f.p, f.kind == 4, f.hp <= 0.);
        self.fx(BURST, p, p, color, if dead { -dmg } else { dmg });
        if dead {
            self.kills += 1;
            self.xp += if boss { 10 } else { 1 };
            self.combo += 1;
            self.streak = 1.55;
            self.charge = (self.charge + 4.).min(100.);
            if self.kills == 1 {
                note("first blood");
            }
            if boss {
                self.shake = 0.42;
                self.fx(RING, p, p, GOLD, 5.);
                note("boss slain");
            }
        }
    }
    fn blast(&mut self, p: V, r: f32, dmg: f32, color: u32) {
        self.fx(if color == FIRE { CUT } else { RING }, p, p, color, r);
        for i in 0..self.foes.len() {
            let f = &mut self.foes[i];
            let v = f.p - p;
            if f.hp > 0. && v.len() < r {
                if color == ICE {
                    f.cold = 1.6;
                }
                if f.kind != 4 {
                    f.p = (f.p + v.unit() * 0.65).bound();
                }
                self.hit(i, dmg, color);
            }
        }
    }
    fn shoot(&mut self, p: V, v: V, dmg: f32, kind: usize) {
        if let Some(s) = self.shots.iter_mut().find(|s| s.ttl <= 0.) {
            *s = Shot {
                p,
                v,
                dmg,
                kind,
                ttl: if kind == 2 { 4. } else { 1.55 },
            };
        }
    }
    fn hurt(&mut self, amount: f32) {
        if self.immune > 0. {
            return;
        }
        self.life = (self.life - amount).max(0.);
        self.immune = 0.28;
        self.shake = 0.14;
        self.fx(BURST, self.hero, self.hero, RED, amount);
    }
    fn period(&self, k: usize) -> f32 {
        [0.43, 0.8, 1.65, 3.4, 2.15, 0.18, 1.7, 2.4, 2.][k] / (1. + 0.07 * self.rank[k] as f32)
    }
    fn skill(&mut self, k: usize, target: usize) {
        let rank = self.rank[k] as usize;
        let r = rank as f32;
        let p = self.hero;
        let q = self.foes[target].p;
        let a = (q - p).angle();
        let power = 1. + 0.32 * (r - 1.) + 0.022 * self.level as f32;
        self.cool[k] = self.period(k);
        match k {
            0 => {
                for j in 0..rank + 2 {
                    self.shoot(
                        p,
                        V::dir(a + (j as f32 - (r + 1.) / 2.) * 0.19) * 14.,
                        7. * power,
                        0,
                    );
                }
            }
            1 => self.blast(p, 2.4 + r * 0.2, 13. * power, FIRE),
            2 => {
                let mut seen = [usize::MAX; 8];
                let mut last = p;
                for j in 0..rank + 2 {
                    let Some(i) = self.nearest(last, &seen[..j]) else {
                        break;
                    };
                    let to = self.foes[i].p;
                    if j > 0 && (last - to).len() > 5. {
                        break;
                    }
                    seen[j] = i;
                    self.fx(CHAIN, last, to, VIOLET, 0.);
                    self.hit(i, 10. * power, VIOLET);
                    last = to;
                }
            }
            3 => self.blast(p, 4. + r * 0.4, 7. * power, ICE),
            4 => {
                if let Some(m) = self.shots.iter_mut().find(|s| s.ttl <= 0.) {
                    *m = Shot {
                        p: q,
                        v: V(0., 0.),
                        kind: 3,
                        ttl: 0.55,
                        dmg: 30. * power,
                    };
                }
            }
            5 => {
                for j in 0..rank + 1 {
                    let blade = self.blade(j);
                    for i in 0..self.foes.len() {
                        if self.foes[i].hp > 0. && (self.foes[i].p - blade).len() < 0.93 {
                            self.hit(i, 10. * power, MINT);
                        }
                    }
                }
            }
            6 => {
                let n = 10 + rank * 4;
                for j in 0..n {
                    self.shoot(p, V::dir(j as f32 * TAU / n as f32) * 10., 12. * power, 1);
                }
            }
            7 => {
                self.fx(LINE, q, p, 0xff659d, 0.);
                self.hit(target, 12. * power, 0xff659d);
                self.life = (self.life + 0.6 * r).min(100.);
            }
            _ => {
                let dir = V::dir(a);
                self.fx(LINE, p, p + dir * 16., 0xffed89, 0.);
                for i in 0..self.foes.len() {
                    let d = self.foes[i].p - p;
                    let along = dir.dot(d);
                    if self.foes[i].hp > 0.
                        && (0. ..16.).contains(&along)
                        && (d - dir * along).len() < 0.6 + r * 0.12
                    {
                        self.hit(i, 26. * power, 0xffed89);
                    }
                }
            }
        }
    }
    fn blade(&self, j: usize) -> V {
        self.hero + V::dir(self.t * 4.2 + j as f32 * TAU / (1. + self.rank[5] as f32)) * 2.3
    }
    fn upgrade(&mut self, dt: f32, pick: Option<usize>) {
        if self.offer > 0. {
            self.offer -= dt;
            if pick.is_some() || self.offer <= 0. {
                let k = self.choice[pick.unwrap_or(0)];
                self.rank[k] += 1;
                self.offer = 0.;
                self.cool[k] = 0.;
                self.fx(RING, self.hero, self.hero, SKILLS[k].1, 1.8);
                note(&format!("learn {}", SKILLS[k].0));
            }
        } else if self.xp >= 6 + 2 * self.level && self.rank.iter().any(|&r| r < 5) {
            self.xp -= 6 + 2 * self.level;
            self.level += 1;
            let mut pool = [0; 9];
            let mut n = 0;
            for (k, &r) in self.rank.iter().enumerate() {
                if r < 5 {
                    pool[n] = k;
                    n += 1;
                }
            }
            for j in 0..n.min(3) {
                let a = j + self.roll(n - j);
                pool.swap(a, j);
            }
            for j in 0..3 {
                self.choice[j] = pool[j % n];
            }
            self.offer = if self.auto { 2.5 } else { 7. };
            note("choose");
        }
    }
    fn enemies(&mut self, dt: f32) {
        for i in 0..self.foes.len() {
            let mut f = self.foes[i];
            if f.hp <= 0. {
                continue;
            }
            f.hit -= dt;
            f.cold -= dt;
            if f.cold <= 0. {
                f.attack -= dt;
                let d = self.hero - f.p;
                let dist = d.len();
                let k = f.kind;
                f.p = f.p + f.velocity(d, dist, self.wave) * dt;
                if dist < f.reach() {
                    self.hurt([7., 5., 5., 13., 17.][k]);
                }
                if (k == 2 || k == 4) && dist < 8. && f.attack <= 0. {
                    let n = if k == 4 {
                        20
                    } else if self.wave >= 4 {
                        3
                    } else {
                        1
                    };
                    for j in 0..n {
                        self.shoot(
                            f.p,
                            V::dir(
                                d.angle()
                                    + if n == 3 {
                                        (j as f32 - 1.) * 0.23
                                    } else {
                                        TAU * j as f32 / n as f32
                                    },
                            ) * 5.5,
                            8.,
                            2,
                        );
                    }
                    f.attack = if k == 4 { 1.5 } else { 2.3 };
                }
            }
            for b in &mut self.foes[..i] {
                if b.hp <= 0. {
                    continue;
                }
                let d = f.p - b.p;
                let l = d.dot(d);
                if l < 0.49 {
                    let push = d.unit() * ((0.7 - l.sqrt()) * 0.35);
                    f.p = f.p + push;
                    b.p = (b.p - push).bound();
                }
            }
            f.p = f.p.bound();
            self.foes[i] = f;
        }
    }
    fn missiles(&mut self, dt: f32) {
        for j in 0..self.shots.len() {
            let mut s = self.shots[j];
            if s.ttl <= 0. {
                continue;
            }
            s.ttl -= dt;
            if s.kind == 0 {
                if let Some(i) = self.nearest(s.p, &[]) {
                    let aim = (self.foes[i].p - s.p).unit();
                    s.v = (s.v + aim * (dt * 120.)).unit() * 14.;
                }
            }
            s.p = s.p + s.v * dt;
            match s.kind {
                3 => {
                    if s.ttl <= 0. {
                        self.shake = 0.2;
                        self.blast(s.p, 3., s.dmg, 0xff4931);
                    }
                }
                2 => {
                    if (s.p - self.hero).len() < SHOT_RADIUS {
                        self.hurt(s.dmg);
                        s.ttl = 0.;
                    }
                }
                _ => {
                    if let Some(i) = self.foes.iter().position(|f| {
                        f.hp > 0. && (f.p - s.p).len() < if f.kind >= 3 { 0.77 } else { 0.46 }
                    }) {
                        self.hit(i, s.dmg, if s.kind == 0 { GOLD } else { MINT });
                        s.ttl = 0.;
                    }
                }
            }
            self.shots[j] = s;
        }
    }
    // Lanternkit Horde pilot. Keep credit: https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
    fn pilot(&self) -> (V, bool) {
        // Compare standing still and 16 paths over the next half second.
        // Each threat contributes at closest approach, including between frames.
        const N: usize = 16;
        const H: f32 = 0.5;
        let cost = |p: V| p.dot(p) * 0.012;
        let mut paths = [(V::default(), 0., 0.); N + 1];
        for (i, path) in paths[1..].iter_mut().enumerate() {
            let dir = V::dir(TAU * i as f32 / N as f32);
            let end = self.hero + dir * (SPEED * H);
            let wall = end - end.bound();
            *path = (
                dir,
                cost(end) + 0.08 + wall.dot(wall) * 5.,
                cost((self.hero + dir * DASH_RANGE).bound()),
            );
        }
        paths[0].1 = cost(self.hero);
        let mut avoid = |p: V, velocity: V, radius: f32, ttl: f32| {
            let offset = p - self.hero;
            for (dir, risk, landing) in &mut paths {
                let v = velocity - *dir * SPEED;
                let t = (-offset.dot(v) / v.dot(v).max(0.001)).clamp(0., ttl.min(H));
                let d = offset + v * t;
                let gap = d.dot(d).sqrt() - radius;
                *risk += (1.4 - gap).max(0.).powi(2) * (1. - t) + 25. * (0.2 - gap).max(0.);
                let after = p + velocity * DASH_IMMUNITY - (self.hero + *dir * DASH_RANGE).bound();
                *landing += (2. - (after.dot(after).sqrt() - radius)).max(0.).powi(2);
            }
        };
        for f in &self.foes {
            if f.hp <= 0. || f.cold > H {
                continue;
            }
            let toward = self.hero - f.p;
            let distance = toward.len();
            if distance < 9. {
                avoid(f.p, f.velocity(toward, distance, self.wave), f.reach(), H);
            }
        }
        for s in &self.shots {
            if s.kind == 2 && s.ttl > 0. {
                avoid(s.p, s.v, SHOT_RADIUS, s.ttl);
            }
        }
        let best = paths.iter().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        if best.1 > 6. && self.dash <= 0. && self.immune <= 0. {
            let escape = paths[1..]
                .iter()
                .min_by(|a, b| a.2.total_cmp(&b.2))
                .unwrap();
            return (escape.0, true);
        }
        (best.0, false)
    }
    fn tick(&mut self, dt: f32, mut dir: V, dash: bool, nova: bool, pick: Option<usize>) {
        if self.dead {
            return;
        }
        self.t += dt;
        self.immune -= dt;
        self.dash -= dt;
        self.shake = (self.shake - dt).max(0.);
        self.streak -= dt;
        if self.streak <= 0. {
            self.combo = 0;
        }
        for x in &mut self.effects {
            if x.kind != 0 {
                x.age += dt;
                if x.age > 0.54 {
                    x.kind = 0;
                }
            }
        }
        self.upgrade(dt, pick);
        if self.wave == 0 {
            self.wave();
        }
        if self.left == 0 && self.foes.iter().all(|f| f.hp <= 0.) {
            self.next_wave += dt;
            if self.next_wave >= 1.4 {
                self.wave();
            }
        }
        self.spawn -= dt;
        if self.spawn <= 0. && self.left > 0 {
            self.spawn();
        }
        let mut escape = false;
        if self.auto {
            (dir, escape) = self.pilot();
        }
        if dir.len() > 0.05 {
            self.hero = (self.hero + dir * (dt * SPEED / dir.len().max(1.))).bound();
        }
        let close = self
            .foes
            .iter()
            .filter(|f| f.hp > 0. && (f.p - self.hero).len() < 3.)
            .count();
        if self.dash <= 0. && (dash || escape) {
            let old = self.hero;
            let direction = if dir.len() > 0.1 {
                dir.unit()
            } else {
                V::dir(self.face)
            };
            self.hero = (old + direction * DASH_RANGE).bound();
            self.dash = 2.6;
            self.immune = DASH_IMMUNITY;
            self.fx(LINE, old, self.hero, ICE, 0.);
            self.blast(self.hero, 1.8, 19., GOLD);
            note("dash");
        }
        if self.charge >= 100. && (nova || self.auto && close >= 4) {
            self.charge = 0.;
            self.shake = 0.32;
            self.blast(self.hero, 10., 45. + self.level as f32 * 3., GOLD);
            for s in &mut self.shots {
                if s.kind == 2 {
                    s.ttl = 0.;
                }
            }
            note("nova");
        }
        self.enemies(dt);
        if self.life <= 0. {
            self.dead = true;
            return;
        }
        for k in 0..9 {
            self.cool[k] -= dt;
            if self.rank[k] > 0 && self.cool[k] <= 0. {
                if let Some(i) = self.nearest(self.hero, &[]) {
                    let d = self.foes[i].p - self.hero;
                    self.face = d.angle();
                    if d.len()
                        < match k {
                            1 => 2.55,
                            3 => 4.,
                            5 => 3.3,
                            _ => 15.,
                        }
                    {
                        self.skill(k, i);
                    }
                }
            }
        }
        self.missiles(dt);
        self.dead = self.life <= 0.;
    }
}
#[cfg(not(test))]
#[unsafe(no_mangle)]
pub extern "C" fn frame(dt: f32) {
    let i = input();
    let w = world();
    let mut keys = 0;
    for (n, c) in [
        key::SPACE,
        b'e' as u32,
        b'b' as u32,
        b'1' as u32,
        b'2' as u32,
        b'3' as u32,
    ]
    .into_iter()
    .enumerate()
    {
        if key(c) {
            keys |= 1 << n;
        }
    }
    let press = (keys & !w.held) | view::button(&i);
    w.held = keys;
    if w.dead {
        if press & 1 != 0 || i.tap != 0 {
            *w = fresh();
            w.held = keys;
        }
    } else {
        if press & 4 != 0 {
            w.auto = !w.auto;
            note(if w.auto { "pilot on" } else { "pilot off" });
        }
        let mut dir = V(
            (key(b'd' as u32) || key(key::RIGHT)) as u8 as f32
                - (key(b'a' as u32) || key(key::LEFT)) as u8 as f32,
            (key(b's' as u32) || key(key::DOWN)) as u8 as f32
                - (key(b'w' as u32) || key(key::UP)) as u8 as f32,
        );
        let pick = (0..3).find(|&j| press & (8 << j) != 0 || i.tap != 0 && view::over(&i, j));
        if i.down != 0 && !view::over_bar(&i) {
            dir = view::pointer(w, &i) - w.hero;
        }
        if dir.len() > 0.1 {
            if w.auto {
                note("steer");
            }
            w.auto = false;
        }
        let n = (dt.clamp(0., 0.1) * 60.).ceil().max(1.) as usize;
        for step in 0..n {
            w.tick(
                dt.clamp(0., 0.1) / n as f32,
                dir,
                step == 0 && press & 1 != 0,
                step == 0 && press & 2 != 0,
                pick.filter(|_| step == 0),
            );
        }
    }
    view::draw(w, &i);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pilot_holds_clear_ground_and_dodges_from_either_side() {
        for side in [-1., 1.] {
            let mut w = fresh();
            w.wave = 1;
            w.shoot(V(2.5 * side, 0.), V(-5.5 * side, 0.), 8., 2);
            let mut lateral: f32 = 0.;
            for _ in 0..60 {
                w.tick(1. / 60., V::default(), false, false, None);
                lateral = lateral.max(w.hero.1.abs());
            }
            assert!(lateral > SHOT_RADIUS && w.life == 100. && w.dash <= 0.);
        }
        let mut w = fresh();
        w.t = 12.;
        w.shoot(V(2., 0.), V(5.5, 0.), 8., 2);
        assert_eq!(w.pilot().0.len(), 0.);
    }

    #[test]
    fn pilot_escapes_a_corner_between_attacks() {
        let mut w = fresh();
        w.hero = V(LIMIT, LIMIT);
        w.foes[0] = Foe {
            p: w.hero - V(0.3, 0.),
            hp: 100.,
            ..Default::default()
        };
        let (dir, escape) = w.pilot();
        assert!(escape && dir.0 < 0. && dir.1 < 0.);
        w.dash = 1.;
        assert!(!w.pilot().1);
    }

    #[test]
    fn unattended_run() {
        let mut w = fresh();
        let mut boss = false;
        for _ in 0..60 * 180 {
            w.tick(1. / 60., V::default(), false, false, None);
            boss |= w.foes.iter().any(|f| f.hp > 0. && f.kind == 4);
            if w.dead {
                break;
            }
        }
        println!(
            "time {} wave {} kills {} hp {} ranks {:?}",
            w.t, w.wave, w.kills, w.life, w.rank
        );
        assert!(boss && !w.dead && w.wave >= 10 && w.kills >= 500);
    }
    #[test]
    fn pick_or_expire_exactly_once() {
        for pick in [None, Some(0), Some(1), Some(2)] {
            let mut w = fresh();
            w.xp = 8;
            w.upgrade(0., None);
            let k = w.choice[pick.unwrap_or(0)];
            let before = w.rank;
            w.upgrade(3., pick);
            w.upgrade(4., Some(2));
            assert_eq!(w.rank[k], before[k] + 1);
            assert_eq!(w.rank.iter().sum::<u8>(), 4);
            assert_eq!(w.offer, 0.);
        }
    }
    #[test]
    fn dash_and_nova() {
        let mut w = fresh();
        w.auto = false;
        w.charge = 100.;
        w.shoot(V(3.5, 0.), V::default(), 20., 2);
        w.tick(0.01, V(1., 0.), true, true, None);
        assert!(w.hero.0 > 3. && w.dash > 0. && w.immune > 0.);
        assert_eq!(w.life, 100.);
        assert!(w.shots.iter().all(|s| s.kind != 2 || s.ttl <= 0.));
        assert!(w.charge < 100.);
    }
    #[test]
    fn death_stops_combat_and_fresh_run_resets_progress() {
        let mut w = fresh();
        w.auto = false;
        w.life = 1.;
        w.kills = 22;
        w.wave = 2;
        w.foes[0] = Foe {
            hp: 10.,
            ..Default::default()
        };
        w.rank[7] = 5;
        w.tick(0.01, V::default(), false, false, None);
        assert!(w.dead);
        let t = w.t;
        w.tick(0.01, V(1., 0.), true, true, None);
        assert_eq!(w.t, t);
        let reset = fresh();
        assert_eq!((reset.kills, reset.wave, reset.rank[7]), (0, 0, 0));
    }
    #[test]
    fn each_skill_hits() {
        for k in 0..9 {
            let mut w = fresh();
            w.rank[k] = 1;
            w.life = 50.;
            w.foes[0] = Foe {
                hp: 100.,
                p: w.blade(0),
                ..Default::default()
            };
            w.skill(k, 0);
            for _ in 0..40 {
                w.missiles(1. / 60.);
            }
            assert!(w.foes[0].hp < 100., "{}", SKILLS[k].0);
            if k == 3 {
                assert!(w.foes[0].cold > 0.);
            }
            if k == 7 {
                assert!(w.life > 50.);
            }
        }
    }
}
