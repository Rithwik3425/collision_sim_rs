# 🪐 Gravity Sim — Rust

A 2D gravity simulator built in Rust using [macroquad](https://github.com/not-fl3/macroquad). Spawn balls by clicking, watch them fall, bounce off walls, and collide with each other — with real physics underneath.

![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust) ![macroquad](https://img.shields.io/badge/macroquad-0.4-blue)

---

## ✨ Features

- 🖱️ **Click to spawn** — left click anywhere to drop a ball
- 🎲 **Random velocity** — each ball launches in a random direction with a random speed
- 🌍 **Gravity** — constant downward acceleration affects all balls
- 🧱 **Boundary collisions** — balls bounce off all four walls with energy loss
- 💥 **Ball-to-ball collisions** — mass-aware impulse resolution, balls push each other realistically

---

## 🛠️ Tech Stack

| | |
|---|---|
| Language | Rust (2021 edition) |
| Rendering | [macroquad 0.4](https://macroquad.rs/) |
| Random | [rand 0.8](https://crates.io/crates/rand) |

---

## 🚀 How to Run

### Prerequisites

- [Rust installed](https://rustup.rs/) (stable toolchain)

### Steps

```bash
# Clone the repo
git clone https://github.com/YOUR_USERNAME/gravity_sim_rust
cd gravity_sim_rust

# Run
cargo run
```

That's it. No external dependencies to install manually — Cargo handles everything.

---

## 🎮 Controls

| Input | Action |
|---|---|
| `Left Click` | Spawn a ball at cursor position |
| `Esc` / close window | Quit |

---

## 📁 Project Structure

```
src/
├── main.rs       # Game loop, input handling, rendering
└── body.rs       # Object struct, physics update, collision logic
Cargo.toml        # Dependencies
```

---

## ⚙️ Physics Overview

### Gravity
Constant downward acceleration applied each frame:
```
vel.y += GRAVITY * dt
pos   += vel * dt
```

### Boundary Collision
When a ball hits a wall, its position is clamped and the relevant velocity component is flipped and dampened by a restitution factor:
```
vel.y *= -RESTITUTION   // floor/ceiling
vel.x *= -RESTITUTION   // left/right walls
```

### Ball-to-Ball Collision
Uses impulse-based collision resolution. For each overlapping pair:
1. **Positional correction** — push both balls out of overlap along the collision normal
2. **Impulse exchange** — velocities are updated based on relative velocity along the collision axis and each ball's mass:

```
impulse = (2 * vel_along_normal) / (mass_a + mass_b)
a.vel  -= impulse * mass_b * normal * RESTITUTION
b.vel  += impulse * mass_a * normal * RESTITUTION
```

Heavier balls transfer less velocity — lighter ones get knocked around more.

---

## 🔧 Tunable Constants (`body.rs`)

| Constant | Default | Description |
|---|---|---|
| `GRAVITY` | `980.0` | Downward acceleration (px/s²) |
| `RESTITUTION` | `0.8` | Bounciness (0.0 = dead, 1.0 = elastic) |

---

## 🗺️ Roadmap

- [x] Single ball with gravity + wall bounce
- [x] Multiple balls with click-to-spawn
- [x] Random initial velocity on spawn
- [x] Ball-to-ball collision with mass-aware impulse
- [ ] Gravitational attraction between balls (N-body)
- [ ] 3D simulation

---

## 📚 Concepts Used

- **Symplectic Euler integration** — simple and stable for real-time physics
- **Newton's law of universal gravitation** — F = G·m₁·m₂/r²
- **Impulse-based collision response** — industry standard for game physics
- **Rust borrow checker patterns** — `split_at_mut` for safely mutating two elements of a Vec simultaneously

---

## License

MIT
