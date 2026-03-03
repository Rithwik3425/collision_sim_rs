use ::rand::RngExt;
use macroquad::prelude::*;

use crate::body::Object;

pub async fn simulate(balls: &mut Vec<Object>) {
    let mut rng = ::rand::rng();

    loop {
        let dt = get_frame_time();

        // handle mouse click
        if is_mouse_button_pressed(MouseButton::Left) {
            // Fixed size
            let radius = 30.0;
            let mass = 10.0;

            // Random velocity magnitude between 100 and 500
            let vel_magnitude = rng.random_range(100.0..500.0);

            // Random direction (full 360 degrees)
            let angle = rng.random_range(0.0..std::f32::consts::TAU);
            let vx = vel_magnitude * angle.cos();
            let vy = vel_magnitude * angle.sin();

            // Fixed color
            let color = WHITE;

            let (mx, my) = mouse_position();
            let new_ball = Object::new(Vec2::new(mx, my), Vec2::new(vx, vy), mass, radius, color);
            balls.push(new_ball);
        }

        // update physics
        for ball in &mut *balls {
            ball.apply_gravity(dt);
            ball.draw(None);
            ball.check_bounds(screen_width(), screen_height());
        }

        // resolve collisions
        for i in 0..balls.len() {
            for j in i + 1..balls.len() {
                let (left, right) = balls.split_at_mut(j);
                let a = &mut left[i];
                let b = &mut right[0];
                Object::resolve_collision(a, b);
            }
        }

        // next frame
        next_frame().await;
    }
}
