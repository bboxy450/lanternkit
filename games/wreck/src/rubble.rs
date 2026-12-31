// Wild Wreck • Keep this notice and credit Lanternkit on reuse.
// https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

const HALF: f32 = 0.1;

pub struct Chunk {
    pub cells: Vec<usize>,
    tilt: f32,
    rate: f32,
    fall: [f32; 2],
    height: f32,
    hit: Option<[f32; 3]>,
    impacts: u8,
    pub landing: f32,
    pivot: [f32; 3],
    center: [f32; 3],
    velocity: [f32; 3],
    angle: f32,
    spin: f32,
    radius: f32,
    floor: f32,
    corners: Vec<[f32; 3]>,
    pub(super) asleep: bool,
}

impl Chunk {
    pub fn new(cells: Vec<usize>, positions: &[[f32; 3]], origin: [f32; 3], power: f32) -> Self {
        let mass = cells.len().max(1) as f32;
        let mut sum = [0.0_f64; 3];
        for &id in &cells {
            for i in 0..3 {
                sum[i] += positions[id][i] as f64;
            }
        }
        let pivot = sum.map(|v| (v / mass as f64) as f32);
        let [x, y, z] = std::array::from_fn(|i| pivot[i] - origin[i]);
        let kick = 7.0 * power / (mass.sqrt().sqrt() * (1.0 + 0.3 * x.hypot(y).hypot(z)));
        let horizontal = x.hypot(z).max(HALF);
        let mut floor = HALF;
        let mut radius = 0.0_f32;
        let mut corners = Vec::with_capacity(8 * cells.len());
        for &id in &cells {
            let [x, y, z] = std::array::from_fn(|i| positions[id][i] - pivot[i]);
            floor = floor.max(HALF - y);
            radius = radius.max(x.hypot(z) + 0.15);
            // Inset samples let adjacent faces slide without registering overlap.
            for dx in [-0.099, 0.099] {
                for dy in [-0.099, 0.099] {
                    for dz in [-0.099, 0.099] {
                        corners.push([x + dx, y + dy, z + dz]);
                    }
                }
            }
        }
        let height = floor + corners.iter().map(|p| p[1]).fold(0., f32::max);
        let tall = cells.len() > 90 && height > 3. && height > 1.55 * radius;
        // Tip toward the missing supports. A centred hit breaks the tie along X.
        let fall = if x.hypot(z) < 0.1 {
            [1., 0.]
        } else {
            [-x / horizontal, -z / horizontal]
        };
        Self {
            tilt: 0.,
            rate: if tall { 0.38 + 0.16 * power } else { 0. },
            fall,
            height,
            hit: None,
            impacts: 0,
            landing: 0.,
            asleep: cells.is_empty(),
            cells,
            pivot,
            center: pivot,
            corners,
            floor,
            radius,
            velocity: [
                kick * x / horizontal,
                kick * (0.55 + 0.35 * y / y.hypot(horizontal)),
                kick * z / horizontal,
            ],
            angle: 0.0,
            spin: 0.6 * kick.copysign(x - z),
        }
    }

    pub fn impulse(&mut self, origin: [f32; 3], radius: f32, power: f32) {
        let [x, y, z] = std::array::from_fn(|i| self.center[i] - origin[i]);
        let d = x.hypot(z).hypot(y);
        if d < radius {
            self.asleep = false;
            let dv =
                power * 9. * (1. - d / radius) / ((self.cells.len() as f32).sqrt() * d.max(0.3));
            self.velocity = [x * dv, (y.max(0.) + 0.5) * dv, z * dv];
            self.spin = dv.copysign(x);
        }
    }

    pub fn fragment(&self, ids: Vec<usize>, positions: &[[f32; 3]]) -> Self {
        // Keep the original ids for Mend. Transfer the parent's pose about the new centroid.
        let mut part = Self::new(ids, positions, self.pivot, 0.);
        part.center = self.point(part.pivot);
        part.angle = self.angle;
        part.tilt = self.tilt;
        part.fall = self.fall;
        part.rate = 0.;
        part.velocity = self.velocity;
        part.spin = self.spin;
        part.floor = HALF;
        part.radius = HALF;
        for &v in &part.corners {
            let [x, y, z] = part.transform(v, part.angle.sin_cos());
            part.floor = part.floor.max(part.center[1] - y);
            part.radius = part
                .radius
                .max((x - part.center[0]).hypot(z - part.center[2]));
        }
        part
    }
    pub fn falling(&self) -> bool {
        self.rate > 0.
    }
    pub fn in_range(&self, origin: [f32; 3], r: f32) -> bool {
        let [x, y, z] = std::array::from_fn(|i| origin[i] - self.center[i]);
        x.hypot(z).hypot(y) <= r + self.radius + self.height
    }
    pub fn center(&self) -> [f32; 3] {
        self.center
    }
    pub fn yaw(&self) -> f32 {
        self.angle
    }

