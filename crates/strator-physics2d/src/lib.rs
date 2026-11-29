use glam::Vec2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub center: Vec2,
    pub half: Vec2,
}

impl Aabb {
    pub fn new(center: Vec2, size: Vec2) -> Self {
        Self {
            center,
            half: size.abs() * 0.5,
        }
    }

    pub fn min(&self) -> Vec2 {
        self.center - self.half
    }

    pub fn max(&self) -> Vec2 {
        self.center + self.half
    }

    pub fn overlaps(&self, other: &Aabb) -> bool {
        let d = (self.center - other.center).abs();
        let reach = self.half + other.half;
        d.x < reach.x && d.y < reach.y
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    pub gravity: f32,
    pub speed: f32,
    pub jump_speed: f32,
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
            max_fall: jump_speed.max(600.0) * 1.6,
            ground_accel: speed * 12.0,
            air_accel: speed * 6.0,
            jump_cut: 3.0,
            coyote_time: 0.1,
            jump_buffer: 0.12,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    pub axis: f32,
    pub jump_pressed: bool,
    pub jump_held: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub aabb: Aabb,
    pub velocity: Vec2,
    pub grounded: bool,
    since_ground: f32,
    since_jump_press: f32,
}

impl Body {
    pub fn new(center: Vec2, size: Vec2) -> Self {
        Self {
            aabb: Aabb::new(center, size),
            velocity: Vec2::ZERO,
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

        let target = input.axis.clamp(-1.0, 1.0) * params.speed;
        let accel = if self.grounded {
            params.ground_accel
        } else {
            params.air_accel
        };
        self.velocity.x = approach(self.velocity.x, target, accel * dt);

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

        let motion = self.velocity * dt;
        let limit = (self.aabb.half.min_element() * 0.9).max(0.5);
        let steps = (motion.abs().max_element() / limit).ceil().clamp(1.0, 64.0) as u32;
        let part = motion / steps as f32;
        self.grounded = false;
        for _ in 0..steps {
            self.move_axis(solids, Vec2::new(part.x, 0.0));
            self.move_axis(solids, Vec2::new(0.0, part.y));
        }
    }

    fn move_axis(&mut self, solids: &[Aabb], delta: Vec2) {
        if delta == Vec2::ZERO {
            return;
        }
        self.aabb.center += delta;
        for solid in solids {
            if !self.aabb.overlaps(solid) {
                continue;
            }
            if delta.x > 0.0 {
                self.aabb.center.x = solid.min().x - self.aabb.half.x;
                self.velocity.x = self.velocity.x.min(0.0);
            } else if delta.x < 0.0 {
                self.aabb.center.x = solid.max().x + self.aabb.half.x;
                self.velocity.x = self.velocity.x.max(0.0);
            } else if delta.y < 0.0 {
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

fn approach(current: f32, target: f32, max_delta: f32) -> f32 {
    if current < target {
        (current + max_delta).min(target)
    } else {
        (current - max_delta).max(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 120.0;

    fn ground() -> Aabb {
        Aabb::new(Vec2::new(0.0, -50.0), Vec2::new(1000.0, 100.0))
    }

    fn params() -> Params {
        Params::new(2000.0, 300.0, 700.0)
    }

    fn run(body: &mut Body, solids: &[Aabb], input: Input, seconds: f32) {
        for _ in 0..(seconds / DT) as u32 {
            body.step(solids, input, &params(), DT);
        }
    }

    fn landed() -> Body {
        let mut body = Body::new(Vec2::new(0.0, 100.0), Vec2::splat(32.0));
        run(&mut body, &[ground()], Input::default(), 1.0);
        body
    }

    #[test]
    fn falls_and_rests_on_the_ground() {
        let body = landed();
        assert!(body.grounded);
        assert!((body.aabb.min().y - 0.0).abs() < 1e-3);
        assert_eq!(body.velocity.y, 0.0);
    }

    #[test]
    fn jumps_from_the_ground() {
        let mut body = landed();
        let held = Input {
            jump_pressed: true,
            jump_held: true,
            axis: 0.0,
        };
        body.step(&[ground()], held, &params(), DT);
        let held = Input {
            jump_pressed: false,
            ..held
        };
        run(&mut body, &[ground()], held, 0.2);
        assert!(body.aabb.min().y > 50.0);
        assert!(!body.grounded);
    }

    #[test]
    fn short_press_jumps_lower_than_held_press() {
        let peak = |hold: f32| {
            let mut body = landed();
            let mut top: f32 = 0.0;
            let mut t = 0.0;
            for i in 0..240 {
                let input = Input {
                    axis: 0.0,
                    jump_pressed: i == 0,
                    jump_held: t < hold,
                };
                body.step(&[ground()], input, &params(), DT);
                top = top.max(body.aabb.min().y);
                t += DT;
            }
            top
        };
        assert!(peak(0.05) < peak(1.0));
    }

    #[test]
    fn cannot_jump_in_the_air() {
        let mut body = Body::new(Vec2::new(0.0, 500.0), Vec2::splat(32.0));
        run(&mut body, &[ground()], Input::default(), 0.3);
        let vy = body.velocity.y;
        body.step(
            &[ground()],
            Input {
                jump_pressed: true,
                jump_held: true,
                axis: 0.0,
            },
            &params(),
            DT,
        );
        assert!(body.velocity.y < vy + 1.0);
    }

    #[test]
    fn walls_stop_horizontal_motion() {
        let wall = Aabb::new(Vec2::new(100.0, 100.0), Vec2::new(20.0, 200.0));
        let mut body = landed();
        run(
            &mut body,
            &[ground(), wall],
            Input {
                axis: 1.0,
                ..Default::default()
            },
            2.0,
        );
        assert!((body.aabb.max().x - wall.min().x).abs() < 1e-3);
    }

    #[test]
    fn fast_bodies_do_not_tunnel_through_thin_floors() {
        let floor = Aabb::new(Vec2::ZERO, Vec2::new(1000.0, 2.0));
        let mut body = Body::new(Vec2::new(0.0, 5000.0), Vec2::splat(32.0));
        let mut fast = params();
        fast.max_fall = 20000.0;
        for _ in 0..600 {
            body.step(&[floor], Input::default(), &fast, DT);
        }
        assert!(body.grounded);
        assert!(body.aabb.min().y >= floor.max().y - 1e-3);
    }
}
