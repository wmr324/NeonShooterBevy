use crate::components::*;
use crate::config::{DEFAULT_FIRE_RATE, MAX_PROJECTILE_DAMAGE, PLAYER_PROJECTILE_RANGE};
use crate::resources::{FireRateTimer, GameAudioHandles};
use bevy::prelude::*;

pub struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FireRateTimer>().add_systems(
            Update,
            (shoot_laser, laser_movement, laser_lifetime)
                .run_if(in_state(GameState::InGame))
                .run_if(in_state(PauseState::Off)),
        );
    }
}

pub fn shoot_laser(
    mut commands: Commands,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    query_player: Query<(&Transform, &PlayerStats), With<Player>>,
    audio_handles: Res<GameAudioHandles>,
    time: Res<Time>,
    mut fire_timer: ResMut<FireRateTimer>,
) {
    fire_timer.0.tick(time.delta());

    let is_shooting =
        keyboard_input.pressed(KeyCode::Space) || mouse_input.pressed(MouseButton::Left);

    if is_shooting && fire_timer.0.is_finished() {
        if let Ok((player_transform, player_stats)) = query_player.single() {
            let forward = player_transform.rotation * Vec3::Y;
            let spread_levels = player_stats.spread_count.saturating_add(1) as usize;
            let spread_step = 0.16;
            let damage = (1 + (player_stats.weapon_level / 2) as u32).min(MAX_PROJECTILE_DAMAGE);
            let pierce = player_stats.pierce_count.min(3) as u8;

            for i in 0..spread_levels {
                let offset = if spread_levels == 1 {
                    0.0
                } else {
                    (i as f32 - (spread_levels as f32 - 1.0) / 2.0) * spread_step
                };

                let direction = Quat::from_rotation_z(offset) * forward;
                spawn_projectile(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    player_transform.translation + forward * 20.0,
                    direction,
                    800.0,
                    PLAYER_PROJECTILE_RANGE,
                    Color::LinearRgba(LinearRgba::new(10.0, 10.0, 2.0, 1.0)),
                    ProjectileOwner::Player,
                    damage,
                    pierce,
                );
            }

            let fire_delay = DEFAULT_FIRE_RATE / player_stats.fire_rate_multiplier.max(0.5);
            fire_timer
                .0
                .set_duration(std::time::Duration::from_secs_f32(fire_delay));

            commands.spawn((
                AudioPlayer::new(audio_handles.laser_shot.clone()),
                PlaybackSettings::DESPAWN,
            ));
        }
    }
}

pub fn spawn_projectile(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    position: Vec3,
    direction: Vec3,
    speed: f32,
    max_range: f32,
    color: Color,
    owner: ProjectileOwner,
    damage: u32,
    pierce: u8,
) {
    commands.spawn((
        Projectile {
            owner,
            damage,
            pierce,
        },
        ProjectileRange {
            traveled: 0.0,
            max_range,
        },
        Laser,
        OnGameScreen,
        Speed(speed),
        Velocity(direction.normalize()),
        Lifetime(Timer::from_seconds(2.0, TimerMode::Once)),
        Mesh2d(meshes.add(Capsule2d::new(2.0, 10.0))),
        MeshMaterial2d(materials.add(ColorMaterial::from(color))),
        Transform::from_translation(position).with_rotation(Quat::from_rotation_z(
            direction.y.atan2(direction.x) - std::f32::consts::FRAC_PI_2,
        )),
    ));
}

pub fn laser_movement(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut query: Query<
        (
            Entity,
            &Speed,
            &Velocity,
            &mut Transform,
            &mut ProjectileRange,
            Option<&MeshMaterial2d<ColorMaterial>>,
        ),
        (With<Laser>, Without<Dead>),
    >,
) {
    let dt = time.delta_secs();
    for (entity, speed, velocity, mut transform, mut range, material_handle) in &mut query {
        let step = velocity.0 * speed.0 * dt;
        transform.translation += step;
        range.traveled += step.length();

        if range.traveled >= range.max_range {
            mark_dead(&mut commands, entity);
            continue;
        }

        // Smoothly fade out the projectile in the final 20% of its range.
        let remaining_ratio = (1.0 - range.traveled / range.max_range).clamp(0.0, 1.0);
        if remaining_ratio < 0.2 {
            if let Some(handle) = material_handle {
                if let Some(mut material) = materials.get_mut(handle.0.id()) {
                    material.color.set_alpha(remaining_ratio / 0.2);
                }
            }
        }
    }
}

pub fn laser_lifetime(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Lifetime), (With<Laser>, Without<Dead>)>,
) {
    for (entity, mut lifetime) in &mut query {
        lifetime.0.tick(time.delta());
        if lifetime.0.is_finished() {
            commands.entity(entity).insert(Dead);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::laser_movement;
    use crate::components::{Dead, Laser, ProjectileRange, Speed, Velocity};
    use bevy::prelude::*;
    use std::time::Duration;

    #[test]
    fn projectile_is_marked_dead_after_exceeding_max_range() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(0.5));
        app.insert_resource(time);
        app.insert_resource(Assets::<ColorMaterial>::default());
        app.add_systems(Update, laser_movement);

        let projectile = app
            .world_mut()
            .spawn((
                Laser,
                Speed(400.0),
                Velocity(Vec3::X),
                Transform::default(),
                ProjectileRange {
                    traveled: 0.0,
                    max_range: 300.0,
                },
            ))
            .id();

        // First step: 400 * 0.5 = 200.0 < 300.0 -> still alive.
        app.update();
        assert!(app.world().get::<Dead>(projectile).is_none());

        // Second step: 200 + 200 = 400.0 >= 300.0 -> marked dead.
        app.world_mut()
            .resource_mut::<Time<()>>()
            .advance_by(Duration::from_secs_f32(0.5));
        app.update();
        assert!(app.world().get::<Dead>(projectile).is_some());
    }
}
