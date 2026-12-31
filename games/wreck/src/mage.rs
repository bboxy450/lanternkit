// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

/// Local dimensions in centimetres. The planted sole anchors the pose.
pub fn draw(
    pos: [f32; 3],
    yaw: f32,
    stride: f32,
    lean: f32,
    charge: f32,
    mut emit: impl FnMut([f32; 3], [f32; 3], u32, f32, f32),
) {
    let (s, c) = yaw.sin_cos();
    let step = stride.sin();
    let sway = 5. * step;
    let bend = 75. * lean;
    let mut voxel = |x: f32, y: f32, z: f32, size: [f32; 3], rgb, glow| {
        emit(
            [
                pos[0] + (c * x + s * z) * 0.01,
                pos[1] + y * 0.01,
                pos[2] + (c * z - s * x) * 0.01,
            ],
            size.map(|v| v * 0.01),
            rgb,
            glow,
            yaw,
        );
    };
    let mut block = |x: f32, y: f32, z: f32, size, rgb, glow| {
        let weight = ((y - 25.) / 95.).clamp(0., 1.);
        voxel(x + sway * weight, y, z + bend * weight, size, rgb, glow);
    };
    let night = 0x171537;
    let cloak = 0x322960;
    let gold = 0xffbc42;
    let teal = 0x087f87;
    let mint = 0x40ede0;

    for side in [-1_f32, 1.] {
        let swing = side * step;
        let lift = 9. * swing.max(0.);
        let x = 13. * side;
        block(
            x,
            7. + lift,
            16. * swing + 4.,
            [19., 14., 28.],
            0x492637,
            0.,
        );
        block(x, 15. + lift, 16. * swing, [20., 4., 20.], gold, 0.);
        block(x, 24. + lift, 12. * swing, [17., 18., 18.], night, 0.);

        // Split, trailing cloak with a gold border visible from behind.
        let tail = -24. - 6. * swing;
        block(16. * side, 49., tail, [33., 40., 18.], night, 0.);
        block(16. * side, 30., tail, [33., 4., 19.], gold, 0.);
        block(16. * side, 72., -18., [30., 27., 17.], cloak, 0.);

        let reach = 12. - 10. * swing;
        block(39. * side, 73., reach - 7., [34., 23., 26.], cloak, 0.);
        block(52. * side, 68., reach + 6., [21., 20., 6.], gold, 0.);
        block(59. * side, 68., reach + 14., [18., 14., 14.], 0xa95742, 0.);
    }
    block(0., 39., 0., [57., 21., 43.], cloak, 0.);
    block(0., 31., 0., [58., 4., 44.], gold, 0.);
    block(0., 65., 0., [47., 36., 37.], night, 0.);
    block(0., 56., 0., [49., 8., 39.], 0x783443, 0.);
    block(0., 56., 21., [12., 10., 5.], gold, 0.);
    block(0., 85., 0., [63., 12., 50.], teal, 0.);
    for z in [-26., 26.] {
        block(0., 83., z, [17., 17., 5.], gold, 0.);
        block(0., 83., z * 1.1, [9., 9., 4.], mint, 1.);
    }
    block(0., 106., 0., [51., 33., 44.], 0x0c0a22, 0.);
    for side in [-1., 1.] {
        block(11. * side, 106., 23., [6., 12., 4.], 0xffec86, 2.);
        block(25. * side, 105., 0., [7., 31., 47.], cloak, 0.);
    }

    // Stepped brim and crooked crown. The tip lags behind the gait.
    block(0., 123., 0., [106., 6., 68.], teal, 0.);
    block(0., 123., 0., [78., 6., 86.], teal, 0.);
    block(0., 128., 0., [94., 4., 64.], mint, 0.);
    block(0., 134., 0., [66., 9., 57.], night, 0.);
    block(0., 138., 0., [68., 4., 59.], gold, 0.);
    block(-2., 146., -2., [56., 12., 49.], 0x11b8b4, 0.);
    block(-6., 158., -5., [42., 12., 38.], teal, 0.);
    block(-13., 169., -8., [29., 10., 27.], 0x11b8b4, 0.);
    block(-22. - sway, 177., -10., [20., 8., 17.], mint, 0.);
    block(-33. - sway, 181., -10., [9., 8., 9.], gold, 0.);

    // Rigid staff travels with the right fist, clear of the brim.
    let x = 66. + sway * (43. / 95.);
    let z = 26. - 10. * step + bend * (43. / 95.);
    let mut staff = |dx, y, size, rgb, glow| {
        voxel(x + dx, y, z, size, rgb, glow);
    };
    staff(0., 59., [7., 106., 7.], 0x763c32, 0.);
    staff(0., 10., [10., 9., 10.], gold, 0.);
    staff(0., 105., [24., 7., 12.], gold, 0.);
    for dx in [-12., 12.] {
        staff(dx, 111., [5., 14., 10.], gold, 0.);
    }
    let heat = charge.clamp(0., 1.);
    let color = if heat < 0.35 {
        mint
    } else if heat < 0.7 {
        0xffcd44
    } else {
        0xff4715
    };
    let r = 15. + 6. * heat;
    staff(0., 119., [r, r, r], color, 1. + 4. * heat);
    staff(0., 119., [r - 5., r + 5., r - 5.], color, 1. + 4. * heat);
}

#[cfg(test)]
mod tests {
    use super::draw;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn bounded_pose_and_ground_contact() {
        for phase in -4..=4 {
            for lean in [-0.3, 0.3] {
                let mut count = 0;
                let mut bottom = f32::INFINITY;
                let mut top = 0_f32;
                draw(
                    [0.; 3],
                    0.,
                    phase as f32 * FRAC_PI_2 / 2.,
                    lean,
                    1.,
                    |p, d, rgb, g, _| {
                        count += 1;
                        assert!(p.into_iter().all(f32::is_finite));
                        assert!(d.into_iter().all(|v| v.is_finite() && v > 0.));
                        assert!(rgb <= 0xffffff && (g == 0. || (1.0..=5.0).contains(&g)));
                        bottom = bottom.min(p[1] - d[1] / 2.);
                        top = top.max(p[1] + d[1] / 2.);
                    },
                );
                assert!(count < 160);
                assert!(bottom.abs() < 1e-5 && (top - 1.85).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn quarter_turn_rotates_about_feet() {
        let mut local = Vec::new();
        draw([0.; 3], 0., 1., 0.2, 0., |p, _, _, _, _| local.push(p));
        let mut points = local.into_iter();
        draw([2., 3., 4.], FRAC_PI_2, 1., 0.2, 0., |p, _, _, _, yaw| {
            let [x, y, z] = points.next().unwrap();
            assert_eq!(yaw, FRAC_PI_2);
            for (v, w) in p.into_iter().zip([2. + z, 3. + y, 4. - x]) {
                assert!((v - w).abs() < 1e-5);
            }
        });
        assert!(points.next().is_none());
    }

    #[test]
    fn boots_trade_lead_and_orb_heats_up() {
        for phase in [-FRAC_PI_2, FRAC_PI_2] {
            for (charge, color, light) in [(0., 0x40ede0, 1.), (1., 0xff4715, 5.)] {
                let mut boots = 0;
                let mut orb = false;
                draw([0.; 3], 0., phase, 0., charge, |[x, _, z], _, rgb, g, _| {
                    if rgb == 0x492637 {
                        boots += 1;
                        assert!(x * z * phase > 0.);
                    }
                    orb |= x > 0.5 && rgb == color && g == light;
                });
                assert_eq!(boots, 2);
                assert!(orb);
            }
        }
    }
}
