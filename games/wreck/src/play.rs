// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
use crate::{Cast, aim, bay, mage, magic::*, meadow, sim::*, sparks};
use bboxy450_wasm::{RawInput, guest::*};
use std::cell::RefCell;

const INFO:&[u8]=br#"{"title":"Wild Wreck","w":960,"h":600,"job":"Dismantle the city","watch":"Move with arrows. Hold and release pointer or Space to cast. B next district. 1-7 select spells. G changes glue, P plays automatically.","dismiss":"Close the game tab"}"#;
#[unsafe(link_section = "bboxy")]
#[used]
static META: [u8; INFO.len()] = *INFO.first_chunk::<{ INFO.len() }>().unwrap();

thread_local! {static GAME:RefCell<Game>=RefCell::new(Game::new());}
#[unsafe(no_mangle)]
pub extern "C" fn frame(dt: f32) {
    GAME.with(|g| g.borrow_mut().frame(input(), dt));
}

const YAW: f32 = 0.75;
const PITCH: f32 = 0.65;
struct Game {
    w: World,
    t: f32,
    lag: f32,
    held: u8,
    auto: bool,
    idle: f32,
    shot: usize,
    next: f32,
    cast: Cast,
    charge: f32,
    aim: V,
    cam: V,
    turn: f32,
    zoom: f32,
    walking: bool,
    glue: usize,
}
impl Game {
    fn new() -> Self {
        Self {
            w: World::city(),
            t: 0.,
            lag: 0.,
            held: 0,
            auto: false,
            idle: 0.,
            shot: 0,
            next: 0.,
            cast: Cast::default(),
            charge: 0.,
            aim: CASTLE,
            cam: [-23., 3., -23.],
            turn: YAW,
            zoom: 1.,
            walking: false,
            glue: 1,
        }
    }
    fn frame(&mut self, i: RawInput, dt: f32) {
        let dt = dt.clamp(0., 0.1);
        let aspect = i.w / i.h;
        self.zoom =
            (self.zoom + dt * ((key(120) as u8 as f32) - (key(122) as u8 as f32))).clamp(0.52, 1.3);
        let span = (26. / aspect).clamp(33., 43.) * self.zoom;
        let tap = i.tap != 0 || i.down != 0;
        let button = |right: f32, width: f32| {
            tap && i.y < 48. && i.x > i.w - right - width && i.x <= i.w - right
        };
        let reset = key(b'r' as u32) || button(0., 64.);
        let bot = key(b'p' as u32) || button(64., 58.);
        let bond = key(b'g' as u32) || button(122., 92.);
        let pad = tap && i.y < i.h - 41. && i.x < 104. && i.y > i.h - 143.;
        let mend = key(109) || (tap && i.x < 108. && i.y < 46. && self.w.loose > 0);
        let spell_width = (i.w / 7.).min(89.);
        let left = (i.w - 7. * spell_width) * 0.5;
        let bar = tap && i.y > i.h - 41. && i.x >= left && i.x < left + 7. * spell_width;
        let selection = if bar {
            Some(((i.x - left) / spell_width).floor().min(6.) as u8)
        } else {
            (0..7u8).find(|&j| key(49 + j as u32))
        };
        let travel = key(98) || (tap && i.x < 165. && i.y >= 48. && i.y < 82.);
        let pointer = tap && !travel && !bar && !mend && !pad && !reset && !bot && !bond;
        let fire = key(key::SPACE) || pointer;
        let keys = reset as u8
            | ((bot as u8) << 1)
            | ((bond as u8) << 2)
            | ((fire as u8) << 3)
            | ((mend as u8) << 4)
            | ((travel as u8) << 5);
        let edge = keys & !self.held;
        if edge & 1 != 0 {
            *self = Self::new();
            log("wreck rebuilt");
        }
        if edge & 32 != 0 {
            let [x, _, z] = self.w.hero;
            let (name, p) = bay::STOPS[(bay::district(x, z) + 1) % bay::STOPS.len()];
            self.w.hero = p;
            self.w.velocity = [0.; 3];
            self.w.recoil = [0.; 3];
            self.cam = [p[0], 3., p[2]];
            for (j, n) in self.w.runners.iter_mut().enumerate() {
                let a = j as f32 * 1.257;
                n.pos = [p[0] + a.cos() * 1.6, 0., p[2] + a.sin() * 1.6];
                n.kick = [0.; 3];
            }
            log(name);
        }
        if edge & 16 != 0 {
            self.auto = false;
            log(if self.w.mend() {
                "wreck bonded"
            } else {
                "wreck no repair"
            });
        }
        if edge & 2 != 0 {
            self.auto = !self.auto;
            self.next = self.t;
            log(if self.auto {
                "wreck auto"
            } else {
                "wreck manual"
            });
        }
        if edge & 4 != 0 {
            self.glue = (self.glue + 1) % 3;
            self.w.glue = [0.55, 1., 2.4][self.glue];
            log("wreck glue");
        }
        let axis = |a: bool, b: bool| a as u8 as f32 - b as u8 as f32;
        let mut dx = axis(key(key::RIGHT) || key(100), key(key::LEFT) || key(97));
        let mut dz = axis(key(key::DOWN) || key(115), key(key::UP) || key(119));
        if pad {
            dx = (i.x - 52.) / 36.;
            dz = (i.y - i.h + 91.) / 36.;
        }
        let len = dx.hypot(dz).max(1.);
        self.turn += axis(key(101), key(113)) * dt * 1.8;
        let (s, c) = self.turn.sin_cos();
        let mut dir = [(dx * c + dz * s) / len, 0., (dz * c - dx * s) / len];
        if let Some(el) = selection {
            if self.w.spell != el {
                self.w.spell = el;
                log(ELEMENTS[el as usize].0);
            }
        }
        let active = travel
            || dx != 0.
            || dz != 0.
            || fire
            || bond
            || reset
            || mend
            || selection.is_some()
            || [101, 113, 120, 122].iter().any(|&k| key(k));
        if active || bot {
            self.idle = 0.;
        } else {
            self.idle += dt;
        }
        if active && self.auto {
            self.auto = false;
            log("wreck manual");
        }
        if !self.auto && self.idle >= 5. {
            self.auto = true;
            self.next = self.t;
            log("wreck idle auto");
        }
        if self.auto {
            let a = self.t * 0.65;
            dir = [a.cos() * 0.7, 0., a.sin() * 0.7];
        }
        if pointer {
            self.aim = aim::pick(
                aim::ray(
                    self.cam,
                    self.turn,
                    PITCH,
                    span,
                    aspect,
                    [i.x / i.w, i.y / i.h],
                ),
                |p| self.w.solid(p),
            );
        } else if fire {
            self.aim = self.w.target(self.shot);
        }
        if fire {
            self.charge = (self.charge + dt * 1.15).min(1.);
        }
        if !fire && self.held & 8 != 0 && edge & 1 == 0 {
            self.cast.press(true);
            log("wreck cast");
        }
        self.held = keys;
        self.lag = (self.lag + dt).min(DT * 5.);
        while self.lag >= DT {
            self.lag -= DT;
            self.t += DT;
            if self.cast.take() {
                self.w.cast(self.aim, self.charge);
                self.shot += 1;
                self.charge = 0.;
            }
            if self.auto && self.t >= self.next {
                let auto_spell =
                    [OIL, FIRE, WATER, STORM, AIR, EARTH, WATER, FROST, FIRE][self.shot % 9];
                self.w
                    .launch(self.w.target(self.shot / 2), 0.92, auto_spell, false);
                self.shot += 1;
                self.next = self.t + 1.2;
            }
            let before = self.w.loose;
            let start = self.w.hero;
            let breaks = self.w.player_breaks;
            let crumbles = self.w.crumbles;
            let rails = self.w.rails.len();
            self.w.step(dir);
            if self.w.rails.len() > rails {
                log("wreck rail");
            }
            if self.w.crumbles > crumbles {
                log("wreck landing fracture");
            }
            if self.w.player_breaks != breaks {
                log("wreck player fracture");
            }
            if self.w.tick == 210
                && self.w.runners.len() == 5
                && self.w.runners.iter().all(|r| r.fired > 0)
            {
                log("wreck five casters");
            }

            if before != self.w.loose {
                log("wreck collapse");
            }
            self.walking = self.w.hero != start;
            for j in [0, 2] {
                self.cam[j] += (self.w.hero[j] - self.cam[j]) * 0.085;
            }
        }
        self.draw(&i, span);
    }
    fn draw(&self, i: &RawInput, span: f32) {
        let w = &self.w;
        let [x, _, z] = w.hero;
        camera(self.cam, self.turn, PITCH, span, 0.);
        sky(0x112439);
        look(&bboxy450_wasm::Look {
            lines: 680.,
            blur: 0.14,
            focus: 5.,
            bloom: 0.49,
            exposure: 1.1,
            vignette: 0.56,
            sky_rgb: 0xb2cbff as f32,
            ground_rgb: 0x514872 as f32,
            hemi: 0.84,
            sun_rgb: 0xffedb8 as f32,
            sun: 1.03,
            sun_dir: [-0.52, 0.8, 0.43],
            shadow: 21.,
            ..Default::default()
        });
        let range = span * 0.5 * (i.w / i.h).hypot(1. / PITCH.sin()) + 2.;
        meadow::draw(self.cam[0], self.cam[2], range, |p, size, col| {
            box3(p, size, col, -1.)
        });
        let brick = |id: usize, p: V, a: f32| {
            let (m, col) = w.paint[id];
            box_yaw(p, [0.199; 3], col, if m == 6 { 3. } else { 0. }, a);
        };
        let (sn, cs) = self.turn.sin_cos();
        for lot in &w.bay.lots {
            if lot.active {
                continue;
            }
            let [a, _, b] = lot.center;
            let across = (a - x) * cs - (b - z) * sn;
            let depth = (a - x) * sn + (b - z) * cs;
            if across.abs() > span * 0.5 * i.w / i.h + 5. || depth.abs() > span + 6. {
                continue;
            }
            for &(q, size, col, m) in &w.bay.plans[lot.plan].boxes {
                if depth > 1.8 && across.abs() < 2. && q[1] > 0.6 && q[1] > depth * 0.76 - 1. {
                    continue;
                }
                box3(
                    [a + q[0], q[1], b + q[2]],
                    size,
                    col,
                    if m == 6 { 1.2 } else { 0. },
                );
            }
        }
        let mut id = 0;
        while id < w.pos.len() {
            let p = w.pos[id];
            let dx = p[0] - x;
            let dz = p[2] - z;
            let across = dx * cs - dz * sn;
            let depth = dx * sn + dz * cs;
            let mut end = id + 1;
            if w.fixed[id]
                && across.abs() < span * 0.5 * i.w / i.h + 0.5
                && depth > -span
                && depth < span + 18.
            {
                while end < w.pos.len()
                    && w.fixed[end]
                    && w.paint[end] == w.paint[id]
                    && w.pos[end][0] == p[0]
                    && w.pos[end][2] == p[2]
                    && (w.pos[end][1] - w.pos[end - 1][1] - CELL).abs() < 0.001
                {
                    end += 1;
                }
                let h = CELL * (end - id) as f32;
                if !(depth > 1.8 && across.abs() < 1.7 && p[1] > 0.6 && p[1] + h > depth - 1.) {
                    let (m, col) = w.paint[id];
                    box3(
                        [p[0], p[1] + (h - CELL) * 0.5, p[2]],
                        [0.199, h - 0.001, 0.199],
                        col,
                        if m == 6 { 1.7 } else { 0. },
                    );
                }
            }
            id = end;
        }
        for chunk in &w.chunks {
            for &id in &chunk.cells {
                brick(id, chunk.point(w.pos[id]), chunk.yaw());
            }
        }
        let lean = if self.walking {
            w.stride.sin() * 0.12
        } else {
            (self.t * 2.).sin() * 0.04
        };
        mage::draw(
            w.hero,
            w.yaw,
            w.stride,
            lean,
            self.charge,
            |p, size, col, g, a| {
                let enlarged = std::array::from_fn(|k| w.hero[k] + (p[k] - w.hero[k]) * 1.18);
                box_yaw(enlarged, size.map(|v| v * 1.18), col, g, a);
            },
        );
        light([x, 1.7, z], 0x80ffe7, 13., 4.5, 2.);
        for j in 0..16 {
            let a = j as f32 * 0.3927;
            box_yaw(
                [x + 0.81 * a.cos(), 0.045, z + 0.81 * a.sin()],
                [0.06, 0.035, 0.24],
                0x61ffd3,
                2.,
                -a,
            );
        }
        for (id, n) in w.runners.iter().enumerate() {
            let tint = [0xff5261, 0xffac38, 0xbb7bff, 0x61c5ff, 0xb8fa55][id];
            mage::rival(id, n.pos, n.yaw, n.stride, box_yaw);
            for j in 0..10 {
                let a = j as f32 * 0.628;
                box_yaw(
                    [n.pos[0] + 0.48 * a.cos(), 0.04, n.pos[2] + 0.48 * a.sin()],
                    [0.08, 0.05, 0.24],
                    tint,
                    1.8,
                    -a,
                );
            }
        }
        for wave in &w.waves {
            for j in 0..48 {
                let a = j as f32 * 0.1309;
                let r = wave.age * 24.;
                box_yaw(
                    [wave.p[0] + a.cos() * r, 0.18, wave.p[2] + a.sin() * r],
                    [0.085, 0.13, r * 0.10],
                    wave.color,
                    2.5,
                    -a,
                );
            }
        }
        for m in &w.marks {
            for j in 0..8 {
                let a = self.t + j as f32 * 0.785;
                box3(
                    [
                        m.pos[0] + a.cos() * 0.6,
                        m.pos[1] + 0.1,
                        m.pos[2] + a.sin() * 0.6,
                    ],
                    [0.1; 3],
                    color(m.el),
                    2.,
                );
            }
        }
        for &(a, b, t) in &w.rails {
            for j in 0..220 {
                let u = j as f32 / 220.;
                let p = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u);
                box3(p, [0.09 + t * 0.38; 3], 0x68eaff, 12. * t);
            }
        }
        for &(a, b, _) in &w.arcs {
            for k in 0..42 {
                let q = k as f32 / 42.;
                let mut p = std::array::from_fn(|i| a[i] * (1. - q) + b[i] * q);
                p[1] += 0.18 * (q * 77.).sin();
                box3(p, [0.15; 3], 0xbd8aff, 5.);
            }
        }
        for o in &w.orbs {
            if o.el == AIR {
                let a = (o.target[0] - o.start[0]).atan2(o.target[2] - o.start[2]);
                for j in -12..=12 {
                    let k = j as f32 / 12.;
                    let d = k * o.radius * 0.7;
                    box_yaw(
                        [
                            o.pos[0] + a.cos() * d - a.sin() * k * k,
                            o.pos[1],
                            o.pos[2] - a.sin() * d - a.cos() * k * k,
                        ],
                        [0.19, 0.15, 0.22],
                        color(AIR),
                        2.,
                        a,
                    );
                }
                continue;
            }
            box3(o.pos, [0.25; 3], 0xffec83, 8.);
            box_yaw(o.pos, [0.36; 3], color(o.el), 4., self.t * 15.);
            light(o.pos, color(o.el), 20., 5., 2.);
        }
        for &(p, r, age, _, el, _) in &w.blasts {
            if el == AIR {
                sparks::gust(p, r, age, box_yaw);
            } else if el == FIRE || el == EARTH {
                sparks::burst(p, r, age, box_yaw);
            } else {
                sparks::burst(p, r, age, |p, size, col, g, a| {
                    box_yaw(p, size, if g > 0. { color(el) } else { col }, g, a)
                });
            }
            if age < 0.5 {
                light(p, color(el), 65. * (1. - age * 2.), r * 2., 2.);
            }
        }
        // Light follows the surviving window voxels, so destroying a room darkens it.
        let mut lit = Vec::<V>::new();
        for &(a, b, _) in &crate::city::BLOCKS {
            let (a, b) = (a as f32, b as f32);
            if (a - x).hypot(b - z) < 12. && w.solid([a + 1.4, 0.5, b + 1.4]) {
                light([a + 1.9, 1.7, b + 1.9], 0xffbb67, 18., 5., 2.);
            }
        }
        if w.solid([-1., 0.3, -6.]) || w.solid([1., 0.3, -6.]) {
            light([0., 1.6, -5.2], 0xffae38, 29., 5., 2.);
        }

