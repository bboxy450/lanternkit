// Lanternkit — https://github.com/bboxy450/lanternkit (local until published)
// Origin and credit policy: ATTRIBUTION.md. Reusing this? Keep this notice and credit it as
// "Copied from", "Adapted from" or "Inspired by" Lanternkit.
// Inspired by Lanterndelve (https://github.com/bboxy450/lanterndelve): a lantern-bearer whose
// blade cuts in a ring, against a horde that keeps coming.

//! Horde: the first Lanternkit cartridge. Move with W A S D, the arrows, or by holding the pointer
//! where you want to go. Your blade cuts everything around you by itself. Last as long as you can.
//!
//! Everything that must survive lives in WORLD: change a rule below, save, and the running game
//! takes the new code without losing a foe. Change WORLD's shape and it starts over.

use bboxy450_wasm::guest::*;

// --- rules: change these while it runs ---------------------------------------------------------------------
const FOE_SPEED: f32 = 2.2;
const HERO_SPEED: f32 = 5.0;
const REACH: f32 = 2.4; // how far the blade cuts, all around
const SWING: f32 = 0.55; // seconds between cuts
const BLOW: f32 = 6.0;
const FOE_LIFE: f32 = 10.0;
const BITE: f32 = 9.0; // life a foe takes every second it touches you
const HERO_LIFE: f32 = 100.0;

#[repr(C)]
#[derive(Clone, Copy)]
struct Foe { x: f32, z: f32, life: f32, hit: f32, alive: u32, kind: u32 }

#[repr(C)]
#[derive(Clone, Copy)]
struct World { seed: u32, t: f32, x: f32, z: f32, life: f32, kills: u32, spawn: f32, swing: f32, flash: f32, fallen: u32, foes: [Foe; 256] }

static mut WORLD: World = unsafe { core::mem::zeroed() };
bboxy450_wasm::state!(WORLD);

#[unsafe(link_section = "bboxy")]
#[used]
static META: [u8; 39] = *br#"{"title": "Horde", "w": 960, "h": 600} "#;

fn world() -> &'static mut World { unsafe { &mut *core::ptr::addr_of_mut!(WORLD) } }

fn rand(w: &mut World) -> f32 {
    w.seed ^= w.seed << 13;
    w.seed ^= w.seed >> 17;
    w.seed ^= w.seed << 5;
    (w.seed & 0xffffff) as f32 / 16777216.
}

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    let w = world();
    *w = unsafe { core::mem::zeroed() };
    w.seed = 0x9e3779b9;
    w.life = HERO_LIFE;
}

#[unsafe(no_mangle)]
pub extern "C" fn frame(dt: f32) {
    let w = world();
    let i = input();
    if w.fallen != 0 {
        if i.tap != 0 || key(key::SPACE) { init(); }
    } else {
        step(w, dt, &i);
    }
    draw(w, &i);
}

fn step(w: &mut World, dt: f32, i: &bboxy450_wasm::RawInput) {
    w.t += dt;
    // Move: keys, or toward the pointer while it is held (the hero stands at the middle of the screen).
    let (mut dx, mut dz) = (0f32, 0f32);
    if key(b'a' as u32) || key(key::LEFT) { dx -= 1.; }
    if key(b'd' as u32) || key(key::RIGHT) { dx += 1.; }
    if key(b'w' as u32) || key(key::UP) { dz -= 1.; }
    if key(b's' as u32) || key(key::DOWN) { dz += 1.; }
    if i.down != 0 && dx == 0. && dz == 0. { dx = i.x - i.w / 2.; dz = (i.y - i.h / 2.) * 1.5; }
    let len = (dx * dx + dz * dz).sqrt();
    if len > 8. || (len > 0. && i.down == 0) { w.x += dx / len * HERO_SPEED * dt; w.z += dz / len * HERO_SPEED * dt; }

    // The horde comes faster the longer you last.
    w.spawn -= dt;
    if w.spawn <= 0. {
        w.spawn = (1.4 - w.t * 0.01).max(0.25);
        let n = 2 + (w.t / 20.) as usize;
        for _ in 0..n {
            let a = rand(w) * core::f32::consts::TAU;
            let r = 13. + rand(w) * 3.;
            let kind = (rand(w) * 3.) as u32;
            let (x, z) = (w.x + a.cos() * r, w.z + a.sin() * r);
            if let Some(f) = w.foes.iter_mut().find(|f| f.alive == 0) {
                *f = Foe { x, z, life: FOE_LIFE * (1. + kind as f32 * 0.6) * (1. + w.t / 90.), hit: 0., alive: 1, kind };
            }
        }
    }

    // Foes close in, and bite.
    let (hx, hz) = (w.x, w.z);
    for f in w.foes.iter_mut().filter(|f| f.alive != 0) {
        let (dx, dz) = (hx - f.x, hz - f.z);
        let d = (dx * dx + dz * dz).sqrt().max(0.01);
        let speed = FOE_SPEED * if f.kind == 1 { 1.5 } else { 1. };
        if d > 0.7 { f.x += dx / d * speed * dt; f.z += dz / d * speed * dt; } else { w.life -= BITE * dt; }
        f.hit = (f.hit - dt).max(0.);
    }
    // Foes do not stand inside each other.
    for a in 0..w.foes.len() {
        if w.foes[a].alive == 0 { continue; }
        for b in a + 1..w.foes.len() {
            if w.foes[b].alive == 0 { continue; }
            let (dx, dz) = (w.foes[b].x - w.foes[a].x, w.foes[b].z - w.foes[a].z);
            let d2 = dx * dx + dz * dz;
            if d2 < 0.36 && d2 > 0.0001 { let d = d2.sqrt(); let push = (0.6 - d) / d * 0.5; w.foes[a].x -= dx * push; w.foes[a].z -= dz * push; w.foes[b].x += dx * push; w.foes[b].z += dz * push; }
        }
    }

    // The blade: every foe within reach, all around.
    w.swing -= dt;
    w.flash = (w.flash - dt).max(0.);
    if w.swing <= 0. && w.foes.iter().any(|f| f.alive != 0 && (f.x - hx).hypot(f.z - hz) < REACH) {
        w.swing = SWING;
        w.flash = 0.15;
        for f in w.foes.iter_mut().filter(|f| f.alive != 0 && (f.x - hx).hypot(f.z - hz) < REACH) {
            f.life -= BLOW;
            f.hit = 0.12;
            if f.life <= 0. { f.alive = 0; w.kills += 1; }
        }
    }
    if w.life <= 0. { w.life = 0.; w.fallen = 1; }
}

