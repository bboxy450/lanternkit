// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
use std::f32::consts::TAU;

fn radial_voxel(
    pos: [f32; 3],
    radius: f32,
    mut emit: impl FnMut([f32; 3], [f32; 3], u32, f32, f32),
) -> impl FnMut(f32, f32, f32, [f32; 3], u32, f32) {
    move |angle: f32, reach: f32, height: f32, size: [f32; 3], color, glow| {
        let (s, c) = angle.sin_cos();
        emit(
            [
                pos[0] + radius * reach * s,
                pos[1] + radius * height,
                pos[2] + radius * reach * c,
            ],
            size.map(|d| d * radius),
            color,
            glow,
            angle,
        );
    }
}

/// Sample a gust in seconds. Thin, spaced tails suggest transparency with opaque boxes.
pub fn gust(
    pos: [f32; 3],
    radius: f32,
    age: f32,
    emit: impl FnMut([f32; 3], [f32; 3], u32, f32, f32),
) {
    if !(0.0..1.2).contains(&age) {
        return;
    }
    let mut voxel = radial_voxel(pos, radius, emit);
    let t = age / 1.2;
    let front = 1.0 - 0.88 * (1.0 - t).powi(2);
    for i in 0..9 {
        let layer = (i % 3) as f32;
        let head = TAU * i as f32 / 9.0 + t * (2.0 + layer);
        let reach = front * (1.0 - 0.12 * layer);
        for j in 0..16 {
            let tail = j as f32 / 16.0;
            let fade = (1.0 - tail) * (1.0 - t);
            let width = 0.032 * fade;
            voxel(
                head - 0.6 * tail,
                reach,
                0.05 + front * (0.14 * layer + 0.08 * (1.0 - tail).powi(2)),
                [0.042 * reach * (1.0 - tail * tail), width, width],
                if j < 4 { 0xffffff } else { 0x80efff },
                1.0 + fade,
            );
        }
    }
}

/// Sample one explosion at age in seconds. Local distances are fractions of the blast radius.
pub fn burst(
    pos: [f32; 3],
    radius: f32,
    age: f32,
    emit: impl FnMut([f32; 3], [f32; 3], u32, f32, f32),
) {
    if !(0.0..1.2).contains(&age) {
        return;
    }
    let mut voxel = radial_voxel(pos, radius, emit);

    // The front stops at the damage boundary and burns out in place.
    if age < 0.32 {
        let reach = 1.0 - (1.0 - age / 0.2).max(0.0).powi(2);
        let width = 0.08 * (1.0 - age / 0.32);
        for i in 0..48 {
            voxel(
                TAU * i as f32 / 48.0,
                reach,
                0.04,
                [0.134 * reach + width, width, width],
                0xffb632,
                1.0 + 50.0 * width,
            );
        }
    }
    if age < 0.36 {
        let heat = 1.0 - age / 0.36;
        voxel(0.0, 0.0, 0.12, [0.68 * heat; 3], 0xfffada, 6.0);
        for i in 0..9 {
            voxel(
                TAU * i as f32 / 9.0,
                0.45 - 0.22 * heat,
                0.16 + age,
                [
                    0.33 * heat,
                    (0.38 + 0.12 * (i % 3) as f32) * heat,
                    0.36 * heat,
                ],
                0xff701b,
                1.0 + 4.0 * heat,
            );
        }
    }

    // Sample each curling path at earlier times for a tapering trail.
    for i in 0..36 {
        let speed = (i * 13 % 36) as f32 / 36.0;
        let lift = (i * 23 % 37) as f32 / 37.0;
        let turn = if i % 2 == 0 { 1.0 } else { -1.0 };
        for j in 0..4 {
            let t = (age - 0.024 * j as f32) / (0.68 + 0.4 * lift);
            if !(0.0..1.0).contains(&t) {
                continue;
            }
            let d = (0.05 - 0.01 * j as f32) * (1.0 - t);
            voxel(
                i as f32 * 2.4 + turn * t * t * 1.6,
                (0.55 + speed) * t * (2.0 - t),
                0.08 + t * (0.9 + 2.0 * lift - 1.2 * t),
                [d; 3],
                [0xffed94, 0xffae32, 0xff641c, 0xe73919][j],
                (5 - j) as f32,
            );
        }
    }

    for i in 0..18 {
        let start = 0.1 + 0.016 * i as f32;
        if age <= start {
            continue;
        }
        let t = (age - start) / (1.2 - start);
        let d = 1.4 * t * (1.0 - t);
        voxel(
            i as f32 * 2.4 + t,
            0.18 + 0.4 * t,
            0.14 + t * (0.85 + 0.26 * (i % 5) as f32),
            [d; 3],
            [0x493445, 0x725263, 0x947478][i % 3],
            0.0,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_repeatable_frames() {
        for radius in [1.6, 2.7, 3.8] {
            for tick in -1..=120 {
                let sample = || {
                    let mut boxes = Vec::new();
                    burst([2., 3., 4.], radius, tick as f32 / 100., |p, s, c, g, a| {
                        assert!(p.into_iter().all(f32::is_finite) && a.is_finite());
                        assert!(s.into_iter().all(|d| d.is_finite() && d > 0.));
                        assert!(c <= 0xffffff && (g == 0. || (1. ..=6.).contains(&g)));
                        boxes.push((p, s, c, g, a));
                    });
                    boxes
                };
                let frame = sample();
                assert_eq!(frame, sample());
                assert!(frame.len() < 300);
                assert_eq!(frame.is_empty(), !(0..120).contains(&tick));
            }
        }
    }

    #[test]
    fn gust_curls_outward_and_fades() {
        let mut previous = None;
        for tick in -1..=120 {
            let mut frame = Vec::new();
            gust(
                [2., 3., 4.],
                2.,
                tick as f32 / 100.,
                |[x, y, z], s, c, g, a| {
                    assert!(y.is_finite() && a.is_finite() && g.is_finite());
                    assert!(s.into_iter().all(|d| d.is_finite() && d > 0.));
                    assert!(matches!(c, 0xffffff | 0x80efff));
                    frame.push(((x - 2.).hypot(z - 4.), s[1], c, a));
                },
            );
            assert!(frame.len() < 180);
            if !(0..120).contains(&tick) {
                assert!(frame.is_empty());
                continue;
            }
            let (reach, width, color, angle) = frame[0];
            assert!(
                frame
                    .iter()
                    .any(|&(_, w, c, a)| w < width && c != color && a != angle)
            );
            if let Some((r, w, a)) = previous {
                assert!(reach > r && width < w && angle != a);
            }
            previous = Some((reach, width, angle));
        }
    }

    #[test]
    fn front_reaches_radius_then_leaves_rising_smoke() {
        for (age, expected) in [(0.1, 1.5), (0.2, 2.), (0.3, 2.)] {
            let mut count = 0;
            burst([1., 2., 3.], 2., age, |[x, _, z], _, c, g, _| {
                if c == 0xffb632 {
                    assert!(((x - 1.).hypot(z - 3.) - expected).abs() < 1e-5 && g >= 1.);
                    count += 1;
                }
            });
            assert_eq!(count, 48);
        }
        burst([0.; 3], 2., 1.18, |p, _, _, g, _| {
            assert!(p[1] > 0. && g == 0.)
        });
    }
}
