use crate::components::*;
use crate::config::{BOUNDS_Y, MAX_FIRE_RATE_MULTIPLIER, MAX_SHIELD, MAX_WEAPON_LEVEL};
use crate::resources::PowerupSpawnTimer;
use bevy::prelude::*;

pub struct PowerupPlugin;

impl Plugin for PowerupPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PowerupSpawnTimer>().add_systems(
            Update,
            (update_powerups, spawn_random_powerup, pickup_powerup)
                .run_if(in_state(GameState::InGame))
                .run_if(in_state(PauseState::Off)),
        );
    }
}

pub fn apply_powerup_to_player(player_stats: &mut PlayerStats, kind: PowerupKind) {
    match kind {
        PowerupKind::RapidFire => {
            let next = (player_stats.fire_rate_multiplier * 1.15).min(MAX_FIRE_RATE_MULTIPLIER);
            if next > player_stats.fire_rate_multiplier {
                player_stats.fire_rate_multiplier = next;
                player_stats.weapon_level = (player_stats.weapon_level + 1).min(MAX_WEAPON_LEVEL);
            }
        }
        PowerupKind::SpreadShot => {
            let next = (player_stats.spread_count + 1).min(3);
            if next > player_stats.spread_count {
                player_stats.spread_count = next;
                player_stats.weapon_level = (player_stats.weapon_level + 1).min(MAX_WEAPON_LEVEL);
            }
        }
        PowerupKind::PierceShot => {
            let next = (player_stats.pierce_count + 1).min(3);
            if next > player_stats.pierce_count {
                player_stats.pierce_count = next;
                player_stats.weapon_level = (player_stats.weapon_level + 1).min(MAX_WEAPON_LEVEL);
            }
        }
        PowerupKind::Shield => {
            player_stats.shield = (player_stats.shield + 1).min(MAX_SHIELD);
        }
        PowerupKind::Heal => {
            player_stats.health = (player_stats.health + 1).min(player_stats.max_health);
        }
    }
}

pub fn update_powerups(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform, &Powerup), (With<Powerup>, Without<Dead>)>,
) {
    for (entity, mut transform, powerup) in &mut query {
        transform.translation.y += 30.0 * time.delta_secs();
        if transform.translation.y > BOUNDS_Y + 40.0 {
            mark_dead(&mut commands, entity);
            continue;
        }
        transform.rotation = Quat::from_rotation_z(
            time.elapsed_secs() * 2.0
                + match powerup.kind {
                    PowerupKind::RapidFire => 0.0,
                    PowerupKind::SpreadShot => 1.2,
                    PowerupKind::PierceShot => 2.3,
                    PowerupKind::Shield => 3.5,
                    PowerupKind::Heal => 4.7,
                },
        );
    }
}

pub fn spawn_random_powerup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    time: Res<Time>,
    mut timer: ResMut<PowerupSpawnTimer>,
    query_powerups: Query<&Powerup, Without<Dead>>,
) {
    timer.0.tick(time.delta());
    if !timer.0.just_finished() || query_powerups.iter().count() >= 3 {
        return;
    }

    let kinds = [
        PowerupKind::RapidFire,
        PowerupKind::SpreadShot,
        PowerupKind::PierceShot,
        PowerupKind::Shield,
        PowerupKind::Heal,
    ];
    let kind = kinds[(rand::random::<u32>() as usize) % kinds.len()];

    let color = match kind {
        PowerupKind::RapidFire => Color::WHITE,
        PowerupKind::SpreadShot => Color::srgb(0.9, 0.3, 1.0),
        PowerupKind::PierceShot => Color::srgb(0.2, 0.7, 1.0),
        PowerupKind::Shield => Color::srgb(0.4, 0.8, 1.0),
        PowerupKind::Heal => Color::srgb(0.2, 1.0, 0.4),
    };

    let x = rand::random::<f32>() * 600.0 - 300.0;
    let y = rand::random::<f32>() * 300.0 - 150.0;

    commands.spawn((
        Powerup { kind },
        OnGameScreen,
        Mesh2d(meshes.add(Rectangle::new(16.0, 16.0))),
        MeshMaterial2d(materials.add(ColorMaterial::from(color))),
        Transform::from_xyz(x, y, 0.0).with_rotation(Quat::from_rotation_z(0.0)),
    ));
}

pub fn pickup_powerup(
    mut commands: Commands,
    mut query_player: Query<(&Transform, &mut PlayerStats), With<Player>>,
    query_powerups: Query<(Entity, &Transform, &Powerup), (With<Powerup>, Without<Dead>)>,
) {
    let Ok((player_transform, mut stats)) = query_player.single_mut() else {
        return;
    };

    for (powerup_entity, powerup_transform, powerup) in &query_powerups {
        if powerup_transform
            .translation
            .distance(player_transform.translation)
            < 30.0
        {
            apply_powerup_to_player(&mut stats, powerup.kind);
            mark_dead(&mut commands, powerup_entity);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::apply_powerup_to_player;
    use crate::components::{PlayerStats, PowerupKind};
    use bevy::prelude::*;

    #[test]
    fn rapid_fire_is_capped() {
        let mut stats = PlayerStats::default();

        for _ in 0..20 {
            apply_powerup_to_player(&mut stats, PowerupKind::RapidFire);
        }

        assert_eq!(stats.fire_rate_multiplier, super::MAX_FIRE_RATE_MULTIPLIER);
        assert_eq!(stats.weapon_level, super::MAX_WEAPON_LEVEL);
    }

    #[test]
    fn spread_shot_is_capped() {
        let mut stats = PlayerStats::default();

        for _ in 0..5 {
            apply_powerup_to_player(&mut stats, PowerupKind::SpreadShot);
        }

        assert_eq!(stats.spread_count, 3);
        assert_eq!(stats.weapon_level, 4);
    }

    #[test]
    fn pierce_shot_is_capped() {
        let mut stats = PlayerStats::default();

        for _ in 0..5 {
            apply_powerup_to_player(&mut stats, PowerupKind::PierceShot);
        }

        assert_eq!(stats.pierce_count, 3);
        assert_eq!(stats.weapon_level, 4);
    }

    #[test]
    fn shield_powerup_adds_one_shield_and_is_capped() {
        let mut stats = PlayerStats::default();

        apply_powerup_to_player(&mut stats, PowerupKind::Shield);
        assert_eq!(stats.shield, 1);

        for _ in 0..10 {
            apply_powerup_to_player(&mut stats, PowerupKind::Shield);
        }
        assert_eq!(stats.shield, super::MAX_SHIELD);
    }

    #[test]
    fn healing_does_not_exceed_max_health() {
        let mut stats = PlayerStats {
            health: 4,
            ..PlayerStats::default()
        };

        apply_powerup_to_player(&mut stats, PowerupKind::Heal);
        apply_powerup_to_player(&mut stats, PowerupKind::Heal);

        assert_eq!(stats.health, stats.max_health);
    }

    #[test]
    fn offscreen_powerup_is_marked_dead() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default());
        app.add_systems(Update, super::update_powerups);

        let powerup = app
            .world_mut()
            .spawn((
                super::Powerup {
                    kind: PowerupKind::Heal,
                },
                Transform::from_xyz(0.0, super::BOUNDS_Y + 41.0, 0.0),
            ))
            .id();

        app.update();

        assert!(app.world().get::<super::Dead>(powerup).is_some());
    }
}
