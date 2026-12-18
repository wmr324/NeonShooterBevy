use crate::components::*;
use crate::config::{GIGA_RADIUS, MEDIUM_RADIUS, SCOUT_RADIUS, SHOOTER_RADIUS};
use crate::particles::spawn_burst;
use crate::resources::{GameAudioHandles, Score};
use bevy::prelude::*;

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            laser_hit_enemy
                .run_if(in_state(GameState::InGame))
                .run_if(in_state(PauseState::Off)),
        );
    }
}

pub fn laser_hit_enemy(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut query_laser: Query<(Entity, &Transform, &mut Projectile), (With<Laser>, Without<Dead>)>,
    mut query_enemy: Query<
        (
            Entity,
            &Transform,
            &mut Health,
            &EnemyType,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (With<Enemy>, Without<Dead>),
    >,
    mut score: ResMut<Score>,
    audio_handles: Res<GameAudioHandles>,
) {
    for (laser_entity, laser_transform, mut projectile) in &mut query_laser {
        if projectile.owner != ProjectileOwner::Player {
            continue;
        }

        for (enemy_entity, enemy_transform, mut health, enemy_type, material_handle) in
            &mut query_enemy
        {
            if laser_transform
                .translation
                .distance(enemy_transform.translation)
                >= enemy_radius(enemy_type)
            {
                continue;
            }

            // Another projectile may hit this enemy before deferred commands remove it.
            if health.0 == 0 {
                continue;
            }

            if health.0 > projectile.damage {
                health.0 -= projectile.damage;
                if projectile.pierce > 0 {
                    projectile.pierce -= 1;
                    continue;
                }

                if let Ok(mut entity_cmds) = commands.get_entity(laser_entity) {
                    entity_cmds.insert(Dead);
                }
                break;
            }

            health.0 = 0;
            let mut enemy_color = Color::LinearRgba(LinearRgba::new(10.0, 0.0, 0.0, 1.0));
            if let Some(material) = materials.get(material_handle) {
                enemy_color = material.color;
            }
            spawn_burst(
                &mut commands,
                &mut meshes,
                &mut materials,
                enemy_transform.translation,
                enemy_color,
                20,
            );
            if let Ok(mut entity_cmds) = commands.get_entity(enemy_entity) {
                entity_cmds.insert(Dead);
            }
            score.0 += enemy_points(enemy_type);
            commands.spawn((
                AudioPlayer::new(audio_handles.explosion.clone()),
                PlaybackSettings::DESPAWN,
            ));

            if projectile.pierce > 0 {
                projectile.pierce -= 1;
                continue;
            }

            if let Ok(mut entity_cmds) = commands.get_entity(laser_entity) {
                entity_cmds.insert(Dead);
            }
            break;
        }
    }
}

pub fn enemy_radius(enemy_type: &EnemyType) -> f32 {
    match enemy_type {
        EnemyType::Scout => SCOUT_RADIUS,
        EnemyType::Shooter => SHOOTER_RADIUS,
        EnemyType::Medium => MEDIUM_RADIUS,
        EnemyType::GigaTank => GIGA_RADIUS,
    }
}

fn enemy_points(enemy_type: &EnemyType) -> u32 {
    match enemy_type {
        EnemyType::Scout => 1,
        EnemyType::Shooter => 2,
        EnemyType::Medium => 2,
        EnemyType::GigaTank => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::{enemy_points, enemy_radius};
    use crate::components::EnemyType;
    use crate::config::{GIGA_RADIUS, MEDIUM_RADIUS, SCOUT_RADIUS, SHOOTER_RADIUS};

    #[test]
    fn enemy_types_use_their_configured_collision_radii() {
        assert_eq!(enemy_radius(&EnemyType::Scout), SCOUT_RADIUS);
        assert_eq!(enemy_radius(&EnemyType::Shooter), SHOOTER_RADIUS);
        assert_eq!(enemy_radius(&EnemyType::Medium), MEDIUM_RADIUS);
        assert_eq!(enemy_radius(&EnemyType::GigaTank), GIGA_RADIUS);
    }

    #[test]
    fn enemy_types_award_the_configured_score() {
        assert_eq!(enemy_points(&EnemyType::Scout), 1);
        assert_eq!(enemy_points(&EnemyType::Shooter), 2);
        assert_eq!(enemy_points(&EnemyType::Medium), 2);
        assert_eq!(enemy_points(&EnemyType::GigaTank), 5);
    }
}
