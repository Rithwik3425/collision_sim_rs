pub mod body;
pub mod physics;
pub mod simulation;

#[macroquad::main("Collision Sim")]
async fn main() {
    let mut balls = Vec::new();
    simulation::simulate(&mut balls).await;
}
