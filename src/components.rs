use bevy::prelude::*;

// --STAŁE--
// Wymiary areny
pub const ARENA_WIDTH: f32 = 1200.0; // Szerokość areny
pub const ARENA_HEIGHT: f32 = 800.0; // Wysokość areny

// Granice ruchu gracza (zostawiamy mały margines od krawędzi)
pub const BOUNDS_X: f32 = ARENA_WIDTH / 2.0 - 20.0; // Marginesy X
pub const BOUNDS_Y: f32 = ARENA_HEIGHT / 2.0 - 20.0; // Marginesy Y
// ----

// -- STANY GRY --
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Menu, // Menu startowe
    InGame, // Moment gry
    GameOver, // Ekran końca gry
}
// ----

// -- KOMPONENTY --

// components.rs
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

#[derive(Resource)]
pub struct GameAudioHandles {
    pub laser_shot: Handle<AudioSource>,
}

/// LIFECYCLE CONTRACT:
///
/// 1. Entities are spawned and marked with their role (Player, Enemy, Laser, Powerup, etc.)
/// 2. Gameplay systems (collision, damage, movement) run and process these entities
/// 3. When an entity should be removed:
///    - Mark it with `Dead` component via `mark_dead(&mut commands, entity)`
///    - Do NOT despawn directly; Dead entities are ignored by gameplay systems
/// 4. Only `despawn_dead()` in main.rs removes entities from the world
///
/// This ensures:
/// - No use-after-free bugs
/// - Clear, single cleanup point
/// - All gameplay systems are safe to ignore Dead entities (filtered with Without<Dead>)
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
// Komponent sygnalizujący, że to jest pocisk.
// Używany do ruchu, życia i kolizji.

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

#[derive(Component)]
pub struct Orbiting;

#[derive(Component)]
pub struct Lifetime(pub Timer);
// Timer odpowiada za czas życia obiektu.
// Po zakończeniu licznika obiekt zostaje usunięty.

#[derive(Component)]
pub struct OnGameScreen;

#[derive(Component)]
pub struct Particle;

#[derive(Component)]
pub struct Player;
// Marker komponent: oznacza, że ta encja jest graczem.
// Można ją wyszukać w Query<..., With<Player>>.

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

#[derive(Resource, Default)]
pub struct Score(pub u32);
// Globalny zasób punktów.
// Jest współdzielony między systemami i można go modyfikować.


#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct Speed(pub f32);
// Przechowuje prędkość obiektu.
// Działa razem z Velocity przy ruchu w update.

#[derive(Component)]
pub struct Velocity(pub Vec3);
// Określa kierunek i wektor ruchu.
// Wartość jest dodawana do Transform::translation.


#[derive(Resource)]
pub struct FireRateTimer(pub Timer);
// Zasób cooldownu strzału.
// Timer odlicza czas między kolejnymi pociskami.

#[derive(Resource)]
pub struct EnemySpawnTimer(pub Timer);

#[derive(Resource)]
pub struct PowerupSpawnTimer(pub Timer);

impl Default for PowerupSpawnTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(7.0, TimerMode::Repeating))
    }
}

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

impl Default for EnemySpawnTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(3.0, TimerMode::Repeating))
    }
}

// Domyślna wartość: strzał co 0.15 sekundy (TimerMode::Repeating oznacza, że po odliczeniu sam się resetuje)
impl Default for FireRateTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(0.15, TimerMode::Repeating))
    }
}

