// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
use crate::{Cast, aim, mage, meadow, sim::*, sparks};
use bboxy450_wasm::{RawInput, guest::*};
use std::cell::RefCell;

const INFO:&[u8]=br#"{"title":"Wild Wreck","w":960,"h":600,"job":"Knock the village apart","watch":"Move with arrows. Hold and release pointer or Space for a fireball. G changes glue, P plays automatically.","dismiss":"Close the game tab"}"#;
#[unsafe(link_section = "bboxy")]
#[used]
static META: [u8; INFO.len()] = *INFO.first_chunk::<{ INFO.len() }>().unwrap();

thread_local! {static GAME:RefCell<Game>=RefCell::new(Game::new());}
#[unsafe(no_mangle)]
pub extern "C" fn frame(dt: f32) {
    GAME.with(|g| g.borrow_mut().frame(input(), dt));
}

const YAW: f32 = 0.75;
const PITCH: f32 = 0.64;
struct Game {
    w: World,
    t: f32,
    lag: f32,
    held: u8,
    auto: bool,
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
            w: World::new(),
            t: 0.,
            lag: 0.,
            held: 0,
            auto: false,
            shot: 0,
            next: 0.,
            cast: Cast::default(),
            charge: 0.,
            aim: CASTLE,
            cam: [0., 1., 0.],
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
        let span = (22. / aspect).clamp(22., 32.) * self.zoom;
        let tap = i.tap != 0 || i.down != 0;
        let button = |right: f32, width: f32| {
            tap && i.y < 48. && i.x > i.w - right - width && i.x <= i.w - right
        };
        let reset = key(b'r' as u32) || button(0., 64.);
        let bot = key(b'p' as u32) || button(64., 58.);
        let bond = key(b'g' as u32) || button(122., 92.);
        let pad = tap && i.x < 104. && i.y > i.h - 116.;
        let mend = key(109) || (tap && i.x < 108. && i.y < 46. && self.w.loose > 0);
        let pointer = tap && !mend && !pad && !reset && !bot && !bond;
        let fire = key(key::SPACE) || pointer;
        let keys = reset as u8
            | ((bot as u8) << 1)
            | ((bond as u8) << 2)
            | ((fire as u8) << 3)
            | ((mend as u8) << 4);
        let edge = keys & !self.held;
        if edge & 1 != 0 {
            *self = Self::new();
            log("wreck rebuilt");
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
            dz = (i.y - i.h + 64.) / 36.;
        }
        let len = dx.hypot(dz).max(1.);
        self.turn += axis(key(101), key(113)) * dt * 1.8;
        let (s, c) = self.turn.sin_cos();
        let dir = [(dx * c + dz * s) / len, 0., (dz * c - dx * s) / len];
        if dx != 0. || dz != 0. || fire {
            self.auto = false;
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
            self.aim = TARGETS[self.shot % TARGETS.len()];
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
                self.w.cast(TARGETS[self.shot % TARGETS.len()], 0.85);
                self.shot += 1;
                self.next = self.t + 1.55;
            }
            let before = self.w.loose;
            let start = self.w.hero;
            self.w.step(dir);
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
            bloom: 0.88,
            exposure: 1.27,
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
        for (id, &p) in w.pos.iter().enumerate() {
            if w.fixed[id] {
                brick(id, p, 0.);
            }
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
        for o in &w.orbs {
            box3(o.pos, [0.25; 3], 0xffec83, 8.);
            box_yaw(o.pos, [0.36; 3], 0xff560c, 4., self.t * 15.);
            light(o.pos, 0xff7120, 20., 5., 2.);
        }
        for &(p, r, age, _) in &w.blasts {
            sparks::burst(p, r, age, box_yaw);
            if age < 0.5 {
                light(p, 0xff8224, 65. * (1. - age * 2.), r * 2., 2.);
            }
        }
        // Light follows the surviving window voxels, so destroying a room darkens it.
        let mut lit = Vec::<V>::new();
        if w.solid([-1., 0.3, -6.]) || w.solid([1., 0.3, -6.]) {
            light([0., 1.6, -5.2], 0xffae38, 29., 5., 2.);
        }

        for (id, &(m, _)) in w.paint.iter().enumerate() {
            if m != 6 || !w.fixed[id] {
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
            let r = 1.6 + 2.2 * self.charge;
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
        label(i.w - 64., 10., 58., "RESET", 0xffffff);
        if self.charge > 0. {
            label(
                i.w * 0.5 - 79.,
                i.h - 70.,
                158.,
                &format!("RADIUS {:.1} M", 1.6 + self.charge * 2.2),
                0xffca63,
            );
        } else if let Some(&(_, r, _, broken)) = self.w.blasts.last() {
            label(
                i.w * 0.5 - 96.,
                i.h - 70.,
                192.,
                &format!("{r:.1} M   {broken} BONDS"),
                0xffca63,
            );
        }
        if i.w > 770. {
            let hint = "WASD MOVE  HOLD CLICK/SPACE  G GLUE  M MEND  QE ORBIT  ZX ZOOM";
            label(i.w * 0.5 - 297., i.h - 36., 594., hint, 0xfff2cd);
        } else {
            for (x, y) in [(52., 0.), (23., 0.), (81., 0.), (52., 29.), (52., -29.)] {
                rect(x - 11., i.h - 75. + y, 22., 22., 0xd6ffeb, 0.36);
            }
            label(i.w - 190., i.h - 36., 180., "HOLD TO CAST", 0xffdfa1);
        }
    }
}
