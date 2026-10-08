use crate::components::*;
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

#[allow(dead_code)]
#[derive(Component)]
pub struct WeaponState {
    pub level: u8,
    pub fire_rate_multiplier: f32,
    pub spread_count: u8,
    pub pierce_count: u8,
}

impl Default for WeaponState {
    fn default() -> Self {
        Self {
            level: 1,
            fire_rate_multiplier: 1.0,
            spread_count: 0,
            pierce_count: 0,
        }
    }
}

pub fn apply_powerup_to_player(player_stats: &mut PlayerStats, kind: PowerupKind) {
    match kind {
        PowerupKind::RapidFire => {
            player_stats.fire_rate_multiplier = (player_stats.fire_rate_multiplier * 1.15).min(2.5);
            player_stats.weapon_level += 1;
        }
        PowerupKind::SpreadShot => {
            player_stats.spread_count = (player_stats.spread_count + 1).min(3);
            player_stats.weapon_level += 1;
        }
        PowerupKind::PierceShot => {
            player_stats.pierce_count = (player_stats.pierce_count + 1).min(3);
            player_stats.weapon_level += 1;
        }
        PowerupKind::Shield => {
            player_stats.shield += 1;
        }
        PowerupKind::Heal => {
            player_stats.health = (player_stats.health + 1).min(player_stats.max_health);
        }
    }
}

pub fn update_powerups(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Powerup), (With<Powerup>, Without<Dead>)>,
) {
    for (mut transform, powerup) in &mut query {
        transform.translation.y += 30.0 * time.delta_secs();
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
    query_powerups: Query<&Powerup>,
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
    mut query_player: Query<(Entity, &Transform, &mut PlayerStats), With<Player>>,
    query_powerups: Query<(Entity, &Transform, &Powerup), (With<Powerup>, Without<Dead>)>,
) {
    let Ok((player_entity, player_transform, mut stats)) = query_player.single_mut() else {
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

            let weapon_state = WeaponState {
                level: stats.weapon_level,
                fire_rate_multiplier: stats.fire_rate_multiplier,
                spread_count: stats.spread_count,
                pierce_count: stats.pierce_count,
            };
            commands.entity(player_entity).insert(weapon_state);
        }
    }
}