    pub fn point(&self, original: [f32; 3]) -> [f32; 3] {
        self.transform(
            std::array::from_fn(|i| original[i] - self.pivot[i]),
            self.angle.sin_cos(),
        )
    }

    fn transform(&self, [x, y, z]: [f32; 3], (s, c): (f32, f32)) -> [f32; 3] {
        let [dx, dz] = self.fall;
        let (x, y, z) = if self.tilt > 0. {
            let (sin, cos) = self.tilt.sin_cos();
            let along = x * dx + z * dz;
            let shift = along * (cos - 1.) + y * sin;
            (x + dx * shift, y * cos - along * sin, z + dz * shift)
        } else {
            (x, y, z)
        };
        [
            self.center[0] + c * x + s * z,
            self.center[1] + y,
            self.center[2] - s * x + c * z,
        ]
    }

    fn blocked(&self, solid: &impl Fn([f32; 3]) -> bool) -> bool {
        let rotation = self.angle.sin_cos();
        self.corners
            .iter()
            .any(|&p| solid(self.transform(p, rotation)))
    }

    pub fn collision(&mut self) -> Option<([f32; 3], f32)> {
        self.hit.take().map(|p| (p, self.rate * self.height))
    }
    // Integrate a uniform rod about its foot, sampling the moving facade.
    // One impact per step lets the world fracture the struck wall before retrying.
    fn topple(&mut self, dt: f32, solid: &impl Fn([f32; 3]) -> bool) {
        self.spin = 0.;
        let old = self.tilt;
        self.rate += 14.715 / self.height * old.sin() * dt;
        let next = (old + self.rate * dt).min(std::f32::consts::FRAC_PI_2);
        let steps = ((next - old) * self.height / 0.095).ceil().max(1.) as usize;
        for j in 1..=steps {
            let prev = self.tilt;
            let start = self.center;
            self.tilt = old + (next - old) * j as f32 / steps as f32;
            let (s, c) = self.tilt.sin_cos();
            let [dx, dz] = self.fall;
            let advance = self.floor * (s - prev.sin());
            self.center[0] += dx * advance;
            self.center[2] += dz * advance;
            self.center[1] += self.floor * (c - prev.cos()) + self.radius * 0.7 * (s - prev.sin());
            let mut base = f32::INFINITY;
            let mut contact = None;
            for group in self.corners.chunks_exact(8) {
                let p = group[0].map(|v| v + 0.099);
                let q = self.transform(p, (0., 1.));
                base = base.min(q[1] - HALF);
                if p[1] + self.floor > self.radius
                    && solid(q)
                    && contact.is_none_or(|r: [f32; 3]| q[1] < r[1])
                {
                    contact = Some(q);
                }
            }
            self.center[1] -= base.min(0.);
            if let Some(q) = contact {
                self.center = start;
                self.tilt = prev;
                if self.impacts < 5 {
                    self.impacts += 1;
                    self.hit = Some(q);
                    self.rate *= 0.85;
                    return;
                }
                self.landing = self.height * self.rate;
                self.rate = 0.;
                break;
            }
        }
        if self.tilt >= std::f32::consts::FRAC_PI_2 || self.rate == 0. {
            self.landing = self.landing.max(self.height * self.rate);
            self.rate = 0.;
            self.floor = self
                .corners
                .iter()
                .map(|&v| self.center[1] - self.transform(v, (0., 1.))[1])
                .fold(HALF, f32::max);
            self.radius = self.height;
            self.velocity = [0.; 3];
        }
    }
    pub fn step(&mut self, mut dt: f32, solid: impl Fn([f32; 3]) -> bool) -> bool {
        if self.rate > 0. {
            self.topple(dt, &solid);
            return false;
        }
        while dt > 0.0 && !self.asleep {
            // Bound travel at the outermost corner to half a voxel.
            let [vx, vy, vz] = self.velocity;
            let speed = vx.hypot(vz).hypot(vy) + self.radius * self.spin.abs();
            let h = dt.min(1.0 / 60.0).min(HALF / (speed + 0.2));
            dt -= h;
            self.velocity[1] -= 9.81 * h;
            let start = self.center;
            let angle = self.angle;
            self.center = std::array::from_fn(|i| start[i] + self.velocity[i] * h);
            self.angle += self.spin * h;
            let mut supported = self.center[1] <= self.floor && self.velocity[1] <= 0.0;
            self.center[1] = self.center[1].max(self.floor);
            if self.blocked(&solid) {
                // Retry separately so a wall doesn't cancel falling or sliding.
                let end = self.center;
                self.center = start;
                if self.blocked(&solid) {
                    self.angle = angle;
                    self.spin *= -0.2;
                }
                for i in [0, 2, 1] {
                    if start[i] == end[i] {
                        continue;
                    }
                    self.center[i] = end[i];
                    if self.blocked(&solid) {
                        self.center[i] = start[i];
                        if i == 1 && self.velocity[i] < 0.0 {
                            supported = true;
                            // Resolve the gap before sleeping on a ledge.
                            let mut gap = end[i] - start[i];
                            for _ in 0..6 {
                                gap *= 0.5;
                                let old = self.center[i];
                                self.center[i] += gap;
                                if self.blocked(&solid) {
                                    self.center[i] = old;
                                }
                            }
                        } else {
                            self.velocity[i] *= -0.25;
                        }
                    }
                }
            }
            if supported {
                if self.cells.len() > 64 && self.velocity[1] < -4.5 {
                    self.landing = -self.velocity[1];
                    return false;
                }
                let drag = 1.0 - 12.0 * h;
                self.velocity[0] *= drag;
                self.velocity[2] *= drag;
                self.spin *= drag;
                self.velocity[1] = if self.velocity[1] < -1.0 {
                    -0.28 * self.velocity[1]
                } else {
                    0.0
                };
                self.asleep = self.velocity[1] == 0.0
                    && self.velocity[0].hypot(self.velocity[2]) + self.spin.abs() * self.radius
                        < 0.04;
            }
        }
        self.asleep
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparse_ids_rotate_about_moving_centroid() {
        let p = [[0.9, 1., 0.], [99.; 3], [1.1, 1., 0.], [1., 1., 0.]];
        let mut pair = Chunk::new(vec![2, 0], &p, [0.; 3], 1.);
        let mut single = Chunk::new(vec![3], &p, [0.; 3], 1.);
        assert_eq!(pair.cells, [2, 0]);
        assert_eq!(pair.point(p[0]), p[0]);
        pair.step(0.1, |_| false);
        single.step(0.1, |_| false);
        let mid = pair.point(p[3]);
        assert!(mid[0] > 1. && single.point(p[3])[0] > mid[0]);
        let (s, c) = pair.yaw().sin_cos();
        assert!(s.abs() > 0.01);
        let a = pair.point(p[0]);
        let b = pair.point(p[2]);
        assert!((b[0] - a[0] - 0.2 * c).abs() < 1e-5);
        assert!((b[2] - a[2] + 0.2 * s).abs() < 1e-5);
        for i in 0..3 {
            assert!((a[i] + b[i] - 2. * mid[i]).abs() < 1e-5);
        }
    }

    #[test]
    fn lowest_cube_bounces_then_stays_asleep() {
        let p = [[0., 0.1, 0.], [0., 0.3, 0.]];
        let mut body = Chunk::new(vec![0, 1], &p, [-1., 0., 0.], 1.);
        let mut bounced = false;
        let mut falling = false;
        for _ in 0..300 {
            let done = body.step(1. / 60., |_| false);
            assert!(body.point(p[0])[1] >= HALF - 1e-5);
            bounced |= falling && body.velocity[1] > 0.;
            falling |= body.velocity[1] < 0.;
            if done {
                break;
            }
        }
        assert!(bounced);
        let rest = body.point(p[0]);
        assert!((rest[1] - HALF).abs() < 1e-5);
        assert!(body.step(1., |_| panic!("sleeping chunk queried solids")));
        assert_eq!(rest, body.point(p[0]));
    }

    #[test]
    fn fast_chunk_hits_thin_wall_and_rests_on_shelf() {
        let p = [0., 1., 0.];
        let mut body = Chunk::new(vec![0], &[p], [-0.2, 1., 0.], 1.6);
        let solid = |[x, y, _]: [f32; 3]| (0.4..0.6).contains(&x) || (0.2..0.4).contains(&y);
        body.step(0.25, solid);
        assert!(body.point(p)[0] < 0.3 && body.velocity[0] < 0.);
        assert!(body.step(5., solid));
        assert!((body.point(p)[1] - 0.5).abs() < 0.002);
    }
}
