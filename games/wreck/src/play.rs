// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
use crate::{Smash, sim::Sim};
use bboxy450_wasm::{RawInput, guest::*};
use std::cell::RefCell;

const INFO:&[u8]=br#"{"title":"Wild Wreck","w":960,"h":600,"job":"Knock the village apart","watch":"Run with arrows, jump with Up and smash with Space. P plays automatically.","dismiss":"Close the game tab"}"#;
#[unsafe(link_section = "bboxy")]
#[used]
static META: [u8; INFO.len()] = *INFO.first_chunk::<{ INFO.len() }>().unwrap();

thread_local! {static GAME:RefCell<Game>=RefCell::new(Game::new());}
#[unsafe(no_mangle)]
pub extern "C" fn frame(dt: f32) {
    GAME.with(|g| g.borrow_mut().frame(input(), dt));
}

struct Game {
    sim: Sim,
    ticks: u32,
    time: f32,
    cam: f32,
    face: f32,
    auto: bool,
    held: u8,
    smash: Smash,
    jump: bool,
    shake: f32,
    chain: u32,
    ttl: u32,
    best: u32,
    sweep: f32,
}
impl Game {
    fn new() -> Self {
        Self {
            sim: Sim::new(),
            ticks: 0,
            time: 0.,
            cam: 10.,
            face: 1.,
            auto: false,
            held: 0,
            smash: Smash::default(),
            jump: false,
            shake: 0.,
            chain: 0,
            ttl: 0,
            best: 0,
            sweep: 1.,
        }
    }
    fn frame(&mut self, i: RawInput, dt: f32) {
        let touch = i.down != 0 || i.tap != 0;
        let toolbar = i.y < 58. && touch;
        let reset = key(b'r' as u32) || (toolbar && i.x > i.w - 90.);
        let pilot = key(b'p' as u32) || (toolbar && i.x <= i.w - 90. && i.x > i.w - 170.);
        let go = touch && !toolbar;
        let hit = key(key::SPACE) || go;
        let keys = reset as u8 | ((pilot as u8) << 1) | ((hit as u8) << 2);
        let edge = keys & !self.held;
        if edge & 1 != 0 {
            let best = self.best;
            *self = Self::new();
            self.best = best;
            log("wreck rebuilt");
        }
        if edge & 2 != 0 {
            self.auto = !self.auto;
            log(if self.auto {
                "wreck auto"
            } else {
                "wreck manual"
            });
        }
        if edge & 4 != 0 {
            log("wreck smash");
        }
        self.held = keys;
        let mut dir = (key(key::RIGHT) || key(b'd' as u32)) as u8 as f32
            - (key(key::LEFT) || key(b'a' as u32)) as u8 as f32;
        if go {
            dir = if i.x < i.w * 0.4 { -1. } else { 1. };
        }
        let jump = key(key::UP) || key(b'w' as u32) || (go && i.y < i.h * 0.52);
        if dir != 0. || jump || hit {
            self.auto = false;
        }
        self.smash.press(hit);
        self.jump |= jump;
        self.time = (self.time + dt.max(0.) * 60.).min(4.);
        while self.time >= 1. {
            self.time -= 1.;
            self.ticks += 1;
            if self.auto {
                if self.sim.x > 60. {
                    self.sweep = -1.;
                } else if self.sim.x < 3. {
                    self.sweep = 1.;
                }
                dir = self.sweep;
            }
            if dir != 0. {
                self.face = dir;
            }
            let before = self.sim.damage;
            self.sim.tick(
                dir,
                self.jump || self.auto && self.ticks % 85 < 9,
                self.smash.take() || hit || self.auto,
            );
            self.jump = jump;
            self.cam += (self.sim.x + self.face * 2.5 - self.cam) * 0.075;
            self.shake *= 0.88;
            self.ttl = self.ttl.saturating_sub(1);
            if self.ttl == 0 {
                self.chain = 0;
            }
            if self.sim.damage > before {
                self.chain += self.sim.damage - before;
                self.ttl = 90;
                self.best = self.best.max(self.chain);
                self.shake = (self.shake + 0.045).min(0.16);
                if before == 0 {
                    log("wreck collapse");
                }
            }
        }
        self.draw(&i);
    }

