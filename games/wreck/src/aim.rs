// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
use std::array::from_fn;

/// Invert docs/bboxy.js's orthographic view at top-left-relative UV.
pub fn ray(
    target: [f32; 3],
    yaw: f32,
    pitch: f32,
    span: f32,
    aspect: f32,
    uv: [f32; 2],
) -> ([f32; 3], [f32; 3]) {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let dir = [-cp * sy, -sp, -cp * cy];
    let right = [cy, 0., -sy];
    let up = [-sp * sy, cp, -sp * cy];
    let x = (uv[0] - 0.5) * span * aspect;
    let y = (0.5 - uv[1]) * span;
    let origin = from_fn(|i| target[i] - 72. * dir[i] + x * right[i] + y * up[i]);
    (origin, dir)
}

/// Visit 20 cm cells in entry order. Return the first solid center or the ground intersection.
pub fn pick((origin, dir): ([f32; 3], [f32; 3]), solid: impl Fn([f32; 3]) -> bool) -> [f32; 3] {
    // Search to the camera far plane at most. For rays without a ground hit, project its endpoint down.
    let end = if dir[1] < 0. {
        (-origin[1] / dir[1]).max(0.)
    } else {
        200.
    };
    let ground = [origin[0] + end * dir[0], 0., origin[2] + end * dir[2]];
    let offset = [0.5, 0., 0.5];
    let grid: [f32; 3] = from_fn(|i| origin[i] * 5. + offset[i]);
    // At a boundary start in the cell just ahead of the ray.
    let mut cell: [f32; 3] = from_fn(|i| {
        if dir[i] < 0. {
            grid[i].ceil() - 1.
        } else {
            grid[i].floor()
        }
    });
    while cell[1] >= 0. {
        let center = from_fn(|i| (cell[i] + 0.5 - offset[i]) / 5.);
        if solid(center) {
            return center;
        }
        let crossing: [f32; 3] = from_fn(|i| {
            if dir[i] == 0. {
                return f32::INFINITY;
            }
            let face = if dir[i] > 0. { cell[i] + 1. } else { cell[i] };
            (face - grid[i]) / (5. * dir[i])
        });
        let next = crossing.into_iter().fold(f32::INFINITY, f32::min);
        if next >= end.min(200.) {
            break;
        }
        // Cross tied faces together so corner touches never select a neighbor.
        for i in 0..3 {
            if crossing[i] == next {
                cell[i] += dir[i].signum();
            }
        }
    }
    ground
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f32; 3], b: [f32; 3]) {
        for i in 0..3 {
            assert!((a[i] - b[i]).abs() < 0.0001, "{a:?} vs {b:?}");
        }
    }

    #[test]
    fn center_hits_target_on_ground() {
        let target = [-3., 0., 5.];
        let r = ray(target, 1.2, 0.7, 14., 1.6, [0.5; 2]);
        close(from_fn(|i| r.0[i] + 72. * r.1[i]), target);
        close(pick(r, |_| false), target);
    }

    #[test]
    fn opposite_edges_share_direction() {
        for (uv, x, y) in [([0., 0.], -10., 5.), ([1., 1.], 10., -5.)] {
            let (o, d) = ray([0.; 3], 0., 0., 10., 2., uv);
            close(o, [x, y, 72.]);
            close(d, [0., 0., -1.]);
        }
    }

    #[test]
    fn projection_roundtrip() {
        let (o, d) = ray([2., 3., -4.], -0.8, 0.4, 10., 1.5, [0.2, 0.9]);
        let p = [o[0] - 2., o[1] - 3., o[2] + 4.];
        let len = d[0].hypot(d[2]);
        let right = [-d[2] / len, 0., d[0] / len];
        let up = [-right[2] * d[1], len, right[0] * d[1]];
        let dot = |v: [f32; 3]| p[0] * v[0] + p[1] * v[1] + p[2] * v[2];
        close(
            [0.5 + dot(right) / 15., 0.5 - dot(up) / 10., dot(d)],
            [0.2, 0.9, -72.],
        );
    }

    #[test]
    fn first_wall_before_ground() {
        let r = ([-0.21, 1., 2.], [0., -0.6, -0.8]);
        close(pick(r, |p| p[2] <= 1.2), [-0.2, 0.5, 1.2]);
        close(pick(r, |_| false), [-0.21, 0., 2. / 3.]);
    }

    #[test]
    fn downward_from_boundary_starts_below_it() {
        let r = ([0., 0.4, 0.], [0., -1., 0.]);
        close(pick(r, |_| true), [0., 0.3, 0.]);
        close(pick(r, |p| p[1] < 0.2), [0., 0.1, 0.]);
    }

    #[test]
    fn corner_skips_cells_touched_only_at_a_point() {
        let r = ([0., 0.3, 0.], [-0.70710677, 0., 0.70710677]);
        close(pick(r, |p| p[0] != 0. || p[2] != 0.), [-0.2, 0.3, 0.2]);
    }
}
