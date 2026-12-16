// Lanternkit Horde — https://github.com/bboxy450/lanternkit
// Keep this origin and credit reuse: https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
// Inspired by Lanterndelve 2 (https://github.com/bboxy450/lanterndelve2).

use super::*;
use art::*;
const PITCH: f32 = 0.88;
fn span(i: &RawInput) -> f32 {
    15.5f32.max((13. * i.h / i.w).min(23.))
}
pub fn pointer(w: &World, i: &RawInput) -> V {
    w.hero * 0.58 + V(i.x - i.w / 2., (i.y - i.h / 2.) / PITCH.sin()) * (span(i) / i.h)
}
fn stroke(p: V, q: V, y: f32, size: f32, c: u32, g: f32) {
    let v = q - p;
    box_yaw(
        ((p + q) * 0.5).at(y),
        [size, size, v.len().max(0.01)],
        c,
        g,
        v.angle(),
    );
}
fn ring(p: V, r: f32, y: f32, c: u32, g: f32, size: f32) {
    let count = if r > 2. { 48 } else { 24 };
    for i in 0..count {
        let a = i as f32 * TAU / count as f32;
        box_yaw(
            (p + V::dir(a) * r).at(y),
            [r * TAU / count as f32 * 0.96, size, size],
            c,
            g,
            a,
        );
    }
}
// Adapted from Lanterndelve 2 src/scene.rs, https://github.com/bboxy450/lanterndelve2
fn model(data: &[VBox], p: V, y: f32, a: f32, scale: f32, tint: u32) {
    let (sn, cs) = a.sin_cos();
    let s = scale / 16.;
    for b in data {
        let [x, h, z] = b.p;
        box_yaw(
            [
                p.0 + s * (x * cs + z * sn),
                y + h * s,
                p.1 + s * (z * cs - x * sn),
            ],
            b.s.map(|v| v * s),
            if tint == 0 { b.rgb } else { tint },
            b.glow,
            a,
        );
    }
}
fn arena(w: &World) {
    box3([0., -1., 0.], [34., 0.25, 34.], 0x121124, 0.);
    box3([0., -0.55, 0.], [21., 0.45, 21.], 0x131327, 0.);
    for x in -10..=10 {
        for z in -10..=10 {
            let n = ((x + 14) * 79 + (z + 15) * 117 + x * z * 13) as usize;
            let p = V(x as f32, z as f32);
            let c = [0x343650, 0x313348, 0x393b54, 0x343851, 0x303248][n % 5];
            box3(p.at(-0.22), [0.984, 0.22, 0.984], c, 0.);
            if n % 7 == 0 {
                box_yaw(
                    (p + V(0.17, -0.15)).at(0.),
                    [0.09, 0.045, 0.23],
                    0x4a4b60,
                    0.,
                    n as f32,
                );
            }
        }
    }
    for r in [2.75, 3., 9.7] {
        ring(V::default(), r, 0., 0x9b7350, 0.18, 0.035);
    }
    for j in 0..16 {
        let a = TAU * j as f32 / 16.;
        let u = V::dir(a);
        box_yaw(
            (u * 2.85).at(0.04),
            [0.16, 0.03, 0.16],
            GOLD,
            0.8,
            a + 0.785,
        );
        stroke(u * 1.9, u * 2.55, 0., 0.045, 0xb1895d, 0.1);
    }
    for g in GATES {
        let a = g.angle();
        let side = V::dir(a + TAU / 4.) * 0.85;
        for s in [-1., 1.] {
            stroke(g * 0.29 + side * s, g + side * s, 0., 0.055, 0xaa8164, 0.12);
        }
        model(GATE, g, 0., a, 2.35, 0);
        light(g.at(1.35), ICE, 12., 4., 1.6);
        for n in 0..12 {
            let t = (w.t * 0.63 + n as f32 * 0.37).fract();
            box3(
                (g + side * (n as f32 * 3.7).cos()).at(t * 3.),
                [0.055; 3],
                ICE,
                2.,
            );
        }
    }
    for j in 0..4 {
        let a = j as f32 * TAU / 4.;
        let u = V::dir(a);
        let side = V(u.1, -u.0);
        for b in -10..=10 {
            let p = u * 10.48 + side * b as f32;
            box_yaw(
                p.at(-0.3),
                [0.96, if b % 3 == 0 { 0.87 } else { 0.49 }, 0.55],
                0x55506a,
                0.,
                a,
            );
            if b % 4 == 0 {
                box3(p.at(0.), [0.66, 0.85, 0.66], 0x211d30, 0.);
                box3(p.at(0.85), [0.78, 0.15, 0.78], 0xba8753, 0.);
                box3(
                    p.at(1.),
                    [0.39, 0.48 + (w.t * 9. + b as f32).sin() * 0.12, 0.39],
                    FIRE,
                    3.,
                );
                light(p.at(1.6), FIRE, 6., 3.8, 1.6);
            }
            let q = p + u * (1.65 + (b as f32 * 8.3).cos() * 0.54);
            model(
                if b % 5 == 0 {
                    DEAD_0
                } else if b % 2 == 0 {
                    PINE_0
                } else {
                    ROCK_0
                },
                q,
                -0.75,
                b as f32,
                2.7,
                0,
            );
        }
        stroke(
            u * 11. + side * 11.,
            u * 11. - side * 11.,
            -0.69,
            0.26,
            0xfb4828,
            1.8,
        );
    }
}
fn effects(w: &World) {
    for s in &w.shots {
        if s.ttl <= 0. {
            continue;
        }
        if s.kind == 3 {
            ring(s.p, 2.9, 0.06, RED, 1.2, 0.06);
            box3(s.p.at(s.ttl * 15.), [0.68; 3], FIRE, 3.);
            box3(s.p.at(s.ttl * 15. + 0.6), [0.34, 1.6, 0.34], RED, 2.);
            continue;
        }
        let c = [GOLD, MINT, RED][s.kind];
        stroke(s.p - s.v * 0.065, s.p, 0.62, 0.08, c, 2.);
        box3(
            s.p.at(0.59),
            [if s.kind == 2 { 0.29 } else { 0.15 }; 3],
            c,
            3.,
        );
    }
    for e in &w.effects {
        if e.kind == 0 {
            continue;
        }
        let t = e.age / 0.54;
        let f = 1. - t;
        match e.kind {
            BURST => {
                for j in 0..if e.n < 0. { 17 } else { 6 } {
                    let u = V::dir(j as f32 * 2.4 + e.p.0);
                    let r = 0.6 + (j % 5) as f32 * 0.25;
                    let p = e.p + u * (r * t);
                    let s = (0.09 + 0.035 * (j % 4) as f32) * f.sqrt();
                    box_yaw(
                        p.at((0.5 + 3.8 * t * r - 7. * t * t).max(0.05)),
                        [s; 3],
                        if e.n < 0. && j % 3 != 0 {
                            0xbe153c
                        } else {
                            e.color
                        },
                        if j % 3 == 0 { 2. } else { 0.3 },
                        t * 7.,
                    );
                }
            }
            RING | CUT => {
                ring(
                    e.p,
                    e.n * (1. - f * f * f),
                    0.08 + f * 0.29,
                    e.color,
                    2. * f,
                    0.15 * f,
                );
                if e.kind == CUT {
                    for j in 0..16 {
                        let a = j as f32 * 0.12 + t * 8.;
                        box_yaw(
                            (e.p + V::dir(a) * e.n).at(0.41),
                            [0.35, f * 0.18, 0.22 * f],
                            WHITE,
                            2.,
                            a,
                        );
                    }
                }
            }
            CHAIN => {
                let mut p = e.p;
                for j in 1..=10 {
                    let q = e.p
                        + (e.q - e.p) * (j as f32 / 10.)
                        + if j == 10 {
                            V::default()
                        } else {
                            V::dir(j as f32 * 4. + (e.age * 19.).floor()) * 0.27
                        };
                    stroke(p, q, 0.73, 0.16 * f, VIOLET, 2.);
                    stroke(p, q, 0.8, 0.07 * f, WHITE, 3.);
                    p = q;
                }
            }
            _ => {
                stroke(e.p, e.q, 0.65, f * 0.31, e.color, 2.);
                stroke(e.p, e.q, 0.82, f * 0.09, WHITE, 2.);
            }
        }
    }
}
const INK: u32 = 0x0b0c1c;
fn label(x: f32, y: f32, s: &str, h: f32, c: u32) {
    let left = x - s.len() as f32 * 3. * h;
    text(left + 1., y + 2., s, h, INK);
    text(left, y, s, h, c);
}
fn panel(x: f32, y: f32, w: f32, h: f32, c: u32) {
    rect(x, y, w, h, INK, 0.94);
    rect(x, y, w, 2., c, 1.);
    rect(x, y + 2., 2., 5., c, 1.);
    rect(x + w - 2., y + 2., 2., 5., c, 1.);
}
fn meter(x: f32, y: f32, w: f32, h: f32, t: f32, c: u32) {
    rect(x, y, w, h, 0x343047, 1.);
    rect(x, y, w * t.clamp(0., 1.), h, c, 1.);
}
fn scale(i: &RawInput) -> f32 {
    (i.w / 720.).min(i.h / 480.).min(1.4)
}
pub fn button(i: &RawInput) -> u32 {
    let s = scale(i);
    if i.tap != 0 && (i.y - i.h + 93. * s).abs() <= 15. * s {
        for (j, bit) in [4, 1, 2].into_iter().enumerate() {
            if (i.x - i.w / 2. - (j as f32 - 1.) * 166. * s).abs() <= 80. * s {
                return bit;
            }
        }
    }
    0
}
pub fn over_bar(i: &RawInput) -> bool {
    i.y >= i.h - 109. * scale(i)
}
pub fn over(i: &RawInput, j: usize) -> bool {
    let s = scale(i);
    i.y >= i.h - 75. * s && (i.x - i.w / 2. - (j as f32 - 1.) * 225. * s).abs() < 109. * s
}
fn hud(w: &World, i: &RawInput) {
    let s = scale(i);
    let mid = i.w / 2.;
    let y = i.h - 75. * s;
    panel(10., 10., 166. * s, 47. * s, RED);
    label(
        10. + 83. * s,
        10. + 9. * s,
        &format!("LV {}   {} HP", w.level, w.life.ceil() as u32),
        1.65 * s,
        WHITE,
    );
    meter(
        10. + 9. * s,
        10. + 27. * s,
        148. * s,
        7. * s,
        w.life / 100.,
        RED,
    );
    meter(
        10. + 9. * s,
        10. + 37. * s,
        148. * s,
        3. * s,
        w.xp as f32 / (6 + 2 * w.level) as f32,
        ICE,
    );
    panel(mid - 77. * s, 10., 154. * s, 43. * s, GOLD);
    label(
        mid,
        10. + 8. * s,
        &format!("WAVE {:02}", w.wave),
        2.1 * s,
        GOLD,
    );
    let left = w.left + w.foes.iter().filter(|f| f.hp > 0.).count() as u32;
    label(
        mid,
        10. + 28. * s,
        &if left == 0 {
            "GATES SEALED".into()
        } else {
            format!("{} REMAIN", left)
        },
        1.25 * s,
        WHITE,
    );
    panel(i.w - 10. - 138. * s, 10., 138. * s, 43. * s, VIOLET);
    label(
        i.w - 10. - 69. * s,
        10. + 8. * s,
        &format!("{} KILLS", w.kills),
        1.8 * s,
        WHITE,
    );
    label(
        i.w - 10. - 69. * s,
        10. + 27. * s,
        &if w.combo >= 3 {
            format!("{}x STREAK", w.combo)
        } else {
            format!("{:02}:{:02}", w.t as u32 / 60, w.t as u32 % 60)
        },
        1.35 * s,
        GOLD,
    );
    if let Some(f) = w.foes.iter().find(|f| f.kind == 4 && f.hp > 0.) {
        label(mid, 10. + 49. * s, "THE ASH KING", 1.45 * s, WHITE);
        meter(
            mid - 95. * s,
            10. + 63. * s,
            190. * s,
            5. * s,
            f.hp / f.max,
            RED,
        );
    }
    if w.dead {
        panel(mid - 158. * s, i.h / 2. - 55. * s, 316. * s, 110. * s, RED);
        label(mid, i.h / 2. - 38. * s, "FALLEN", 3. * s, RED);
        label(
            mid,
            i.h / 2. - 4. * s,
            &format!("WAVE {}   {} KILLS", w.wave, w.kills),
            1.8 * s,
            WHITE,
        );
        label(
            mid,
            i.h / 2. + 25. * s,
            "SPACE OR TAP TO RETRY",
            1.4 * s,
            GOLD,
        );
        return;
    }
    let mode = if w.auto { "AUTO" } else { "MANUAL" };
    let dash = if w.dash <= 0. {
        "READY".into()
    } else {
        format!("{:.1}", w.dash)
    };
    let nova = if w.charge >= 100. {
        "READY".into()
    } else {
        format!("{}%", w.charge as u32)
    };
    for (j, (name, c)) in [
        (format!("B  {mode}"), WHITE),
        (format!("SPACE  DASH {dash}"), ICE),
        (format!("E  NOVA {nova}"), GOLD),
    ]
    .iter()
    .enumerate()
    {
        let x = mid + (j as f32 - 1.) * 166. * s;
        panel(x - 80. * s, y - 32. * s, 160. * s, 28. * s, *c);
        label(x, y - 23. * s, name, 1.43 * s, *c);
    }
    if w.offer > 0. {
        label(
            mid,
            y - 51. * s,
            &format!("CHOOSE A SKILL   {}S", w.offer.ceil()),
            1.6 * s,
            GOLD,
        );
        for (j, &k) in w.choice.iter().enumerate() {
            if j > 0 && w.choice[..j].contains(&k) {
                continue;
            }
            let x = mid + (j as f32 - 1.) * 225. * s;
            let (name, c, desc) = SKILLS[k];
            panel(x - 109. * s, y, 218. * s, 67. * s, c);
            if over(i, j) {
                rect(x - 109. * s, y, 218. * s, 67. * s, c, 0.18);
            }
            label(
                x,
                y + 11. * s,
                &format!("{}  {}  +{}", j + 1, name, w.rank[k] + 1),
                1.9 * s,
                c,
            );
            label(x, y + 34. * s, desc, 1.08 * s, WHITE);
            if j == 0 {
                meter(
                    x - 98. * s,
                    y + 54. * s,
                    196. * s,
                    3. * s,
                    w.offer / if w.auto { 2.5 } else { 7. },
                    c,
                );
            }
        }
    } else {
        if w.t < 4. && w.auto {
            label(mid, y - 51. * s, "WASD OR DRAG TO STEER", 1.4 * s, GOLD);
        }
        let n = w.rank.iter().filter(|&&r| r > 0).count() as f32;
        let width = (660. / n).min(110.) * s;
        for (j, (k, &r)) in w
            .rank
            .iter()
            .enumerate()
            .filter(|(_, r)| **r > 0)
            .enumerate()
        {
            let x = mid + (j as f32 - n / 2. + 0.5) * width;
            let (name, c, _) = SKILLS[k];
            panel(x - width / 2. + 2., y, width - 4., 67. * s, c);
            label(x, y + 18. * s, name, 1.5 * s, c);
            for a in 0..5 {
                rect(
                    x + (a as f32 - 2.5) * 9. * s,
                    y + 41. * s,
                    7. * s,
                    4. * s,
                    if a < r { c } else { 0x423c55 },
                    1.,
                );
            }
            meter(
                x - width / 2. + 3.,
                y + 64. * s,
                width - 6.,
                2. * s,
                1. - w.cool[k] / w.period(k),
                c,
            );
        }
    }
}
pub fn draw(w: &World, i: &RawInput) {
    let focus = w.hero * 0.58 + V::dir(w.t * 95.) * (w.shake * 0.45);
    sky(0x09091a);
    camera(focus.at(0.), 0., PITCH, span(i), 0.);
    look(&bboxy450_wasm::Look {
        lines: 480.,
        blur: 0.35,
        focus: 5.,
        sky_rgb: 0xa4aeff as f32,
        ground_rgb: 0x332547 as f32,
        hemi: 0.86,
        sun_rgb: 0xffdfcc as f32,
        sun: 1.2,
        sun_dir: [-0.4, 0.87, 0.28],
        shadow: 24.,
        ..Default::default()
    });
    arena(w);
    for (j, f) in w.foes.iter().enumerate() {
        if f.hp <= 0. {
            continue;
        }
        let a = (w.hero - f.p).angle();
        let size = [1.2, 1.24, 1.38, 1.55, 2.3][f.kind];
        let bob = if f.cold > 0. {
            0.
        } else {
            (w.t * 10. + j as f32).sin().abs() * 0.11
        };
        model(
            [SKELETON, WOLF, CULTIST, MAGMAGOLEM, KING][f.kind],
            f.p,
            bob,
            a,
            size,
            if f.hit > 0. {
                WHITE
            } else if f.cold > 0. {
                ICE
            } else {
                0
            },
        );
        if f.kind == 4 || f.kind == 2 && f.attack < 0.5 {
            ring(f.p, size * 0.46, 0.08, RED, 1.6, 0.05);
        }
        if f.hp < f.max {
            let y = size * 1.12;
            box3(f.p.at(y), [0.82, 0.07, 0.07], INK, 0.);
            let b = 0.8 * f.hp / f.max;
            box3(
                (f.p + V((b - 0.8) / 2., 0.03)).at(y + 0.03),
                [b, 0.07, 0.07],
                RED,
                1.,
            );
        }
    }
    let p = w.hero;
    ring(p, 0.87, 0.06, GOLD, 1.5, 0.065);
    light(p.at(1.8), GOLD, 14., 4., 1.6);
    model(
        HERO_EMBER,
        p,
        0.05 + 0.065 * (w.t * 9.).sin().abs(),
        w.face,
        1.72,
        if w.immune > 0.22 { WHITE } else { 0 },
    );
    for j in -1..=1 {
        box3(
            (p + V(j as f32 * 0.16, 0.)).at(2.25 + (w.t * 4.).sin() * 0.08),
            [0.13, if j == 0 { 0.3 } else { 0.19 }, 0.13],
            GOLD,
            2.,
        );
    }
    if w.rank[5] > 0 {
        for j in 0..=w.rank[5] {
            let b = w.blade(j as usize);
            box_yaw(b.at(0.57), [0.64, 0.15, 0.18], MINT, 2., (b - p).angle());
        }
    }
    effects(w);
    for e in &w.effects {
        if e.kind == BURST && e.n.abs() >= 10. {
            let d = e.p - focus;
            let z = i.h / span(i);
            label(
                i.w / 2. + d.0 * z,
                i.h / 2. + (d.1 * PITCH.sin() - (1.6 + e.age * 2.) * PITCH.cos()) * z,
                &format!("{}", e.n.abs().round()),
                scale(i) * 1.32,
                e.color,
            );
        }
    }
    hud(w, i);
}
