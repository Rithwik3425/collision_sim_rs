use macroquad::prelude::*;

use crate::body::Object;

pub const GRAVITY: f32 = 980.0;

pub const RESTITUTION: f32 = 1.0;

impl Object {
    pub fn apply_gravity(&mut self, dt: f32) {
        // 1. apply gravity to velocity
        self.vel += Vec2::new(0.0, GRAVITY) * dt;

        // 2. apply velocity to position
        self.pos += self.vel * dt;
    }

    pub fn check_bounds(&mut self, screen_width: f32, screen_height: f32) {
        //floor
        if self.pos.y + self.radius > screen_height {
            self.pos.y = screen_height - self.radius;
            self.vel.y *= -RESTITUTION;
        }

        // ceiling
        if self.pos.y - self.radius < 0.0 {
            self.pos.y = self.radius;
            self.vel.y *= -RESTITUTION;
        }

        // left wall
        if self.pos.x - self.radius < 0.0 {
            self.pos.x = self.radius;
            self.vel.x *= -RESTITUTION;
        }

        // right wall
        if self.pos.x + self.radius > screen_width {
            self.pos.x = screen_width - self.radius;
            self.vel.x *= -RESTITUTION;
        }
    }

    pub fn resolve_collision(a: &mut Object, b: &mut Object) {
        let diff = b.pos - a.pos;
        let distance = diff.length();
        let min_dist = a.radius + b.radius;

        // no collision
        if distance >= min_dist {
            return;
        }

        // push them apart
        let normal = diff / distance;
        let overlap = min_dist - distance;
        a.pos -= normal * (overlap / 2.0);
        b.pos += normal * (overlap / 2.0);

        // exchange velocities along collision axis
        let relative_vel = a.vel - b.vel;
        let vel_along_normal = relative_vel.dot(normal);

        // already moving apart, don't resolve
        if vel_along_normal < 0.0 {
            return;
        }

        let impulse = (2.0 * vel_along_normal) / (a.mass + b.mass);
        a.vel -= impulse * b.mass * normal * RESTITUTION;
        b.vel += impulse * a.mass * normal * RESTITUTION;
    }
}
