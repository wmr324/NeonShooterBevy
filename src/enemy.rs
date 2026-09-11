use crate::components::*;
use crate::projectile::spawn_projectile;
use bevy::math::VectorSpace;
use bevy::prelude::*;
use rand::RngExt;

#[derive(Component)]
pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EnemySpawnTimer>().add_systems(
            Update,
            (
                move_chasing_system,
                move_sinusoidal_system,
                move_strafing_system,
                enemy_shooting,
                spawn_enemy_wave,
                enemy_offscreen_despawn,
            )
                .run_if(in_state(GameState::InGame)),
        );
    }
}

// -- STAŁE WROGÓW --
// Rozmiary
pub const SCOUT_SIZE: Vec2 = Vec2::new(20.0, 20.0);
pub const SHOOTER_SIZE: Vec2 = Vec2::new(20.0, 20.0);
pub const MEDIUM_SIZE: Vec2 = Vec2::new(40.0, 40.0);
pub const GIGA_SIZE: Vec2 = Vec2::new(80.0, 80.0);

// Radiusy kolizji
pub const SCOUT_RADIUS: f32 = SCOUT_SIZE.x / 1.5;
pub const SHOOTER_RADIUS: f32 = SHOOTER_SIZE.x / 1.5;
pub const MEDIUM_RADIUS: f32 = MEDIUM_SIZE.x / 1.5;
pub const GIGA_RADIUS: f32 = GIGA_SIZE.x / 1.5;

// Wymiary trójkąta wrogiego strzelca
const SHOOTER_TRIANGLE_TOP: f32 = 16.0;
const SHOOTER_TRIANGLE_BASE: f32 = 12.0;

// Parametry spawnowania wrogów
const ENEMY_WAVE_SIZE: usize = 2;
const MAX_ACTIVE_ENEMIES: usize = 10;
const SPAWN_DISTANCE_FROM_EDGE: f32 = 200.0;

// Statystyki wrogów (prędkość, HP, spawn chance)
pub const SCOUT_SPEED: f32 = 320.0;
pub const SCOUT_HP: u32 = 1;
pub const SCOUT_SPAWN_CHANCE: i32 = 50; // 0-50%

pub const SHOOTER_SPEED: f32 = 180.0;
pub const SHOOTER_HP: u32 = 1;
pub const SHOOTER_SPAWN_CHANCE: i32 = 20; // 50-70%

pub const MEDIUM_SPEED: f32 = 180.0;
pub const MEDIUM_HP: u32 = 3;
pub const MEDIUM_SPAWN_CHANCE: i32 = 20; // 70-90%

pub const GIGA_SPEED: f32 = 80.0;
pub const GIGA_HP: u32 = 15;
pub const GIGA_SPAWN_CHANCE: i32 = 10; // 90-100%

// Kolory wrogów
pub const SCOUT_COLOR: Color = Color::LinearRgba(LinearRgba::new(10.0, 0.0, 0.5, 1.0)); // Czerwony
pub const SHOOTER_COLOR: Color = Color::LinearRgba(LinearRgba::new(10.0, 0.0, 5.0, 1.0)); // Czerwony
pub const MEDIUM_COLOR: Color = Color::LinearRgba(LinearRgba::new(5.0, 0.0, 10.0, 1.0)); // Purpurowy
pub const GIGA_COLOR: Color = Color::LinearRgba(LinearRgba::new(10.0, 2.0, 0.0, 1.0)); // Pomarańczowy
// ----

pub fn enemy_shooting(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    time: Res<Time>,
    query_player: Query<&Transform, With<Player>>,
    mut query_enemy: Query<
        (&Transform, &EnemyType, &mut EnemyFireTimer),
        (With<Enemy>, Without<Dead>),
    >,
) {
    let Ok(player_transform) = query_player.single() else {
        return;
    };

    for (enemy_transform, enemy_type, mut fire_timer) in &mut query_enemy {
        if !matches!(enemy_type, EnemyType::Shooter) {
            continue;
        }

        fire_timer.0.tick(time.delta());
        if !fire_timer.0.is_finished() {
            continue;
        }

        let direction = player_transform.translation - enemy_transform.translation;
        if direction == Vec3::ZERO {
            continue;
        }

        spawn_projectile(
            &mut commands,
            &mut meshes,
            &mut materials,
            enemy_transform.translation,
            direction,
            450.0,
            Color::LinearRgba(LinearRgba::new(10.0, 0.0, 0.0, 1.0)),
            ProjectileOwner::Enemy,
            1,
            0,
        );
    }
}

