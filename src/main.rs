use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::window::WindowResolution;

mod background;
mod collision;
mod components;
mod config;
mod damage;
mod enemy;
mod particles;
mod player;
mod projectile;
mod resources;
mod ui;
mod weapons;

use background::*;
use collision::*;
use components::*;
pub use config::*;
use damage::*;
use enemy::*;
use particles::*;
use player::*;
use projectile::*;
pub use resources::*;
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
        .init_state::<PauseState>()
        .init_resource::<Score>()
        .init_resource::<HighScore>()
        .init_resource::<Language>()
        .init_resource::<Difficulty>()
        .add_plugins((
            BackgroundPlugin,
            PlayerPlugin,
            EnemyPlugin,
            ParticlePlugin,
            ProjectilePlugin,
            CollisionPlugin,
            DamagePlugin,
            PowerupPlugin,
            UiPlugin, // Registers menu, HUD, and game-over UI systems.
        ))
        .add_systems(Update, (despawn_dead).run_if(in_state(GameState::InGame)))
        // Keep game-state transitions and level setup in the main app.
        .add_systems(Update, (pause_game)
        .run_if(in_state(PauseState::Off))
        .run_if(in_state(GameState::InGame)))
        .add_systems(Update, (resume_game).run_if(in_state(PauseState::On)))
        .add_systems(OnEnter(GameState::InGame), spawn_level)
        // Remove game-screen entities whenever the game state changes.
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
    language: Res<Language>,
    difficulty: Res<Difficulty>,
    mut score: ResMut<Score>,
    mut wave_state: ResMut<WaveState>,
    mut enemy_spawn_timer: ResMut<EnemySpawnTimer>,
    mut powerup_spawn_timer: ResMut<PowerupSpawnTimer>,
    mut fire_rate_timer: ResMut<FireRateTimer>,
    mut pause_state: ResMut<NextState<PauseState>>,
) {
    score.0 = 0;
    wave_state.start_wave_for_difficulty(1, *difficulty);
    *enemy_spawn_timer = EnemySpawnTimer(Timer::from_seconds(
        wave_state.spawn_interval,
        TimerMode::Repeating,
    ));
    *powerup_spawn_timer = PowerupSpawnTimer(Timer::from_seconds(
        difficulty.powerup_interval(),
        TimerMode::Repeating,
    ));
    *fire_rate_timer = FireRateTimer::default();
    pause_state.set(PauseState::Off);

    // Add the gameplay camera and bloom effect.
    commands.spawn((Camera2d, Bloom::default(), OnGameScreen));

    commands.insert_resource(GameAudioHandles {
        laser_shot: asset_server.load("sfx/laser_shot.ogg"),
        explosion: asset_server.load("sfx/explosion.ogg"),
    });

    // Spawn the player and initialize the HUD.
    spawn_player(&mut commands, &mut meshes, &mut materials);

    setup_hud(&mut commands, &asset_server, *language);
}

fn despawn_screen(mut commands: Commands, query: Query<Entity, With<OnGameScreen>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

/// Removes gameplay entities previously marked with `Dead`.
///
/// State-transition cleanup is handled separately by `despawn_screen`.
fn despawn_dead(mut commands: Commands, query: Query<Entity, With<Dead>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

fn pause_game(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<PauseState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        next_state.set(PauseState::On);
    }
}

fn resume_game(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<PauseState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        next_state.set(PauseState::Off);
    }
}
