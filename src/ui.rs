use bevy::prelude::*;
use crate::components::*;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), setup_menu)
           .add_systems(Update, menu_input.run_if(in_state(GameState::Menu)))
           .add_systems(OnEnter(GameState::GameOver), setup_game_over)
           .add_systems(Update, game_over_input.run_if(in_state(GameState::GameOver)))
           .add_systems(Update, update_score_ui.run_if(in_state(GameState::InGame)));
    }
}

pub fn setup_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Camera2d,
        OnGameScreen,
    ));

    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        OnGameScreen,
    )).with_children(|parent| {
        parent.spawn((
            Text::new("Naciśnij SPACJĘ, aby zacząć!"),
            TextFont {
                font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                font_size: FontSize::Px(40.0),
                ..default()
            },
            TextColor(Color::WHITE),
            MenuText,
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
) {
    commands.spawn((
        Camera2d,
        OnGameScreen,
    ));
    
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        OnGameScreen,
    )).with_children(|parent| {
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

pub fn update_score_ui(
    score: Res<Score>,
    mut query_text: Query<&mut Text, With<ScoreText>>,
) {
    if score.is_changed() {
        if let Ok(mut text) = query_text.single_mut() {
            text.0 = format!("Wynik: {}", score.0);
        }
    }
}

