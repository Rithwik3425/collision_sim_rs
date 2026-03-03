use macroquad::prelude::*;

pub struct Object {
    pub pos: Vec2,
    pub vel: Vec2,
    pub mass: f32,
    pub radius: f32,
    pub color: Color,
}

impl Object {
    pub fn new(pos: Vec2, vel: Vec2, mass: f32, radius: f32, color: Color) -> Self {
        Self {
            pos,
            vel,
            mass,
            radius,
            color,
        }
    }

    pub fn draw(&self, color: Option<Color>) {
        let color = color.unwrap_or(self.color);
        draw_circle(self.pos.x, self.pos.y, self.radius, color);
    }
}
