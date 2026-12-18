use bevy::prelude::*;

// -- GAME STATES --
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Menu, // Main menu // Starting Game
    InGame,   // Active gameplay
    GameOver, // Game over screen
}
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum PauseState {
    #[default]
    Off,
    On,
}

// ----

// -- COMPONENTS --
#[allow(dead_code)]
#[derive(Bundle)]
pub struct ProjectileBundle {
    projectile: Projectile,
    laser: Laser,
    speed: Speed,
    velocity: Velocity,
    lifetime: Lifetime,
    on_screen: OnGameScreen,
    mesh: Mesh2d,
    material: MeshMaterial2d<ColorMaterial>,
    transform: Transform,
}

#[allow(dead_code)]
#[derive(Bundle)]
pub struct EnemyBundle {
    enemy: Enemy,
    enemy_type: EnemyType,
    health: Health,
    speed: Speed,
    on_screen: OnGameScreen,
    mesh: Mesh2d,
    material: MeshMaterial2d<ColorMaterial>,
    transform: Transform,
    fire_timer: EnemyFireTimer,
}

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct EnemyFireTimer(pub Timer);

#[derive(Component, Clone)]
pub enum EnemyType {
    Scout,
    Shooter,
    Medium,
    GigaTank,
}

/// ENTITY LIFECYCLE:
///
/// Gameplay systems mark entities with `Dead` so `despawn_dead` can clean them up.
/// Queries that should ignore pending removals filter out `Dead` with `Without<Dead>`.
/// When leaving a game state, `despawn_screen` separately removes entities tagged
/// with `OnGameScreen`.
#[derive(Component)]
pub struct Dead;

pub fn mark_dead(commands: &mut Commands, entity: Entity) {
    commands.entity(entity).insert(Dead);
}

#[derive(Component)]
pub struct GameOverText;

#[derive(Component)]
pub struct Health(pub u32);

#[derive(Component)]
pub struct Laser;
// Marks an entity as a projectile for movement, lifetime, and collision systems.

#[derive(Component)]
pub struct MenuText;

#[derive(Component)]
pub struct Chasing;

#[derive(Component)]
pub struct Strafing {
    pub target_dist: f32,
    pub clockwise: bool,
}

#[derive(Component)]
pub struct Sinusoidal {
    pub amplitude: f32,
    pub frequency: f32,
    pub base_direction: Vec2,
}

#[allow(dead_code)]
#[derive(Component)]
pub struct Orbiting;

#[derive(Component)]
pub struct Lifetime(pub Timer);
// The entity is marked as dead when this timer finishes.

#[derive(Component)]
pub struct OnGameScreen;

#[derive(Component)]
pub struct Particle;

#[derive(Component)]
pub struct PauseScreen;

#[derive(Component)]
pub struct PauseText;

#[derive(Component)]
pub struct Player;
// Marker used to find the player in queries such as `Query<..., With<Player>>`.

#[derive(Component, Clone, Copy, Debug)]
pub struct PlayerStats {
    pub max_health: u32,
    pub health: u32,
    pub shield: u32,
    pub weapon_level: u8,
    pub fire_rate_multiplier: f32,
    pub spread_count: u8,
    pub pierce_count: u8,
}

impl Default for PlayerStats {
    fn default() -> Self {
        Self {
            max_health: 5,
            health: 5,
            shield: 0,
            weapon_level: 1,
            fire_rate_multiplier: 1.0,
            spread_count: 0,
            pierce_count: 0,
        }
    }
}

#[derive(Component)]
pub struct PreviousPosition(Transform);

#[derive(Component)]
pub struct Projectile {
    pub owner: ProjectileOwner,
    pub damage: u32,
    pub pierce: u8,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum ProjectileOwner {
    Player,
    Enemy,
}

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct Speed(pub f32);
// Movement speed, applied along `Velocity` by movement systems.

#[derive(Component)]
pub struct Velocity(pub Vec3);
// Movement direction; movement systems add it to `Transform::translation`.

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerupKind {
    RapidFire,
    SpreadShot,
    PierceShot,
    Shield,
    Heal,
}

#[derive(Component)]
pub struct Powerup {
    pub kind: PowerupKind,
}
