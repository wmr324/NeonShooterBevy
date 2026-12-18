use crate::collision::enemy_radius;
use crate::components::*;
use crate::player::PLAYER_RADIUS;
use bevy::prelude::*;

pub struct DamagePlugin;

impl Plugin for DamagePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (apply_player_damage, apply_enemy_damage, handle_player_death)
                .run_if(in_state(GameState::InGame))
                .run_if(in_state(PauseState::Off)),
        );
    }
}

pub fn apply_enemy_damage(
    mut commands: Commands,
    mut query_player: Query<(&Transform, &mut PlayerStats), With<Player>>,
    query_projectiles: Query<(Entity, &Transform, &Projectile), (With<Laser>, Without<Dead>)>,
) {
    let Ok((player_transform, mut player_stats)) = query_player.single_mut() else {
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
    }
}

pub fn apply_player_damage(
    mut commands: Commands,
    mut query_player: Query<(&Transform, &mut PlayerStats), With<Player>>,
    query_enemy: Query<(Entity, &Transform, &EnemyType), (With<Enemy>, Without<Dead>)>,
) {
    let Ok((player_transform, mut player_stats)) = query_player.single_mut() else {
        return;
    };

    for (enemy_entity, enemy_transform, enemy_type) in &query_enemy {
        let hit_distance = PLAYER_RADIUS + enemy_radius(enemy_type);
        if enemy_transform
            .translation
            .distance(player_transform.translation)
            < hit_distance
        {
            let mut remaining = 1u32;
            if player_stats.shield > 0 {
                let absorbed = remaining.min(player_stats.shield);
                player_stats.shield -= absorbed;
                remaining -= absorbed;
            }
            if remaining > 0 {
                player_stats.health = player_stats.health.saturating_sub(remaining);
            }
            mark_dead(&mut commands, enemy_entity);
            break;
        }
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
        assert_eq!(stats.health, stats.max_health - 1);
        assert!(app.world().get::<Dead>(scout).is_none());
        assert!(app.world().get::<Dead>(giga).is_some());
    }
}
