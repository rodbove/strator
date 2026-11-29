mod path;

pub use path::{Grid, find_path};

use glam::{Vec2, Vec3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub center: Vec3,
    pub half: Vec3,
}

impl Aabb {
    pub fn new(center: Vec3, size: Vec3) -> Self {
        Self {
            center,
            half: size.abs() * 0.5,
        }
    }

    pub fn from_min_max(min: Vec3, max: Vec3) -> Self {
        Self {
            center: (min + max) * 0.5,
            half: (max - min).abs() * 0.5,
        }
    }

    pub fn min(&self) -> Vec3 {
        self.center - self.half
    }

    pub fn max(&self) -> Vec3 {
        self.center + self.half
    }

    pub fn overlaps(&self, other: &Aabb) -> bool {
        let d = (self.center - other.center).abs();
        let reach = self.half + other.half;
        d.x < reach.x && d.y < reach.y && d.z < reach.z
    }

    pub fn ray_hit(&self, origin: Vec3, direction: Vec3) -> Option<f32> {
        let inv = direction.recip();
        let t1 = (self.min() - origin) * inv;
        let t2 = (self.max() - origin) * inv;
        let near = t1.min(t2).max_element();
        let far = t1.max(t2).min_element();
        (far >= near.max(0.0)).then_some(near.max(0.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    pub gravity: f32,
    pub speed: f32,
    pub jump_speed: f32,
    pub step_height: f32,
    pub max_fall: f32,
    pub ground_accel: f32,
    pub air_accel: f32,
    pub jump_cut: f32,
    pub coyote_time: f32,
    pub jump_buffer: f32,
}

impl Params {
    pub fn new(gravity: f32, speed: f32, jump_speed: f32) -> Self {
        Self {
            gravity,
            speed,
            jump_speed,
            step_height: 0.55,
            max_fall: 30.0,
            ground_accel: speed * 12.0,
            air_accel: speed * 5.0,
            jump_cut: 2.5,
            coyote_time: 0.1,
            jump_buffer: 0.12,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    pub direction: Vec2,
    pub jump_pressed: bool,
    pub jump_held: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub aabb: Aabb,
    pub velocity: Vec3,
    pub grounded: bool,
    since_ground: f32,
    since_jump_press: f32,
}

impl Body {
    pub fn new(center: Vec3, size: Vec3) -> Self {
        Self {
            aabb: Aabb::new(center, size),
            velocity: Vec3::ZERO,
            grounded: false,
            since_ground: f32::INFINITY,
            since_jump_press: f32::INFINITY,
        }
    }

    pub fn step(&mut self, solids: &[Aabb], input: Input, params: &Params, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        self.since_ground = if self.grounded {
            0.0
        } else {
            self.since_ground + dt
        };
        self.since_jump_press = if input.jump_pressed {
            0.0
        } else {
            self.since_jump_press + dt
        };

        let direction = input.direction.clamp_length_max(1.0);
        let target = direction * params.speed;
        let accel = if self.grounded {
            params.ground_accel
        } else {
            params.air_accel
        };
        let current = Vec2::new(self.velocity.x, self.velocity.z);
        let delta = target - current;
        let change = delta.clamp_length_max(accel * dt);
        self.velocity.x += change.x;
        self.velocity.z += change.y;

        if self.since_jump_press <= params.jump_buffer && self.since_ground <= params.coyote_time {
            self.velocity.y = params.jump_speed;
            self.since_jump_press = f32::INFINITY;
            self.since_ground = f32::INFINITY;
            self.grounded = false;
        }

        let mut gravity = params.gravity;
        if self.velocity.y > 0.0 && !input.jump_held {
            gravity *= params.jump_cut;
        }
        self.velocity.y = (self.velocity.y - gravity * dt).max(-params.max_fall);

        let was_grounded = self.grounded;
        let motion = self.velocity * dt;
        let limit = (self.aabb.half.min_element() * 0.9).max(0.01);
        let steps = (motion.abs().max_element() / limit).ceil().clamp(1.0, 64.0) as u32;
        let part = motion / steps as f32;
        self.grounded = false;
        for _ in 0..steps {
            let step_up = if was_grounded {
                params.step_height
            } else {
                0.0
            };
            self.move_horizontal(solids, Vec3::new(part.x, 0.0, 0.0), step_up);
            self.move_horizontal(solids, Vec3::new(0.0, 0.0, part.z), step_up);
            self.move_vertical(solids, part.y);
        }
    }

    fn blocked(&self, solids: &[Aabb], aabb: &Aabb) -> bool {
        let _ = self;
        solids.iter().any(|s| aabb.overlaps(s))
    }

    fn move_horizontal(&mut self, solids: &[Aabb], delta: Vec3, step_up: f32) {
        if delta == Vec3::ZERO {
            return;
        }
        let mut moved = self.aabb;
        moved.center += delta;
        if !self.blocked(solids, &moved) {
            self.aabb = moved;
            return;
        }
        if step_up > 0.0 {
            let mut raised = moved;
            raised.center.y += step_up;
            let mut lift = self.aabb;
            lift.center.y += step_up;
            if !self.blocked(solids, &raised) && !self.blocked(solids, &lift) {
                self.aabb = raised;
                self.settle(solids, step_up);
                return;
            }
        }
        for solid in solids {
            if !moved.overlaps(solid) {
                continue;
            }
            if delta.x > 0.0 {
                moved.center.x = solid.min().x - moved.half.x;
                self.velocity.x = self.velocity.x.min(0.0);
            } else if delta.x < 0.0 {
                moved.center.x = solid.max().x + moved.half.x;
                self.velocity.x = self.velocity.x.max(0.0);
            } else if delta.z > 0.0 {
                moved.center.z = solid.min().z - moved.half.z;
                self.velocity.z = self.velocity.z.min(0.0);
            } else {
                moved.center.z = solid.max().z + moved.half.z;
                self.velocity.z = self.velocity.z.max(0.0);
            }
        }
        self.aabb = moved;
    }

    fn settle(&mut self, solids: &[Aabb], max_drop: f32) {
        let mut probe = self.aabb;
        probe.center.y -= max_drop;
        let floor = solids
            .iter()
            .filter(|s| {
                let mut column = probe;
                column.half.y += max_drop * 0.5;
                column.center.y += max_drop * 0.5;
                column.overlaps(s)
            })
            .map(|s| s.max().y)
            .fold(f32::NEG_INFINITY, f32::max);
        if floor.is_finite() {
            self.aabb.center.y = floor + self.aabb.half.y;
            self.velocity.y = self.velocity.y.max(0.0);
            self.grounded = true;
        }
    }

    fn move_vertical(&mut self, solids: &[Aabb], dy: f32) {
        if dy == 0.0 {
            return;
        }
        self.aabb.center.y += dy;
        for solid in solids {
            if !self.aabb.overlaps(solid) {
                continue;
            }
            if dy < 0.0 {
                self.aabb.center.y = solid.max().y + self.aabb.half.y;
                self.velocity.y = self.velocity.y.max(0.0);
                self.grounded = true;
            } else {
                self.aabb.center.y = solid.min().y - self.aabb.half.y;
                self.velocity.y = self.velocity.y.min(0.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 120.0;
    const SIZE: Vec3 = Vec3::new(0.5, 1.8, 0.5);

    fn floor() -> Aabb {
        Aabb::from_min_max(Vec3::new(-10.0, -0.5, -10.0), Vec3::new(10.0, 0.0, 10.0))
    }

    fn params() -> Params {
        Params::new(25.0, 4.0, 9.0)
    }

    fn run(body: &mut Body, solids: &[Aabb], input: Input, seconds: f32) {
        for _ in 0..(seconds / DT) as u32 {
            body.step(solids, input, &params(), DT);
        }
    }

    fn landed(solids: &[Aabb]) -> Body {
        let mut body = Body::new(Vec3::new(0.0, 2.0, 0.0), SIZE);
        run(&mut body, solids, Input::default(), 1.0);
        body
    }

    fn walk(x: f32, z: f32) -> Input {
        Input {
            direction: Vec2::new(x, z),
            ..Default::default()
        }
    }

    #[test]
    fn lands_on_the_floor() {
        let body = landed(&[floor()]);
        assert!(body.grounded);
        assert!(body.aabb.min().y.abs() < 1e-3);
    }

    #[test]
    fn walks_in_the_input_direction() {
        let mut body = landed(&[floor()]);
        run(&mut body, &[floor()], walk(0.0, 1.0), 1.0);
        assert!(body.aabb.center.z > 3.0);
        assert!(body.aabb.center.x.abs() < 1e-3);
    }

    #[test]
    fn climbs_low_steps() {
        let step = Aabb::from_min_max(Vec3::new(-2.0, 0.0, 1.0), Vec3::new(2.0, 0.5, 5.0));
        let solids = [floor(), step];
        let mut body = landed(&solids);
        run(&mut body, &solids, walk(0.0, 1.0), 1.0);
        assert!(body.aabb.center.z > 1.5);
        assert!((body.aabb.min().y - 0.5).abs() < 1e-3);
    }

    #[test]
    fn walls_block_movement() {
        let wall = Aabb::from_min_max(Vec3::new(-2.0, 0.0, 1.0), Vec3::new(2.0, 2.0, 1.5));
        let solids = [floor(), wall];
        let mut body = landed(&solids);
        run(&mut body, &solids, walk(0.0, 1.0), 1.0);
        assert!((body.aabb.max().z - 1.0).abs() < 1e-3);
    }

    #[test]
    fn jump_clears_a_wall_of_one_unit() {
        let wall = Aabb::from_min_max(Vec3::new(-2.0, 0.0, 1.0), Vec3::new(2.0, 1.0, 9.0));
        let solids = [floor(), wall];
        let mut body = landed(&solids);
        let jump = Input {
            direction: Vec2::new(0.0, 1.0),
            jump_pressed: true,
            jump_held: true,
        };
        body.step(&solids, jump, &params(), DT);
        let hold = Input {
            jump_pressed: false,
            ..jump
        };
        run(&mut body, &solids, hold, 1.0);
        assert!((body.aabb.min().y - 1.0).abs() < 1e-3);
    }

    #[test]
    fn ray_hits_the_nearest_face() {
        let cube = Aabb::new(Vec3::ZERO, Vec3::ONE);
        let t = cube.ray_hit(Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y).unwrap();
        assert!((t - 4.5).abs() < 1e-4);
        assert!(
            cube.ray_hit(Vec3::new(3.0, 5.0, 0.0), Vec3::NEG_Y)
                .is_none()
        );
    }
}
