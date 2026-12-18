use crate::components::*;
use crate::config::DEFAULT_FIRE_RATE;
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
            let damage = 1 + (player_stats.weapon_level / 2) as u32;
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
    time: Res<Time>,
    mut query: Query<(&Speed, &Velocity, &mut Transform), (With<Laser>, Without<Dead>)>,
) {
    for (speed, velocity, mut transform) in &mut query {
        transform.translation += velocity.0 * speed.0 * time.delta_secs();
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
