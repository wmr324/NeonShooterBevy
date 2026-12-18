# Neon Shooter

A 2D neon survival shooter built with Rust and Bevy.

The player moves through an arena, shoots enemies, collects power-ups, and survives increasingly difficult waves. The project is intended as a learning and portfolio project focused on ECS architecture and game systems in Rust.

## Features

- Top-down 2D arena gameplay
- Mouse aiming and projectile shooting
- Enemy waves with increasing difficulty
- Multiple enemy behaviors:
  - chasing scouts
  - stationary shooting enemies
  - sinusoidal movement
  - strafing enemies
- Health and shield system
- Weapon upgrades:
  - rapid fire
  - spread shot
  - pierce shot
- Heal and shield power-ups
- Score and persistent high score
- Pause screen
- Menu and Game Over screens
- Particle effects and neon visual style
- Explosion and laser sound effects
- Bloom post-processing

## Controls

| Action | Control |
|---|---|
| Move | `W`, `A`, `S`, `D` or arrow keys |
| Aim | Mouse |
| Shoot | Left mouse button or `Space` |
| Pause / resume | `Escape` |
| Start game | `Space` |
| Restart after Game Over | `Space` |

## Requirements

- Rust and Cargo
- A graphics environment supported by Bevy
- Linux, Windows, or macOS

A recent stable Rust toolchain is recommended:

```bash
rustup update stable
```

## Run

From the project root:

```bash
cargo run
```

For a faster development build:

```bash
cargo run --release
```

## Tests

Run the unit tests:

```bash
cargo test
```

The tests cover wave progression, power-up limits and healing, health and shield damage, collision radii, score values, and high-score persistence.

## Project Structure

```text
src/
  background.rs  - arena background and visual grid
  collision.rs   - projectile and enemy hit detection
  components.rs  - ECS components and game states
  config.rs      - gameplay constants
  damage.rs      - health, shield, and damage handling
  enemy.rs       - enemy movement, spawning, and waves
  main.rs        - application setup and state transitions
  particles.rs   - visual particles
  player.rs      - player movement and spawning
  projectile.rs  - projectile spawning and movement
  resources.rs   - shared resources, wave state, and high score
  ui.rs          - menu, HUD, pause, and Game Over UI
  weapons.rs     - weapon upgrades and power-ups

assets/
  fonts/         - UI fonts
  sfx/           - sound effects
  shaders/       - WGSL shaders
```

## High Score Storage

On Linux, the high score is stored in:

```text
~/.local/share/neon_shooter_bevy/high_score.txt
```

When `XDG_DATA_HOME` is set, the file is stored under:

```text
$XDG_DATA_HOME/neon_shooter_bevy/high_score.txt
```

If no saved score exists or the file cannot be read, the high score starts at `0`.

## Technologies

- Rust
- Bevy ECS
- Bevy UI
- Rust Random
- WGSL shaders

## License

License for the game's source code has not been selected yet.

The bundled Roboto font is third-party content and must be published only with its applicable license and attribution information. Add the font's license file before publishing the repository.
