use crate::components::*;
use crate::resources::{
    high_score_path, save_high_score, HighScore, Score, WaveState,
};
use bevy::prelude::*;
use bevy::ui::FocusPolicy;

pub struct UiPlugin;

#[derive(Component, Clone, Copy)]
enum MenuAction {
    Start,
    Options,
    Exit,
    Back,
}

#[derive(Component)]
struct OptionsPanel;

#[derive(Component)]
pub struct WaveText;

#[derive(Component)]
pub struct HealthText;

#[derive(Component)]
pub struct ShieldText;

#[derive(Component)]
pub struct WeaponText;

#[derive(Component)]
pub struct PowerupsText;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), setup_menu)
            .add_systems(
                Update,
                (menu_input, menu_button_system).run_if(in_state(GameState::Menu)),
            )
            .add_systems(OnEnter(GameState::GameOver), setup_game_over)
            .add_systems(
                Update,
                game_over_input.run_if(in_state(GameState::GameOver)),
            )
            .add_systems(
                Update,
                (update_score_ui, update_hud)
                    .run_if(in_state(GameState::InGame))
                    .run_if(in_state(PauseState::Off)),
            )
            .add_systems(
                OnEnter(PauseState::On),
                setup_pause_screen.run_if(in_state(GameState::InGame)),
            )
            .add_systems(
                OnExit(PauseState::On),
                despawn_pause_screen.run_if(in_state(GameState::InGame)),
            );
    }
}

pub fn setup_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((Camera2d, OnGameScreen));

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            OnGameScreen,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("NEON SHOOTER"),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(64.0),
                    ..default()
                },
                TextColor(Color::srgb(0.1, 0.9, 1.0)),
                MenuText,
            ));

            parent.spawn((
                Text::new("SURVIVE THE NEON STORM"),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.7, 0.8)),
            ));

            spawn_menu_button(parent, &asset_server, "START", MenuAction::Start);
            spawn_menu_button(parent, &asset_server, "OPCJE", MenuAction::Options);
            spawn_menu_button(parent, &asset_server, "WYJŚCIE", MenuAction::Exit);
        });
}

pub fn setup_hud(commands: &mut Commands, asset_server: &AssetServer) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(18.0),
                left: Val::Px(20.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            OnGameScreen,
        ))
        .with_children(|hud| {
            spawn_hud_text(
                hud,
                asset_server,
                "FALA: 1",
                24.0,
                Color::srgb(1.0, 0.7, 0.2),
                Some(WaveText),
            );
            spawn_hud_text(
                hud,
                asset_server,
                "WYNIK: 0",
                24.0,
                Color::WHITE,
                Some(ScoreText),
            );
            spawn_hud_text(
                hud,
                asset_server,
                "HP: [#####] 5/5",
                24.0,
                Color::srgb(0.2, 1.0, 0.4),
                Some(HealthText),
            );
            spawn_hud_text(
                hud,
                asset_server,
                "TARCZA: 0",
                21.0,
                Color::srgb(0.3, 0.8, 1.0),
                Some(ShieldText),
            );
            spawn_hud_text(
                hud,
                asset_server,
                "BROŃ: LVL 1",
                21.0,
                Color::srgb(1.0, 0.85, 0.25),
                Some(WeaponText),
            );
            spawn_hud_text(
                hud,
                asset_server,
                "ULEPSZENIA: brak",
                18.0,
                Color::srgb(0.9, 0.5, 1.0),
                Some(PowerupsText),
            );
        });
}

fn spawn_hud_text<T: Component>(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    text: &str,
    font_size: f32,
    color: Color,
    marker: Option<T>,
) {
    let mut entity = parent.spawn((
        Text::new(text),
        TextFont {
            font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
            font_size: FontSize::Px(font_size),
            ..default()
        },
        TextColor(color),
    ));

    if let Some(marker) = marker {
        entity.insert(marker);
    }
}

fn spawn_menu_button(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    label: &str,
    action: MenuAction,
) {
    parent
        .spawn((
            Button,
            action,
            Node {
                width: Val::Px(280.0),
                height: Val::Px(58.0),
                margin: UiRect::all(Val::Px(8.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.04, 0.12, 0.2)),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

pub fn menu_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Space) {
        next_state.set(GameState::InGame);
    }
}

fn menu_button_system(
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor, &MenuAction),
        (Changed<Interaction>, With<Button>),
    >,
    mut next_state: ResMut<NextState<GameState>>,
    mut options_query: Query<&mut Visibility, With<OptionsPanel>>,
    asset_server: Res<AssetServer>,
) {
    for (interaction, mut background, action) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => match action {
                MenuAction::Start => next_state.set(GameState::InGame),
                MenuAction::Options => {
                    if let Some(mut visibility) = options_query.iter_mut().next() {
                        *visibility = Visibility::Visible;
                    } else {
                        spawn_options_panel(&mut commands, &asset_server);
                    }
                }
                MenuAction::Exit => {
                    exit.write(AppExit::Success);
                }
                MenuAction::Back => {
                    for mut visibility in &mut options_query {
                        *visibility = Visibility::Hidden;
                    }
                }
            },
            Interaction::Hovered => background.0 = Color::srgb(0.08, 0.35, 0.45),
            Interaction::None => background.0 = Color::srgb(0.04, 0.12, 0.2),
        }
    }
}

