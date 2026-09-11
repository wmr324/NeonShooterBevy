use crate::components::*;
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
            .add_systems(Update, update_score_ui.run_if(in_state(GameState::InGame)));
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

pub fn setup_game_over(mut commands: Commands, asset_server: Res<AssetServer>, score: Res<Score>) {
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
