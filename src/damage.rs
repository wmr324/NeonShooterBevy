use crate::collision::enemy_radius;
use crate::components::*;
use crate::config::PLAYER_INVULNERABILITY_SECS;
use crate::particles::spawn_burst;
use crate::player::PLAYER_RADIUS;
use crate::resources::GameAudioHandles;
use bevy::prelude::*;

pub struct DamagePlugin;

impl Plugin for DamagePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                update_invulnerability,
                apply_player_damage,
                apply_enemy_damage,
                handle_player_death,
            )
                .run_if(in_state(GameState::InGame))
                .run_if(in_state(PauseState::Off)),
        );
    }
}

pub fn update_invulnerability(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: Option<ResMut<Assets<ColorMaterial>>>,
    mut query: Query<
        (
            Entity,
            &mut Invulnerable,
            Option<&MeshMaterial2d<ColorMaterial>>,
        ),
        With<Player>,
    >,
) {
    for (entity, mut invulnerable, material_handle) in &mut query {
        invulnerable.0.tick(time.delta());

        if invulnerable.0.is_finished() {
            if let (Some(materials), Some(handle)) = (materials.as_deref_mut(), material_handle) {
                if let Some(mut material) = materials.get_mut(handle.0.id()) {
                    material.color.set_alpha(1.0);
                }
            }
            commands.entity(entity).remove::<Invulnerable>();
        } else if let (Some(materials), Some(handle)) = (materials.as_deref_mut(), material_handle)
        {
            if let Some(mut material) = materials.get_mut(handle.0.id()) {
                let blink = if (invulnerable.0.remaining_secs() * 24.0).sin() >= 0.0 {
                    1.0
                } else {
                    0.25
                };
                material.color.set_alpha(blink);
            }
        }
    }
}

fn trigger_player_hit_feedback(
    commands: &mut Commands,
    player_entity: Entity,
    position: Vec3,
    meshes: &mut Option<ResMut<Assets<Mesh>>>,
    materials: &mut Option<ResMut<Assets<ColorMaterial>>>,
    audio_handles: &Option<Res<GameAudioHandles>>,
) {
    commands.entity(player_entity).insert(Invulnerable(
        Timer::from_seconds(PLAYER_INVULNERABILITY_SECS, TimerMode::Once),
    ));

    if let (Some(meshes), Some(materials)) = (meshes.as_mut(), materials.as_mut()) {
        spawn_burst(
            commands,
            meshes,
            materials,
            position,
            Color::LinearRgba(LinearRgba::new(10.0, 2.0, 0.5, 1.0)),
            14,
        );
    }

    if let Some(audio) = audio_handles {
        commands.spawn((
            AudioPlayer::new(audio.explosion.clone()),
            PlaybackSettings::DESPAWN,
        ));
    }
}

pub fn apply_enemy_damage(
    mut commands: Commands,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut materials: Option<ResMut<Assets<ColorMaterial>>>,
    audio_handles: Option<Res<GameAudioHandles>>,
    mut query_player: Query<(Entity, &Transform, &mut PlayerStats), (With<Player>, Without<Invulnerable>)>,
    query_projectiles: Query<(Entity, &Transform, &Projectile), (With<Laser>, Without<Dead>)>,
) {
    let Ok((player_entity, player_transform, mut player_stats)) = query_player.single_mut() else {
        return;
    };

    for (projectile_entity, projectile_transform, projectile) in &query_projectiles {
        if projectile.owner != ProjectileOwner::Enemy {
            continue;
        }

        if projectile_transform
            .translation
            .distance(player_transform.translation)
            > 25.0
        {
            continue;
        }

        let mut remaining = projectile.damage;
        if player_stats.shield > 0 {
            let absorbed = remaining.min(player_stats.shield);
            player_stats.shield -= absorbed;
            remaining -= absorbed;
        }

        if remaining > 0 {
            player_stats.health = player_stats.health.saturating_sub(remaining);
        }

        mark_dead(&mut commands, projectile_entity);
        trigger_player_hit_feedback(
            &mut commands,
            player_entity,
            player_transform.translation,
            &mut meshes,
            &mut materials,
            &audio_handles,
        );
        break;
    }
}

pub fn apply_player_damage(
    mut commands: Commands,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut materials: Option<ResMut<Assets<ColorMaterial>>>,
    audio_handles: Option<Res<GameAudioHandles>>,
    mut query_player: Query<(Entity, &Transform, &mut PlayerStats), (With<Player>, Without<Invulnerable>)>,
    query_enemy: Query<(Entity, &Transform, &EnemyType), (With<Enemy>, Without<Dead>)>,
) {
    let Ok((player_entity, player_transform, mut player_stats)) = query_player.single_mut() else {
        return;
    };

    for (enemy_entity, enemy_transform, enemy_type) in &query_enemy {
        let hit_distance = PLAYER_RADIUS + enemy_radius(enemy_type);
        if enemy_transform
            .translation
            .distance(player_transform.translation)
            < hit_distance
        {
            let mut remaining = enemy_contact_damage(enemy_type);
            if player_stats.shield > 0 {
                let absorbed = remaining.min(player_stats.shield);
                player_stats.shield -= absorbed;
                remaining -= absorbed;
            }
            if remaining > 0 {
                player_stats.health = player_stats.health.saturating_sub(remaining);
            }
            mark_dead(&mut commands, enemy_entity);
            trigger_player_hit_feedback(
                &mut commands,
                player_entity,
                player_transform.translation,
                &mut meshes,
                &mut materials,
                &audio_handles,
            );
            break;
        }
    }
}