// 1. SYSTEM POŚCIGU (Prosty)
pub fn move_chasing_system(
    time: Res<Time>,
    query_player: Query<&Transform, With<Player>>,
    mut query_enemy: Query<
        (&mut Transform, &Speed),
        (With<Enemy>, With<Chasing>, Without<Player>, Without<Dead>),
    >,
) {
    let Ok(player_transform) = query_player.single() else {
        return;
    };

    for (mut transform, speed) in &mut query_enemy {
        let dir = (player_transform.translation - transform.translation).normalize_or_zero();
        transform.translation += dir * speed.0 * time.delta_secs();
    }
}

// 2. SYSTEM SINUSOIDALNY (Fala)
pub fn move_sinusoidal_system(
    time: Res<Time>,
    mut query_enemy: Query<
        (&mut Transform, &Speed, &Sinusoidal),
        (With<Enemy>, Without<Player>, Without<Dead>),
    >,
) {
    let t = time.elapsed_secs();
    for (mut transform, speed, sin_data) in &mut query_enemy {
        // Ruch do przodu
        let forward = sin_data.base_direction.extend(0.0).normalize_or_zero();
        transform.translation += forward * speed.0 * time.delta_secs();

        // Ruch boczny (oscylacja)
        let side = Vec3::new(-forward.y, forward.x, 0.0);
        let offset = (t * sin_data.frequency).sin() * sin_data.amplitude;

        // Zastosowanie tylko zmiany do pozycji (pochodna sinusa daje kierunek boczny)
        let sine_move = side
            * (t * sin_data.frequency).cos()
            * sin_data.amplitude
            * sin_data.frequency
            * time.delta_secs();
        transform.translation += sine_move;
    }
}

// 3. SYSTEM STRAFINGU (Utrzymywanie dystansu)
pub fn move_strafing_system(
    time: Res<Time>,
    query_player: Query<&Transform, (With<Player>, Without<Dead>)>,
    mut query_enemy: Query<
        (&mut Transform, &Speed, &Strafing),
        (With<Enemy>, Without<Player>, Without<Dead>),
    >,
) {
    let Ok(player_transform) = query_player.single() else {
        return;
    };

    for (mut transform, speed, strafe) in &mut query_enemy {
        let to_player = player_transform.translation - transform.translation;
        let dist = to_player.length();
        let dir_to_player = to_player.normalize_or_zero();

        let mut velocity = Vec3::ZERO;

        // Jeśli za daleko - leć do gracza, jeśli za blisko - uciekaj
        if dist > strafe.target_dist + 50.0 {
            velocity += dir_to_player;
        } else if dist < strafe.target_dist - 50.0 {
            velocity -= dir_to_player;
        }

        // Krążenie w bok (prostopadle do gracza)
        let side_dir = Vec3::new(-dir_to_player.y, dir_to_player.x, 0.0);
        let orbit_factor = if strafe.clockwise { 1.0 } else { -1.0 };
        velocity += side_dir * orbit_factor;

        transform.translation += velocity.normalize_or_zero() * speed.0 * time.delta_secs();
    }
}

