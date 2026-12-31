// Wild Wreck • Keep this notice and credit Lanternkit on reuse.
// https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
use rapier2d::prelude::*;

pub struct Part {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub angle: f32,
    pub kind: u8,
}

struct Piece {
    body: RigidBodyHandle,
    start: Vector,
    w: f32,
    h: f32,
    kind: u8,
    displaced: bool,
}

pub struct Sim {
    pub x: f32,
    pub y: f32,
    pub damage: u32,
    world: PhysicsWorld,
    pieces: Vec<Piece>,
    runner: RigidBodyHandle,
    stride: f32,
    cooldown: u8,
    stuck: u8,
}

impl Sim {
    pub fn new() -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = Vector::ZERO;
        world.integration_parameters.dt = 1. / 60.;
        world.integration_parameters.num_solver_iterations = 8;
        for (x, y, w, h) in [
            (32., -1., 68., 2.),
            (-1., 12., 2., 24.),
            (65., 12., 2., 24.),
            (32., 25., 68., 2.),
        ] {
            world
                .colliders
                .insert(ColliderBuilder::cuboid(w / 2., h / 2.).translation(Vector::new(x, y)));
        }
        let (runner, _) = world.insert(
            RigidBodyBuilder::dynamic()
                .translation(Vector::new(4., 1.))
                .ccd_enabled(true),
            ColliderBuilder::capsule_y(0.55, 0.45)
                .mass(6.)
                .friction(0.1),
        );
        let mut sim = Self {
            x: 4.,
            y: 1.,
            damage: 0,
            world,
            pieces: vec![],
            runner,
            stride: 0.,
            cooldown: 0,
            stuck: 0,
        };
        // Left edge, bays, wall courses and main material.
        for (left, bays, rows, kind) in [
            (9., 4, 3, 0),
            (18., 3, 5, 3),
            (26., 5, 4, 1),
            (37., 4, 6, 0),
            (46., 3, 3, 1),
            (54., 4, 5, 3),
        ] {
            sim.house(left, bays, rows, kind);
        }
        // Build contact islands before the stacks take their weight.
        sim.world.step();
        sim.world.gravity.y = -24.;
        sim
    }

    fn piece(&mut self, x: f32, y: f32, w: f32, h: f32, kind: u8) -> RigidBodyHandle {
        let start = Vector::new(x, y);
        let (body, _) = self.world.insert(
            RigidBodyBuilder::dynamic()
                .translation(start)
                .angular_damping(0.4)
                .ccd_enabled(true),
            ColliderBuilder::cuboid(w / 2., h / 2.)
                .density([1., 0.55, 0.7, 1.5, 0.3][kind as usize])
                .friction(0.65),
        );
        self.pieces.push(Piece {
            body,
            start,
            w,
            h,
            kind,
            displaced: false,
        });
        body
    }

    fn house(&mut self, left: f32, bays: usize, rows: usize, kind: u8) {
        let width = bays as f32 * 1.5;
        let mid = left + width / 2.;
        let top = rows as f32;
        let beam = self.piece(mid, top + 0.25, width, 0.5, 1);
        for col in 0..bays {
            let x = left + 1.5 * col as f32 + 0.75;
            let end = col == 0 || col + 1 == bays;
            for row in 0..rows {
                if col == 1 && row < 2 {
                    continue;
                }
                // Span the door and its two piers with one supported lintel.
                if row == 2 && (col == 0 || col == 2) {
                    continue;
                }
                let material = if row == 0 {
                    3
                } else if !end && row % 3 == 1 {
                    4
                } else {
                    kind
                };
                let block = if col == 1 && row == 2 {
                    self.piece(x, 2.5, 4.5, 1., 1)
                } else {
                    self.piece(x, row as f32 + 0.5, 1.5, 1., material)
                };
                if (end || (rows == 3 && col == 1)) && row + 1 == rows {
                    let joint = FixedJointBuilder::new()
                        .local_anchor1(Vector::new(x - mid, -0.25))
                        .local_anchor2(Vector::new(0., 0.5))
                        .contacts_enabled(false);
                    self.world.impulse_joints.insert(beam, block, joint, false);
                }
            }
        }
        for tier in 0..bays {
            let n = bays - tier;
            for i in 0..n {
                let x = mid + (i as f32 - (n - 1) as f32 / 2.) * 1.5;
                self.piece(x, top + 0.8 + tier as f32 * 0.6, 1.5, 0.6, 2);
            }
        }
    }

    pub fn tick(&mut self, dir: f32, jump: bool, smash: bool) {
        let dir = dir.clamp(-1., 1.);
        let foot = self.world.bodies[self.runner].colliders()[0];
        let grounded = self.world.contact_pairs_with(foot).any(|p| {
            let up = if p.collider1 == foot { -1. } else { 1. };
            p.manifolds()
                .iter()
                .any(|m| m.data.normal.y * up > 0.45 && !m.data.solver_contacts.is_empty())
        });
        let player = &mut self.world.bodies[self.runner];
        // A damped balance spring lets the capsule recoil and right itself after impact.
        let lean = -0.24 * dir + self.stride.sin() * 0.11 * dir.abs();
        let error = lean - player.rotation().angle();
        player.set_angvel(
            (player.angvel() * 0.82 + error.sin() * 3.6).clamp(-9., 9.),
            true,
        );
        let mut v = player.linvel();
        v.x += (dir * 8. - v.x).clamp(-1., 1.);
        if jump && (grounded || self.y <= 1.01) && v.y <= 1. {
            v.y = 12.;
        }
        self.cooldown = self.cooldown.saturating_sub(1);
        if smash && self.cooldown == 0 {
            self.cooldown = 20;
            v.x = dir * 15.;
            let center = player.translation() + Vector::new(dir * 0.65, 0.);
            for piece in &self.pieces {
                let body = &mut self.world.bodies[piece.body];
                let delta = body.translation() - center;
                let reach = 1. - delta.length() / 2.7;
                if reach > 0. {
                    body.apply_impulse((delta + Vector::new(dir, 1.5)) * reach * 10., true);
                }
            }
        }
        self.world.bodies[self.runner].set_linvel(v, true);
        self.world.step();
        let broken: Vec<_> = self
            .world
            .impulse_joints()
            .filter(|(_, j)| j.impulses[0].abs() + j.impulses[1].abs() > 1.5)
            .map(|(id, _)| id)
            .collect();
        for id in broken {
            self.world.remove_impulse_joint(id);
        }
        for piece in &mut self.pieces {
            let body = &self.world.bodies[piece.body];
            if !piece.displaced && (body.translation() - piece.start).length() > 0.5 {
                piece.displaced = true;
                self.damage += 1;
            }
        }
        let player = &mut self.world.bodies[self.runner];
        let dx = player.translation().x - self.x;
        self.stride += dx * 2.4;
        self.stuck = if dir.abs() > 0.5 && dx * dir < 0.01 && (0.6..63.4).contains(&self.x) {
            self.stuck + 1
        } else {
            0
        };
        if self.stuck >= 55 {
            // Vault over a jam, still colliding with everything overhead.
            player.apply_impulse(Vector::new(0., 150.), true);
            self.stuck = 0;
        }
        self.x = player.translation().x;
        self.y = player.translation().y;
    }

    pub fn shockwave(&self) -> Option<f32> {
        (self.cooldown > 8).then(|| (20 - self.cooldown) as f32 / 12.)
    }

    pub fn parts(&self) -> Vec<Part> {
        let mut parts = Vec::with_capacity(self.pieces.len() + 6);
        for p in &self.pieces {
            let b = &self.world.bodies[p.body];
            parts.push(Part {
                x: b.translation().x,
                y: b.translation().y,
                w: p.w,
                h: p.h,
                angle: b.rotation().angle(),
                kind: p.kind,
            });
        }
        let v = self.world.bodies[self.runner].linvel();
        let swing = self.stride.sin() * v.x.abs().min(8.) * 0.1;
        let lean = self.world.bodies[self.runner].rotation().angle();
        for side in [-1., 1.] {
            for (offset, level, angle) in [(0.15, -0.63, swing), (0.41, 0.08, -swing)] {
                parts.push(Part {
                    x: self.x + side * (offset + angle * 0.26),
                    y: self.y + level,
                    w: 0.23,
                    h: 0.72,
                    angle: side * angle,
                    kind: 7,
                });
            }
        }
        parts.push(Part {
            x: self.x,
            y: self.y + 0.06,
            w: 0.66,
            h: 0.86,
            angle: lean,
            kind: 5,
        });
        parts.push(Part {
            x: self.x - lean * 0.6,
            y: self.y + 0.73,
            w: 0.55,
            h: 0.54,
            angle: lean,
            kind: 6,
        });
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn village_sleeps_until_hit() {
        let mut s = Sim::new();
        assert_eq!(s.x, 4.);
        for p in s.parts().iter().filter(|p| p.kind < 5) {
            assert!(p.x - p.w / 2. >= 9. && p.y + p.h / 2. <= 10.);
        }
        for _ in 0..300 {
            s.tick(0., false, false);
            for p in &s.pieces {
                let pos = s.world.bodies[p.body].translation();
                assert!((pos - p.start).length() < 0.15, "{:?} {:?}", p.start, pos);
            }
        }
        assert_eq!(s.damage, 0);
        assert_eq!(s.world.impulse_joints().count(), 11);
        assert!(
            s.pieces
                .iter()
                .all(|p| s.world.bodies[p.body].is_sleeping())
        );
        assert!((s.y - 1.).abs() < 0.02);
    }

    #[test]
    fn impact_breaks_beam_and_drops_distant_roof() {
        let mut s = Sim::new();
        let joints = s.world.impulse_joints().count();
        for _ in 0..60 {
            s.tick(1., false, true);
        }
        for _ in 0..180 {
            s.tick(0., false, false);
        }
        assert!(s.world.impulse_joints().count() < joints);
        assert!(s.damage >= 5);
        assert!(s.pieces.iter().any(|p| p.kind == 2
            && p.start.y > 5.
            && p.start.x >= 12.
            && p.start.x < 15.
            && p.displaced));
    }

    #[test]
    fn runner_leans_and_rights_itself() {
        let mut s = Sim::new();
        for _ in 0..15 {
            s.tick(1., false, false);
        }
        assert!(s.world.bodies[s.runner].rotation().angle().abs() > 0.05);
        for _ in 0..150 {
            s.tick(0., false, false);
        }
        assert!(s.world.bodies[s.runner].rotation().angle().abs() < 0.05);
    }

    #[test]
    fn runner_jumps_and_recovers_under_load() {
        let mut s = Sim::new();
        for _ in 0..15 {
            s.tick(1., true, false);
        }
        assert!(s.y > 3.);
        s.world
            .colliders
            .insert(ColliderBuilder::cuboid(0.5, 5.).translation(Vector::new(7., 5.)));
        for _ in 0..140 {
            let y = s.y;
            s.tick(1., false, false);
            assert!((s.y - y).abs() < 0.75, "recovery teleported");
        }
        assert!(s.x > 7.5);
    }

    #[test]
    fn sustained_smashing_stays_finite_and_bounded() {
        let mut s = Sim::new();
        let mut far: f32 = 0.;
        for i in 0..900 {
            let before = s.damage;
            s.tick(if i < 550 { 1. } else { -1. }, i % 85 < 20, true);
            far = far.max(s.x);
            assert!(s.damage >= before && s.damage <= s.pieces.len() as u32);
            for p in s.parts() {
                assert!(
                    (-0.3..64.3).contains(&p.x) && (0.0..24.).contains(&p.y) && p.angle.is_finite(),
                    "{} {} {} {}",
                    i,
                    p.kind,
                    p.x,
                    p.y
                );
            }
        }
        assert!(far > 50. && s.x < far - 10., "{far} {}", s.x);
    }
}
