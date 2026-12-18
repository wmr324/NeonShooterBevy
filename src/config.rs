use bevy::prelude::*;

// Arena dimensions
pub const ARENA_WIDTH: f32 = 1200.0;
pub const ARENA_HEIGHT: f32 = 800.0;
pub const BOUNDS_X: f32 = ARENA_WIDTH / 2.0 - 20.0;
pub const BOUNDS_Y: f32 = ARENA_HEIGHT / 2.0 - 20.0;

// Enemy spawning limits and placement
pub const ENEMY_WAVE_SIZE: usize = 1;
pub const MAX_ACTIVE_ENEMIES: usize = 10000;
pub const SPAWN_DISTANCE_FROM_EDGE: f32 = 200.0;

// Enemy visual sizes
pub const SCOUT_SIZE: Vec2 = Vec2::new(20.0, 20.0);
pub const SHOOTER_SIZE: Vec2 = Vec2::new(20.0, 20.0);
pub const MEDIUM_SIZE: Vec2 = Vec2::new(40.0, 40.0);
pub const GIGA_SIZE: Vec2 = Vec2::new(80.0, 80.0);

// Enemy collision radii
pub const SCOUT_RADIUS: f32 = SCOUT_SIZE.x / 1.5;
pub const SHOOTER_RADIUS: f32 = SHOOTER_SIZE.x / 1.5;
pub const MEDIUM_RADIUS: f32 = MEDIUM_SIZE.x / 1.5;
pub const GIGA_RADIUS: f32 = GIGA_SIZE.x / 1.5;

// Enemy stats and spawn probabilities
pub const SCOUT_SPEED: f32 = 320.0;
pub const SCOUT_HP: u32 = 1;
pub const SCOUT_SPAWN_CHANCE: i32 = 50;

pub const SHOOTER_SPEED: f32 = 180.0;
pub const SHOOTER_HP: u32 = 1;
pub const SHOOTER_SPAWN_CHANCE: i32 = 20;

pub const MEDIUM_SPEED: f32 = 180.0;
pub const MEDIUM_HP: u32 = 3;
pub const MEDIUM_SPAWN_CHANCE: i32 = 20;

pub const GIGA_SPEED: f32 = 80.0;
pub const GIGA_HP: u32 = 15;
pub const GIGA_SPAWN_CHANCE: i32 = 10;

// Enemy colors
pub const SCOUT_COLOR: Color = Color::LinearRgba(LinearRgba::new(10.0, 0.0, 0.5, 1.0));
pub const SHOOTER_COLOR: Color = Color::LinearRgba(LinearRgba::new(10.0, 0.0, 5.0, 1.0));
pub const MEDIUM_COLOR: Color = Color::LinearRgba(LinearRgba::new(5.0, 0.0, 10.0, 1.0));
pub const GIGA_COLOR: Color = Color::LinearRgba(LinearRgba::new(10.0, 2.0, 0.0, 1.0));

// Wave, power-up, and weapon timing defaults
pub const DEFAULT_WAVE_SPAWN_INTERVAL: f32 = 1.8;
pub const DEFAULT_POWERUP_INTERVAL: f32 = 11.5;
pub const DEFAULT_FIRE_RATE: f32 = 0.15;

// Player upgrade caps
pub const MAX_SHIELD: u32 = 3;
pub const MAX_WEAPON_LEVEL: u8 = 6;
pub const MAX_FIRE_RATE_MULTIPLIER: f32 = 2.2;
pub const MAX_PROJECTILE_DAMAGE: u32 = 3;

// Projectile ranges (in world units / pixels)
pub const PLAYER_PROJECTILE_RANGE: f32 = 460.0;
pub const ENEMY_PROJECTILE_RANGE: f32 = 620.0;

// Player hit invulnerability duration
pub const PLAYER_INVULNERABILITY_SECS: f32 = 0.6;