fn spawn_options_panel(commands: &mut Commands, asset_server: &AssetServer) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            OptionsPanel,
            OnGameScreen,
            FocusPolicy::Block,
            BackgroundColor(Color::srgb(0.01, 0.03, 0.06)),
            Visibility::Visible,
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("OPCJE"),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(48.0),
                    ..default()
                },
                TextColor(Color::srgb(0.1, 0.9, 1.0)),
            ));
            panel.spawn((
                Text::new("STEROWANIE: WASD / STRZAŁKI - ruch    MYSZ - celowanie"),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(20.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            spawn_menu_button(panel, asset_server, "POWRÓT", MenuAction::Back);
        });
}

pub fn game_over_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Space) {
        next_state.set(GameState::InGame);
    }
}

pub fn setup_game_over(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    score: Res<Score>,
    mut high_score: ResMut<HighScore>,
) {
    let is_new_high_score = high_score.check_and_update(score.0);
    if is_new_high_score {
        if let Err(error) = save_high_score(&high_score_path(), high_score.0) {
            eprintln!("Could not save high score: {error}");
        }
    }

    commands.spawn((Camera2d, OnGameScreen));

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            OnGameScreen,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("KONIEC GRY!"),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(60.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.2, 0.2)),
                GameOverText,
            ));

            parent.spawn((
                Text::new(format!("Twój wynik: {}", score.0)),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(35.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            parent.spawn((
                Text::new(format!("Rekord: {}", high_score.0)),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(30.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.85, 0.25)),
            ));

            if is_new_high_score {
                parent.spawn((
                    Text::new("NOWY REKORD!"),
                    TextFont {
                        font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                        font_size: FontSize::Px(26.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.2, 1.0, 0.4)),
                ));
            }

            parent.spawn((
                Text::new("Naciśnij SPACJĘ, aby zagrać ponownie"),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(25.0),
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
            ));
        });
}

pub fn update_score_ui(score: Res<Score>, mut query_text: Query<&mut Text, With<ScoreText>>) {
    if score.is_changed() {
        if let Ok(mut text) = query_text.single_mut() {
            text.0 = format!("Wynik: {}", score.0);
        }
    }
}

pub fn update_hud(
    player_query: Query<&PlayerStats, (With<Player>, Without<Dead>)>,
    wave_state: Res<WaveState>,
    mut hud_query: Query<(
        &mut Text,
        Option<&WaveText>,
        Option<&HealthText>,
        Option<&ShieldText>,
        Option<&WeaponText>,
        Option<&PowerupsText>,
    )>,
) {
    let Ok(stats) = player_query.single() else {
        return;
    };

    let filled = "#".repeat(stats.health as usize);
    let empty = "-".repeat(stats.max_health.saturating_sub(stats.health) as usize);
    let wave_text = format!("FALA: {}", wave_state.current_wave);
    let health_text = format!(
        "HP: [{}{}] {}/{}",
        filled, empty, stats.health, stats.max_health
    );
    let shield_text = format!("TARCZA: {}", stats.shield);
    let weapon_text = format!("BROŃ: LVL {}", stats.weapon_level);

    let mut active = Vec::new();
    if stats.fire_rate_multiplier > 1.0 {
        active.push(format!("OGIEŃ x{:.2}", stats.fire_rate_multiplier));
    }
    if stats.spread_count > 0 {
        active.push(format!("ROZPRYSK x{}", stats.spread_count));
    }
    if stats.pierce_count > 0 {
        active.push(format!("PRZEBICIE x{}", stats.pierce_count));
    }

    let powerups_text = if active.is_empty() {
        "ULEPSZENIA: brak".to_string()
    } else {
        format!("ULEPSZENIA: {}", active.join("  |  "))
    };

    for (mut text, wave_marker, health_marker, shield_marker, weapon_marker, powerups_marker) in
        &mut hud_query
    {
        if wave_marker.is_some() {
            text.0.clone_from(&wave_text);
        } else if health_marker.is_some() {
            text.0.clone_from(&health_text);
        } else if shield_marker.is_some() {
            text.0.clone_from(&shield_text);
        } else if weapon_marker.is_some() {
            text.0.clone_from(&weapon_text);
        } else if powerups_marker.is_some() {
            text.0.clone_from(&powerups_text);
        }
    }
}

pub fn setup_pause_screen(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            OnGameScreen,
            PauseScreen,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("PAUZA"),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(60.0),
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
                PauseText,
            ));
        });
}

pub fn despawn_pause_screen(
    mut commands: Commands,
    pause_screen_query: Query<Entity, With<PauseScreen>>,
) {
    for entity in pause_screen_query {
        commands.entity(entity).despawn();
    }
}