pub fn spawn_enemy_wave(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    query_enemies: Query<&Enemy>,
    time: Res<Time>,
    mut spawn_timer: ResMut<EnemySpawnTimer>,
) {
    spawn_timer.0.tick(time.delta());
    if !spawn_timer.0.is_finished() || query_enemies.iter().count() >= MAX_ACTIVE_ENEMIES {
        return;
    }

    let enemies_to_spawn = ENEMY_WAVE_SIZE.min(MAX_ACTIVE_ENEMIES - query_enemies.iter().count());
    let mut rng = rand::rng();

    for _ in 0..enemies_to_spawn {
        let spawn_pos = random_edge_spawn_position(&mut rng);
        let roll = rng.random_range(0..100);

        let (enemy_type, speed, hp, size, color) = if roll < SCOUT_SPAWN_CHANCE {
            (
                EnemyType::Scout,
                SCOUT_SPEED,
                SCOUT_HP,
                SCOUT_SIZE,
                SCOUT_COLOR,
            )
        } else if roll < SCOUT_SPAWN_CHANCE + SHOOTER_SPAWN_CHANCE {
            (
                EnemyType::Shooter,
                SHOOTER_SPEED,
                SHOOTER_HP,
                SHOOTER_SIZE,
                SHOOTER_COLOR,
            )
        } else if roll < SCOUT_SPAWN_CHANCE + SHOOTER_SPAWN_CHANCE + MEDIUM_SPAWN_CHANCE {
            (
                EnemyType::Medium,
                MEDIUM_SPEED,
                MEDIUM_HP,
                MEDIUM_SIZE,
                MEDIUM_COLOR,
            )
        } else if roll
            < SCOUT_SPAWN_CHANCE + SHOOTER_SPAWN_CHANCE + MEDIUM_SPAWN_CHANCE + GIGA_SPAWN_CHANCE
        {
            (
                EnemyType::GigaTank,
                GIGA_SPEED,
                GIGA_HP,
                GIGA_SIZE,
                GIGA_COLOR,
            )
        } else {
            unreachable!("Szanse pojawiania się wrogów powinny sumować się do 100");
        };

        let shape: Mesh = match &enemy_type {
            EnemyType::Shooter => Triangle2d::new(
                Vec2::Y * SHOOTER_TRIANGLE_TOP,
                Vec2::new(-SHOOTER_TRIANGLE_BASE, -SHOOTER_TRIANGLE_BASE),
                Vec2::new(SHOOTER_TRIANGLE_BASE, -SHOOTER_TRIANGLE_BASE),
            )
            .into(),
            _ => Rectangle::new(size.x, size.y).into(),
        };

        let fire_timer = if matches!(&enemy_type, EnemyType::Shooter) {
            Timer::from_seconds(1.5, TimerMode::Repeating)
        } else {
            Timer::from_seconds(9999.0, TimerMode::Repeating)
        };

        let mut entity_builder = commands.spawn((
            Enemy,
            enemy_type.clone(),
            Health(hp),
            Speed(speed),
            OnGameScreen,
            Mesh2d(meshes.add(shape)),
            MeshMaterial2d(materials.add(ColorMaterial::from(color))),
            Transform::from_translation(spawn_pos),
            EnemyFireTimer(fire_timer),
        ));
        let direction_to_center = (Vec3::ZERO - spawn_pos).truncate().normalize_or_zero();
        // PRZYPISYWANIE RUCHU NA PODSTAWIE TYPU
        match enemy_type {
            EnemyType::Scout => {
                // Scouty gonią gracza
                entity_builder.insert(Chasing);
            }
            EnemyType::Shooter => {
                // Strzelcy trzymają dystans 300px
                entity_builder.insert(Strafing {
                    target_dist: 150.0,
                    clockwise: rng.random_bool(0.5),
                });
            }
            EnemyType::Medium => {
                // Mediumy latają "zygzakiem" w dół ekranu
                entity_builder.insert(Sinusoidal {
                    amplitude: 150.0,
                    frequency: 5.0,
                    base_direction: direction_to_center,
                });
            }
            EnemyType::GigaTank => {
                // GigaTanki latają "zygzakiem" w dół ekranu
                entity_builder.insert(Sinusoidal {
                    amplitude: 350.0,
                    frequency: 5.0,
                    base_direction: direction_to_center,
                });
            }
        }
    }
}

pub fn enemy_offscreen_despawn(
    mut commands: Commands,
    query: Query<(Entity, &Transform), (With<Enemy>, Without<Player>, Without<Dead>)>,
) {
    let margin = 400.0; // Jak daleko od krawędzi wróg musi być, by zniknąć

    for (entity, transform) in &query {
        let pos = transform.translation;
        if pos.x < -BOUNDS_X - margin - SPAWN_DISTANCE_FROM_EDGE - 1000.0
            || pos.x > BOUNDS_X + margin + SPAWN_DISTANCE_FROM_EDGE + 1000.0
            || pos.y < -BOUNDS_Y - margin - SPAWN_DISTANCE_FROM_EDGE - 1000.0
            || pos.y > BOUNDS_Y + margin + SPAWN_DISTANCE_FROM_EDGE + 1000.0
        {
            // Używamy Twojego kontraktu z components.rs - mark_dead
            // To pozwoli systemowi despawn_dead w main.rs posprzątać encję
            commands.entity(entity).insert(Dead);
        }
    }
}

fn random_edge_spawn_position(rng: &mut impl RngExt) -> Vec3 {
    let edge = rng.random_range(0..4);
    match edge {
        0 => Vec3::new(
            -BOUNDS_X - SPAWN_DISTANCE_FROM_EDGE,
            rng.random_range(-BOUNDS_Y..BOUNDS_Y),
            0.0,
        ),
        1 => Vec3::new(
            BOUNDS_X + SPAWN_DISTANCE_FROM_EDGE,
            rng.random_range(-BOUNDS_Y..BOUNDS_Y),
            0.0,
        ),
        2 => Vec3::new(
            rng.random_range(-BOUNDS_X..BOUNDS_X),
            -BOUNDS_Y - SPAWN_DISTANCE_FROM_EDGE,
            0.0,
        ),
        _ => Vec3::new(
            rng.random_range(-BOUNDS_X..BOUNDS_X),
            BOUNDS_Y + SPAWN_DISTANCE_FROM_EDGE,
            0.0,
        ),
    }
}
