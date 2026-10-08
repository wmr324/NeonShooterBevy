use crate::components::*;
use crate::config::*;
use crate::projectile::spawn_projectile;
use crate::resources::{EnemySpawnTimer, WaveState};
use bevy::prelude::*;
use rand::RngExt;

#[derive(Component)]
pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EnemySpawnTimer>()
            .init_resource::<WaveState>()
            .add_systems(
                Update,
                (
                    update_wave_progression,
                    move_chasing_system,
                    move_sinusoidal_system,
                    move_strafing_system,
                    enemy_shooting,
                    spawn_enemy_wave,
                    enemy_offscreen_despawn,
                )
                    .run_if(in_state(GameState::InGame))
                    .run_if(in_state(PauseState::Off)),
            );
    }
}

// Dimensions of the shooter's triangular mesh
const SHOOTER_TRIANGLE_TOP: f32 = 16.0;
const SHOOTER_TRIANGLE_BASE: f32 = 12.0;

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

// Chasing movement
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

// Sinusoidal movement
pub fn move_sinusoidal_system(
    time: Res<Time>,
    mut query_enemy: Query<
        (&mut Transform, &Speed, &Sinusoidal),
        (With<Enemy>, Without<Player>, Without<Dead>),
    >,
) {
    let t = time.elapsed_secs();
    for (mut transform, speed, sin_data) in &mut query_enemy {
        // Move toward the center-facing direction.
        let forward = sin_data.base_direction.extend(0.0).normalize_or_zero();
        transform.translation += forward * speed.0 * time.delta_secs();

        // Calculate the perpendicular direction for side-to-side movement.
        let side = Vec3::new(-forward.y, forward.x, 0.0);

        // Use the derivative of the sine wave to calculate lateral movement.
        let sine_move = side
            * (t * sin_data.frequency).cos()
            * sin_data.amplitude
            * sin_data.frequency
            * time.delta_secs();
        transform.translation += sine_move;
    }
}

// Strafing movement keeps the enemy near a target distance while orbiting.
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

        // Close the gap when too far away, or retreat when too close.
        if dist > strafe.target_dist + 50.0 {
            velocity += dir_to_player;
        } else if dist < strafe.target_dist - 50.0 {
            velocity -= dir_to_player;
        }

        // Add sideways movement perpendicular to the direction toward the player.
        let side_dir = Vec3::new(-dir_to_player.y, dir_to_player.x, 0.0);
        let orbit_factor = if strafe.clockwise { 1.0 } else { -1.0 };
        velocity += side_dir * orbit_factor;

        transform.translation += velocity.normalize_or_zero() * speed.0 * time.delta_secs();
    }
}

pub fn update_wave_progression(
    mut wave_state: ResMut<WaveState>,
    mut spawn_timer: ResMut<EnemySpawnTimer>,
    active_enemies: Query<Entity, (With<Enemy>, Without<Dead>)>,
) {
    // A wave is cleared only after every scheduled enemy has spawned and been defeated.
    if !wave_state.is_wave_cleared(active_enemies.iter().count()) {
        return;
    }

    let next_wave = wave_state.current_wave + 1;
    wave_state.start_wave(next_wave);
    spawn_timer.0.reset();
    spawn_timer
        .0
        .set_duration(std::time::Duration::from_secs_f32(
            wave_state.spawn_interval,
        ));
}

pub fn spawn_enemy_wave(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    query_enemies: Query<Entity, (With<Enemy>, Without<Dead>)>,
    time: Res<Time>,
    mut spawn_timer: ResMut<EnemySpawnTimer>,
    mut wave_state: ResMut<WaveState>,
) {
    spawn_timer.0.tick(time.delta());

    // The timer and wave quota must both allow a spawn; the active-enemy cap is checked below.
    if !spawn_timer.0.is_finished() || !wave_state.can_spawn_more() {
        return;
    }

    if query_enemies.iter().count() >= MAX_ACTIVE_ENEMIES {
        return;
    }

    let mut rng = rand::rng();
    let spawn_pos = random_edge_spawn_position(&mut rng);
    // Each threshold includes the chances of all enemy types listed before it.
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

    // Movement behavior is added separately because each enemy type moves differently.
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
    match enemy_type {
        EnemyType::Scout => {
            entity_builder.insert(Chasing);
        }
        EnemyType::Shooter => {
            entity_builder.insert(Strafing {
                target_dist: 150.0,
                clockwise: rng.random_bool(0.5),
            });
        }
        EnemyType::Medium => {
            entity_builder.insert(Sinusoidal {
                amplitude: 150.0,
                frequency: 5.0,
                base_direction: direction_to_center,
            });
        }
        EnemyType::GigaTank => {
            entity_builder.insert(Sinusoidal {
                amplitude: 350.0,
                frequency: 5.0,
                base_direction: direction_to_center,
            });
        }
    }

    // Count the spawn only after the enemy has been queued for creation.
    wave_state.consume_spawn();
    spawn_timer.0.reset();
    spawn_timer
        .0
        .set_duration(std::time::Duration::from_secs_f32(
            wave_state.spawn_interval,
        ));
}

pub fn enemy_offscreen_despawn(
    mut commands: Commands,
    query: Query<(Entity, &Transform), (With<Enemy>, Without<Player>, Without<Dead>)>,
) {
    let margin = 400.0; // Extra distance beyond the arena before an enemy is removed.

    for (entity, transform) in &query {
        let pos = transform.translation;
        if pos.x < -BOUNDS_X - margin - SPAWN_DISTANCE_FROM_EDGE - 1000.0
            || pos.x > BOUNDS_X + margin + SPAWN_DISTANCE_FROM_EDGE + 1000.0
            || pos.y < -BOUNDS_Y - margin - SPAWN_DISTANCE_FROM_EDGE - 1000.0
            || pos.y > BOUNDS_Y + margin + SPAWN_DISTANCE_FROM_EDGE + 1000.0
        {
            // Defer removal to the centralized cleanup system.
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