        for (id, &(m, _)) in w.paint.iter().enumerate() {
            if m != 6 || !w.fixed[id] || (w.pos[id][0] - x).hypot(w.pos[id][2] - z) > 14. {
                continue;
            }
            let [a, b, c] = w.pos[id];
            if lit.iter().any(|q| (q[0] - a).hypot(q[2] - c) < 3.) {
                continue;
            }
            lit.push([a, b, c]);
            light(
                [a, b.min(2.) + 0.2, c + 0.65],
                if a > 6. && c < 1. { 0x32ffc6 } else { 0xffb546 },
                22.,
                5.5,
                2.,
            );
            if lit.len() == 11 {
                break;
            }
        }
        for j in 0..94 {
            let k = j as f32;
            let a = (k * 12.67).sin() * 16. + (self.t * 0.38 + k).sin();
            let b = (k * 37.37).cos() * 15.;
            let flick = (self.t * 2. + k * 3.).sin();
            box3(
                [a, 1. + 0.6 * flick, b],
                [0.038; 3],
                0xffef8b,
                2. + 1.8 * flick,
            );
        }
        if self.charge > 0. {
            let r = self.radius();
            if w.spell == WATER {
                let a = [x, 1.35, z];
                let b = rail_end(a, self.aim, 1.6 + 2.2 * self.charge);
                for j in 0..80 {
                    let t = j as f32 / 80.;
                    box3(
                        std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t),
                        [0.09; 3],
                        color(WATER),
                        3.,
                    );
                }
            }
            for j in 0..48 {
                let (s, c) = (j as f32 * std::f32::consts::TAU / 48.).sin_cos();
                box3(
                    [self.aim[0] + s * r, self.aim[1] + 0.08, self.aim[2] + c * r],
                    [0.063; 3],
                    0xffbc49,
                    3.,
                );
            }
        }
        self.hud(i);
    }
    fn radius(&self) -> f32 {
        (1.6 + 2.2 * self.charge)
            * match self.w.spell {
                WATER => 0.26,
                AIR => 2.,
                EARTH => 0.85,
                _ => 1.,
            }
    }
    fn hud(&self, i: &RawInput) {
        let label = |x, y, width, s: &str, col| {
            rect(x, y, width, 26., 0x081b26, 0.77);
            text(x + 7., y + 7., s, 1.5, col);
        };
        label(
            7.,
            10.,
            (i.w - 222.).clamp(90., 132.),
            &format!("MEND {}", self.w.loose),
            0xffdfa1,
        );
        label(
            i.w - 211.,
            10.,
            88.,
            ["G  0.55x", "G  1.0x", "G  2.4x"][self.glue],
            0x8bf3e9,
        );
        label(
            i.w - 119.,
            10.,
            51.,
            if self.auto { "STOP" } else { "AUTO" },
            0xffdfa1,
        );
        let [x, _, z] = self.w.hero;
        label(
            8.,
            50.,
            154.,
            &format!("B  {}  >", bay::STOPS[bay::district(x, z)].0),
            0x94eddd,
        );
        label(i.w - 64., 10., 58., "RESET", 0xffffff);
        if self.charge > 0. {
            label(
                i.w * 0.5 - 79.,
                i.h - 70.,
                158.,
                &if self.w.spell == WATER {
                    format!("RAIL {:.0} M", 12. + self.radius() * 5. / 0.26)
                } else {
                    format!("RADIUS {:.1} M", self.radius())
                },
                0xffca63,
            );
        } else if let Some(&(_, r, _, broken, _, name)) = self.w.blasts.last() {
            label(
                i.w * 0.5 - 133.,
                i.h - 70.,
                266.,
                &format!("{}  {r:.1} M  {broken} BONDS", name),
                0xffca63,
            );
        }
        if self.charge == 0. && self.w.blasts.is_empty() && i.w > 700. {
            label(
                i.w * 0.5 - 169.,
                i.h - 70.,
                338.,
                hint(self.w.spell),
                0xffdfa1,
            );
        }
        let width = (i.w / 7.).min(89.);
        for (j, &(name, tint)) in ELEMENTS.iter().enumerate() {
            let x = (i.w - width * 7.) * 0.5 + width * j as f32;
            let on = self.w.spell == j as u8;
            rect(
                x,
                i.h - 37.,
                width - 2.,
                32.,
                if on { tint } else { 0x081b26 },
                0.94,
            );
            let s = if width > 78. {
                format!("{} {name}", j + 1)
            } else {
                name.to_string()
            };
            text(
                x + 5.,
                i.h - 27.,
                &s,
                (width / 49.).min(1.45),
                if on { 0x141b28 } else { tint },
            );
        }
        if i.w > 810. {
            label(
                i.w * 0.5 - 202.,
                10.,
                404.,
                "WASD MOVE   HOLD TO CAST   QE TURN   ZX ZOOM",
                0xfff2cd,
            );
        } else {
            for (x, y) in [(52., 0.), (23., 0.), (81., 0.), (52., 29.), (52., -29.)] {
                rect(x - 11., i.h - 102. + y, 22., 22., 0xd6ffeb, 0.36);
            }
        }
    }
}