    fn draw(&self, i: &RawInput) {
        let span = (15.0 * i.h / i.w).clamp(14., 24.);
        let half = (span * i.w / i.h * 0.5).min(32.);
        let cx = self.cam.clamp(half, 64. - half);
        let t = self.ticks as f32;
        let cy = span * 0.31 + (self.sim.y - 5.).max(0.) * 0.65;
        camera(
            [
                cx + self.shake * (t * 2.3).sin(),
                0.,
                -cy + self.shake * t.cos(),
            ]
            .map(|v| v * 5.),
            0.,
            1.54,
            span * 5.,
            0.,
        );
        sky(0xffbc85);
        // Each layer slides at its own speed behind the physical playfield.
        for j in 0..18 {
            let u = j as f32 / 18.;
            slab(
                cx,
                cy + span * (0.5 - u),
                -6.,
                2. * half + 2.,
                span / 18. + 0.1,
                0.,
                mix(0x625999, 0xffad79, u * 1.45),
            );
        }
        for j in -10..=10 {
            let v = j as f32 * 0.1;
            slab(
                cx + half * 0.48,
                7.6 + v * 1.65,
                -5.5,
                3.3 * (1.01 - v * v).sqrt(),
                0.18,
                0.,
                0xffedaa,
            );
        }
        for k in 0..2 {
            for j in -15..45 {
                let x = j as f32 * 2.2 + cx * (0.78 - 0.29 * k as f32);
                if (x - cx).abs() > half + 3. {
                    continue;
                }
                let h = 1. + (j as f32 * 3.7).sin().abs() * 2. + (j as f32 * 0.87).cos() + 2.
                    - k as f32 * 2.;
                let col = [0xb26477, 0x694568][k];
                slab(x, h * 0.5, -4. + k as f32, 2.4, h + 1., 0., col);
                slab(x, h + 0.6, -3.8 + k as f32, 1.6, 0.5, 0., col);
            }
        }
        slab(cx, -7., 0., half * 2. + 3., 13.8, 0., 0x34253e);
        for j in -2..67 {
            let x = j as f32;
            if (x - cx).abs() > half + 2. {
                continue;
            }
            slab(
                x,
                -0.25,
                0.1,
                1.01,
                0.53,
                0.,
                [0xcd6841, 0xcd6841, 0xda784e][(j + 3) as usize % 3],
            );
            slab(x, -0.07, 0.2, 1.01, 0.15, 0., 0xffce72);
            slab(
                x,
                -0.65 - (x * 7.).sin().abs(),
                0.2,
                0.45,
                0.16,
                0.,
                0x603349,
            );
        }
        let parts = self.sim.parts();
        for (n, p) in parts.iter().enumerate() {
            if (p.x - cx).abs() > half + p.w + p.h {
                continue;
            }
            let (x, y, w, h, a) = (p.x, p.y, p.w, p.h, p.angle);
            let c = match p.kind {
                0 => [0xe05235, 0xff8049, 0xca402b, 0xf36a38][n % 4],
                1 => 0xbf733d,
                2 => 0x247486,
                3 => 0x9391a3,
                4 => 0x89edec,
                5 => 0xf92f56,
                6 => 0xffce29,
                _ => INK,
            };
            let z = match p.kind {
                6 => 2.,
                5 => 1.5,
                7 => 1.,
                _ => 0.,
            };
            let (s, b) = a.sin_cos();
            let detail = |dx: f32, dy: f32, dz: f32, width, height, col| {
                slab(
                    x + dx * b - dy * s,
                    y + dx * s + dy * b,
                    z + dz,
                    width,
                    height,
                    a,
                    col,
                )
            };
            detail(0., 0., 0., w, h, INK);
            detail(0., 0., 0.14, w * 0.94, h * 0.88, c);
            detail(
                0.,
                h * 0.33,
                0.27,
                w * 0.87,
                h * 0.10,
                mix(c, 0xffefd2, 0.43),
            );
            match p.kind {
                1 => {
                    for f in [-0.36, 0.36] {
                        detail(w * f, 0., 0.28, 0.085, 0.085, INK);
                    }
                }
                5 => detail(0., -h * 0.17, 0.28, w * 0.96, 0.13, 0xffdf55),
                6 => {
                    detail(0., h * 0.16, 0.28, w * 1.25, h * 0.14, 0xff9b16);
                    detail(self.face * w * 0.12, -0.1, 0.28, w * 0.65, h * 0.32, INK);
                    for f in [-0.14, 0.14] {
                        detail(
                            (self.face * 0.16 + f) * w,
                            -0.09,
                            0.41,
                            0.078,
                            0.12,
                            0xfaffff,
                        );
                    }
                }
                _ => {}
            }
        }
        if let Some(age) = self.sim.shockwave() {
            for j in 0..18 {
                let a = j as f32 * std::f32::consts::TAU / 18.;
                let r = 0.8 + age * (1.6 + (j % 3) as f32 * 0.24);
                let y = self.sim.y + r * a.sin();
                if y > 0. {
                    slab(
                        self.sim.x + r * a.cos(),
                        y,
                        2.6,
                        0.44 * (1. - age),
                        0.085,
                        a,
                        0xffec91,
                    );
                }
            }
        }
        let bar = |x, y, w, label: &str, c| {
            rect(x, y, w, 36., INK, 0.95);
            text(x + 9., y + 10., label, 1.55, c);
        };
        bar(
            10.,
            10.,
            138.,
            &format!("WRECK {:03}", self.sim.damage),
            0xffdc66,
        );
        bar(
            i.w - 163.,
            10.,
            68.,
            if self.auto { "STOP" } else { "AUTO" },
            WHITE,
        );
        bar(i.w - 90., 10., 80., "REBUILD", WHITE);
        if i.w > 530. {
            bar(152., 10., 120., &format!("BEST x{}", self.best), 0x7cebe3);
        }
        if self.chain > 1 {
            let x = i.w * 0.5 - 66.;
            bar(x, 56., 132., &format!("CHAIN x{}", self.chain), 0xffdc66);
            rect(x, 90., 132. * self.ttl as f32 / 90., 3., 0xff6540, 1.);
        }
        let hint = if i.w > 700. {
            "ARROWS RUN + JUMP    SPACE SMASH    P AUTO    R REBUILD"
        } else {
            "HOLD TO RUN + SMASH / TAP HIGH TO JUMP"
        };
        let size = (i.w / (6. * hint.len() as f32 + 14.)).min(1.9);
        text(12., i.h - 30., hint, size, WHITE);
    }
}
const INK: u32 = 0x241b36;
const WHITE: u32 = 0xfff1d7;
fn slab(x: f32, y: f32, z: f32, w: f32, h: f32, a: f32, c: u32) {
    box_yaw([5. * x, 5. * z, -5. * y], [5. * w, 0.6, 5. * h], c, 0.12, a);
}
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let channel = |s: u32| {
        (((a >> s) & 255) as f32 * (1. - t.min(1.)) + ((b >> s) & 255) as f32 * t.min(1.)) as u32
    };
    channel(16) << 16 | channel(8) << 8 | channel(0)
}
