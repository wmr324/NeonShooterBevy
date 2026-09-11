use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::window::WindowResolution;

mod background;
mod collision;
mod components;
mod damage;
mod enemy;
mod particles;
mod player;
mod projectile;
mod ui;
mod weapons;

use background::*;
use collision::*;
use components::*;
use damage::*;
use enemy::*;
use particles::*;
use player::*;
use projectile::*;
use ui::*;
use weapons::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Neon Shooter".into(),
                resolution: WindowResolution::new(ARENA_WIDTH as u32, ARENA_HEIGHT as u32),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::BLACK))
        .init_state::<GameState>()
        .init_resource::<Score>()
        .add_plugins((
            BackgroundPlugin,
            PlayerPlugin,
            EnemyPlugin,
            ParticlePlugin,
            ProjectilePlugin,
            CollisionPlugin,
            DamagePlugin,
            PowerupPlugin,
            UiPlugin, // All UI/Menu/GameOver systems live here now
        ))
        .add_systems(Update, (despawn_dead).run_if(in_state(GameState::InGame)))
        // Keep ONLY the state transition logic and level spawning here
        .add_systems(OnEnter(GameState::InGame), spawn_level)
        // Czyszczenie obiektów przy zmianie stanu
        .add_systems(OnExit(GameState::Menu), despawn_screen)
        .add_systems(OnExit(GameState::InGame), despawn_screen)
        .add_systems(OnExit(GameState::GameOver), despawn_screen)
        .run();
}

fn spawn_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    asset_server: Res<AssetServer>,
    mut score: ResMut<Score>,
) {
    score.0 = 0;

    // Kamera dla gry
    commands.spawn((Camera2d, Bloom::default(), OnGameScreen));

    commands.insert_resource(GameAudioHandles {
        laser_shot: asset_server.load("sfx/laser_shot.ogg"),
    });

    // Spawnuj gracza
    spawn_player(&mut commands, &mut meshes, &mut materials);

    // UI Wyniku (HUD)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(20.0),
                left: Val::Px(20.0),
                ..default()
            },
            OnGameScreen,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Wynik: 0"),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(30.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                ScoreText,
            ));
        });
}

fn despawn_screen(mut commands: Commands, query: Query<Entity, With<OnGameScreen>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

/// Lifecycle cleanup system: removes all entities marked with Dead.
///
/// This is the ONLY place in the entire game where entities are despawned.
/// All other systems must use `mark_dead()` to signal removal, never despawn directly.
fn despawn_dead(mut commands: Commands, query: Query<Entity, With<Dead>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