fn draw(w: &World, i: &bboxy450_wasm::RawInput) {
    sky(0x0d0b16);
    camera([w.x, 0., w.z], 0., 0.95, 17., 40.);
    // The ground: tiles around the hero, in a lantern's light.
    let (cx, cz) = (w.x.round() as i32, w.z.round() as i32);
    for gx in cx - 20..=cx + 20 {
        for gz in cz - 10..=cz + 10 {
            let shade = if (gx + gz) & 1 == 0 { 0x2a3a2c } else { 0x243326 };
            let rock = ((gx.wrapping_mul(73856093) ^ gz.wrapping_mul(19349663)) & 31) == 0;
            box3([gx as f32, -0.3, gz as f32], [1., 0.3, 1.], if rock { 0x4a4a52 } else { shade }, 0.);
            if rock { box3([gx as f32, 0., gz as f32], [0.6, 0.45, 0.6], 0x5a5866, 0.); }
        }
    }
    // The ring the blade reaches, flashing as it cuts.
    if w.flash > 0. {
        for k in 0..24 {
            let a = k as f32 / 24. * core::f32::consts::TAU;
            box3([w.x + a.cos() * REACH, 0.05, w.z + a.sin() * REACH], [0.25, 0.08, 0.25], 0xffb060, 2.);
        }
    }
    // The hero: a lantern-bearer.
    box3([w.x, 0., w.z], [0.55, 0.8, 0.4], 0x3a5a8a, 0.);
    box3([w.x, 0.8, w.z], [0.4, 0.4, 0.4], 0xe0c0a0, 0.);
    box3([w.x + 0.4, 0.55, w.z], [0.18, 0.22, 0.18], 0xffd060, 3.);
    // The horde.
    for f in w.foes.iter().filter(|f| f.alive != 0) {
        let (body, size) = match f.kind { 0 => (0x6a8a3a, 0.5), 1 => (0x8a5a9a, 0.4), _ => (0x9a4a3a, 0.7) };
        let c = if f.hit > 0. { 0xffffff } else { body };
        box3([f.x, 0., f.z], [size, size * 1.1, size], c, if f.hit > 0. { 1.5 } else { 0. });
        box3([f.x, size * 1.1, f.z], [size * 0.3, 0.08, size * 0.3], 0xff3030, 1.5);
    }
    // What you need to know.
    rect(16., 16., 204., 16., 0x000000, 0.5);
    rect(18., 18., 200. * (w.life / HERO_LIFE).max(0.), 12., 0xd04040, 1.);
    let mut buf = [0u8; 48];
    text(16., 40., fmt(&mut buf, "kills ", w.kills, "  time ", w.t as u32), 2., 0xffe08a);
    if w.fallen != 0 {
        let msg = "FALLEN - tap or press space to rise";
        rect(0., i.h / 2. - 30., i.w, 60., 0x000000, 0.6);
        text(i.w / 2. - msg.len() as f32 * 9., i.h / 2. - 13., msg, 3., 0xff8a70);
    }
}

/// "a" n "b" m, without a heap.
fn fmt<'a>(buf: &'a mut [u8; 48], a: &str, n: u32, b: &str, m: u32) -> &'a str {
    let mut len = 0;
    let mut put = |s: &[u8], buf: &mut [u8; 48]| { for &c in s { if len < 48 { buf[len] = c; len += 1; } } };
    let num = |mut v: u32| { let mut d = [0u8; 10]; let mut k = 10; loop { k -= 1; d[k] = b'0' + (v % 10) as u8; v /= 10; if v == 0 { break; } } (d, k) };
    put(a.as_bytes(), buf);
    let (d, k) = num(n); put(&d[k..], buf);
    put(b.as_bytes(), buf);
    let (d, k) = num(m); put(&d[k..], buf);
    core::str::from_utf8(&buf[..len]).unwrap_or("")
}