fn enemy_contact_damage(enemy_type: &EnemyType) -> u32 {
    match enemy_type {
        EnemyType::GigaTank => 2,
        _ => 1,
    }
}

pub fn handle_player_death(
    mut next_state: ResMut<NextState<GameState>>,
    player_query: Query<&PlayerStats, With<Player>>,
) {
    let Ok(player_stats) = player_query.single() else {
        return;
    };

    if player_stats.health == 0 {
        next_state.set(GameState::GameOver);
    }
}

#[cfg(test)]
mod tests {
    use super::{apply_enemy_damage, apply_player_damage};
    use crate::components::{
        Dead, Enemy, EnemyType, Laser, Player, PlayerStats, Projectile, ProjectileOwner,
    };
    use bevy::prelude::*;

    #[test]
    fn enemy_projectile_damages_health_after_absorbing_shield() {
        let mut app = App::new();
        app.add_systems(Update, apply_enemy_damage);

        let player = app
            .world_mut()
            .spawn((
                Player,
                Transform::default(),
                PlayerStats {
                    shield: 2,
                    ..PlayerStats::default()
                },
            ))
            .id();
        let projectile = app
            .world_mut()
            .spawn((
                Laser,
                Projectile {
                    owner: ProjectileOwner::Enemy,
                    damage: 3,
                    pierce: 0,
                },
                Transform::default(),
            ))
            .id();

        app.update();

        let stats = app.world().get::<PlayerStats>(player).unwrap();
        assert_eq!(stats.shield, 0);
        assert_eq!(stats.health, 4);
        assert!(app.world().get::<Dead>(projectile).is_some());
    }

    #[test]
    fn enemy_contact_consumes_shield_without_reducing_health() {
        let mut app = App::new();
        app.add_systems(Update, apply_player_damage);

        let player = app
            .world_mut()
            .spawn((
                Player,
                Transform::default(),
                PlayerStats {
                    shield: 1,
                    ..PlayerStats::default()
                },
            ))
            .id();
        let enemy = app
            .world_mut()
            .spawn((Enemy, EnemyType::Scout, Transform::default()))
            .id();

        app.update();

        let stats = app.world().get::<PlayerStats>(player).unwrap();
        assert_eq!(stats.shield, 0);
        assert_eq!(stats.health, stats.max_health);
        assert!(app.world().get::<Dead>(enemy).is_some());
    }

    #[test]
    fn giga_tank_uses_larger_contact_hitbox_than_scout() {
        let mut app = App::new();
        app.add_systems(Update, apply_player_damage);

        let player = app
            .world_mut()
            .spawn((Player, Transform::default(), PlayerStats::default()))
            .id();
        let scout = app
            .world_mut()
            .spawn((
                Enemy,
                EnemyType::Scout,
                Transform::from_xyz(40.0, 0.0, 0.0),
            ))
            .id();
        let giga = app
            .world_mut()
            .spawn((
                Enemy,
                EnemyType::GigaTank,
                Transform::from_xyz(-40.0, 0.0, 0.0),
            ))
            .id();

        app.update();

        let stats = app.world().get::<PlayerStats>(player).unwrap();
        assert_eq!(stats.health, stats.max_health - 2);
        assert!(app.world().get::<Dead>(scout).is_none());
        assert!(app.world().get::<Dead>(giga).is_some());
    }

    #[test]
    fn invulnerable_player_ignores_subsequent_damage() {
        let mut app = App::new();
        app.add_systems(Update, apply_player_damage);

        let player = app
            .world_mut()
            .spawn((Player, Transform::default(), PlayerStats::default()))
            .id();
        app.world_mut()
            .spawn((Enemy, EnemyType::Scout, Transform::default()));
        app.world_mut()
            .spawn((Enemy, EnemyType::Scout, Transform::default()));

        // First hit deals 1 damage and grants Invulnerable.
        app.update();
        assert!(app.world().get::<super::Invulnerable>(player).is_some());
        assert_eq!(app.world().get::<PlayerStats>(player).unwrap().health, 4);

        // Second frame: second enemy overlaps, but player is invulnerable.
        app.update();
        assert_eq!(app.world().get::<PlayerStats>(player).unwrap().health, 4);
    }
}
