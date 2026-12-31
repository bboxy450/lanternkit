// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
pub struct Orb {
    pub pos: [f32; 3],
    pub el: u8,
    pub player: bool,
    pub radius: f32,
    pub power: f32,
    pub start: [f32; 3],
    pub target: [f32; 3],
    elapsed: f32,
    duration: f32,
}

impl Orb {
    pub fn new(start: [f32; 3], target: [f32; 3], charge: f32) -> Self {
        let charge = charge.clamp(0.0, 1.0);
        let distance = (0..3)
            .map(|i| (target[i] - start[i]).powi(2))
            .sum::<f32>()
            .sqrt();
        Self {
            el: 0,
            player: false,
            pos: start,
            radius: 1.6 + 2.2 * charge,
            power: 1.0 + 0.6 * charge,
            start,
            target,
            elapsed: 0.0,
            duration: distance / 20.0,
        }
    }

    fn at(&self, t: f32) -> [f32; 3] {
        if t >= self.duration {
            return self.target;
        }
        let u = t / self.duration;
        let mut p: [f32; 3] =
            std::array::from_fn(|i| self.start[i] + (self.target[i] - self.start[i]) * u);
        if self.el != 1 && self.el != 6 {
            p[1] += 4.9 * t * (self.duration - t);
        }
        p
    }

    pub fn step(&mut self, dt: f32, solid: impl Fn([f32; 3]) -> bool) -> Option<[f32; 3]> {
        if self.pos[1] < 0.0 || solid(self.pos) {
            self.pos[1] = 0.0_f32.max(self.pos[1]);
            return Some(self.pos);
        }
        let dt = if self.el == 1 { self.duration } else { dt };
        let end = (self.elapsed + dt.max(0.0)).min(self.duration);
        let span = end - self.elapsed;
        // Bound arc speed by chord speed plus maximum vertical correction.
        // Sample at most a quarter of a 0.2 m voxel apart.
        let steps = ((20.0 + 4.9 * self.duration) * span / 0.05).ceil() as usize;
        for i in 1..=steps {
            let t = if i == steps {
                end
            } else {
                self.elapsed + span * (i as f32 / steps as f32)
            };
            let prev = self.pos;
            self.pos = self.at(t);
            if self.pos[1] < 0.0 {
                let u = prev[1] / (prev[1] - self.pos[1]);
                for j in [0, 2] {
                    self.pos[j] = prev[j] + u * (self.pos[j] - prev[j]);
                }
                self.pos[1] = 0.0;
                return Some(self.pos);
            }
            if solid(self.pos) {
                return Some(self.pos);
            }
        }
        self.elapsed = end;
        (end == self.duration).then_some(self.pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charge_scales_blast() {
        for (charge, radius, power) in [(0., 1.6, 1.), (0.5, 2.7, 1.3), (1., 3.8, 1.6)] {
            let orb = Orb::new([0.; 3], [1.; 3], charge);
            assert!((orb.radius - radius).abs() < 1e-6);
            assert!((orb.power - power).abs() < 1e-6);
        }
    }

    #[test]
    fn arc_reaches_aim_in_one_second() {
        let target = [12., 2., 16.];
        let mut orb = Orb::new([0., 2., 0.], target, 0.);
        assert_eq!(orb.step(0.5, |_| false), None);
        assert_eq!([orb.pos[0], orb.pos[2]], [6., 8.]);
        assert!(orb.pos[1] > 2.);
        assert_eq!(orb.step(0.5, |_| false), Some(target));
        assert_eq!(
            Orb::new(target, target, 1.).step(0., |_| false),
            Some(target)
        );
    }

    #[test]
    fn ground_level_launch_can_rise() {
        let mut orb = Orb::new([0.; 3], [10., 0., 0.], 0.);
        assert_eq!(orb.step(0.25, |_| false), None);
        assert!(orb.pos[1] > 0.);
        assert_eq!(orb.step(1., |_| false), Some([10., 0., 0.]));
    }

    #[test]
    fn long_frame_hits_first_voxel() {
        let mut orb = Orb::new([0., 2., 0.], [20., 2., 0.], 1.);
        let wall = |[x, _, _]: [f32; 3]| (3.2..3.4).contains(&x) || x >= 8.;
        let hit = orb.step(2., wall).unwrap();
        assert!((3.2..3.4).contains(&hit[0]));
        assert_eq!(orb.pos, hit);
    }

    #[test]
    fn ground_precedes_buried_target() {
        let mut orb = Orb::new([0., 2., 0.], [10., -2., 0.], 0.);
        let hit = orb.step(1., |_| false).unwrap();
        assert_eq!(hit[1], 0.);
        assert!((5.0..10.).contains(&hit[0]));
    }
}
