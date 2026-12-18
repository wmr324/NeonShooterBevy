use crate::components::*;
use crate::resources::{
    high_score_path, save_high_score, Difficulty, HighScore, Language, Score, WaveState,
};
use bevy::prelude::*;
use bevy::ui::FocusPolicy;

pub struct UiPlugin;

#[derive(Component, Clone, Copy)]
enum MenuAction {
    Start,
    Options,
    CycleDifficulty,
    ToggleLanguage,
    Resume,
    MainMenu,
    Exit,
    Back,
}

#[derive(Clone, Copy)]
enum TextKey {
    Subtitle,
    Start,
    Options,
    Exit,
    Back,
    Resume,
    MainMenu,
    Difficulty,
    Language,
    Controls,
    Pause,
    GameOver,
    NewHighScore,
    RestartHint,
}

impl TextKey {
    fn resolve(self, language: Language, difficulty: Difficulty) -> &'static str {
        match (self, language) {
            (TextKey::Subtitle, Language::English) => "SURVIVE THE NEON STORM",
            (TextKey::Subtitle, Language::Polish) => "PRZETRWAJ NEONOWĄ BURZĘ",
            (TextKey::Start, Language::English) => "START",
            (TextKey::Start, Language::Polish) => "START",
            (TextKey::Options, Language::English) => "OPTIONS",
            (TextKey::Options, Language::Polish) => "OPCJE",
            (TextKey::Exit, Language::English) => "EXIT",
            (TextKey::Exit, Language::Polish) => "WYJŚCIE",
            (TextKey::Back, Language::English) => "BACK",
            (TextKey::Back, Language::Polish) => "POWRÓT",
            (TextKey::Resume, Language::English) => "RESUME",
            (TextKey::Resume, Language::Polish) => "WZNÓW",
            (TextKey::MainMenu, Language::English) => "MAIN MENU",
            (TextKey::MainMenu, Language::Polish) => "MENU GŁÓWNE",
            (TextKey::Difficulty, lang) => difficulty.label(lang),
            (TextKey::Language, lang) => lang.label(),
            (TextKey::Controls, Language::English) => {
                "CONTROLS: WASD / ARROWS - move   |   MOUSE - aim   |   SPACE / LMB - shoot   |   ESC - pause"
            }
            (TextKey::Controls, Language::Polish) => {
                "STEROWANIE: WASD / STRZAŁKI - ruch   |   MYSZ - celowanie   |   SPACJA / LPM - strzał   |   ESC - pauza"
            }
            (TextKey::Pause, Language::English) => "PAUSED",
            (TextKey::Pause, Language::Polish) => "PAUZA",
            (TextKey::GameOver, Language::English) => "GAME OVER!",
            (TextKey::GameOver, Language::Polish) => "KONIEC GRY!",
            (TextKey::NewHighScore, Language::English) => "NEW HIGH SCORE!",
            (TextKey::NewHighScore, Language::Polish) => "NOWY REKORD!",
            (TextKey::RestartHint, Language::English) => "Press SPACE to play again",
            (TextKey::RestartHint, Language::Polish) => "Naciśnij SPACJĘ, aby zagrać ponownie",
        }
    }
}

#[derive(Component)]
struct LocalizedText(TextKey);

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
            .add_systems(Update, menu_input.run_if(in_state(GameState::Menu)))
            .add_systems(Update, (menu_button_system, update_localized_texts))
            .add_systems(
                Update,
                pause_input
                    .run_if(in_state(GameState::InGame))
                    .run_if(in_state(PauseState::On)),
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

pub fn setup_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    language: Res<Language>,
    difficulty: Res<Difficulty>,
) {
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
                Text::new(TextKey::Subtitle.resolve(*language, *difficulty)),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.7, 0.8)),
                LocalizedText(TextKey::Subtitle),
            ));

            spawn_menu_button(
                parent,
                &asset_server,
                TextKey::Start,
                *language,
                *difficulty,
                MenuAction::Start,
            );
            spawn_menu_button(
                parent,
                &asset_server,
                TextKey::Options,
                *language,
                *difficulty,
                MenuAction::Options,
            );
            spawn_menu_button(
                parent,
                &asset_server,
                TextKey::Exit,
                *language,
                *difficulty,
                MenuAction::Exit,
            );
        });
}

pub fn setup_hud(commands: &mut Commands, asset_server: &AssetServer, language: Language) {
    let (wave, score, shield, weapon, upgrades) = match language {
        Language::English => (
            "WAVE: 1",
            "SCORE: 0",
            "SHIELD: 0",
            "WEAPON: LVL 1",
            "UPGRADES: none",
        ),
        Language::Polish => (
            "FALA: 1",
            "WYNIK: 0",
            "TARCZA: 0",
            "BROŃ: LVL 1",
            "ULEPSZENIA: brak",
        ),
    };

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
                wave,
                24.0,
                Color::srgb(1.0, 0.7, 0.2),
                Some(WaveText),
            );
            spawn_hud_text(
                hud,
                asset_server,
                score,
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
                shield,
                21.0,
                Color::srgb(0.3, 0.8, 1.0),
                Some(ShieldText),
            );
            spawn_hud_text(
                hud,
                asset_server,
                weapon,
                21.0,
                Color::srgb(1.0, 0.85, 0.25),
                Some(WeaponText),
            );
            spawn_hud_text(
                hud,
                asset_server,
                upgrades,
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
    label_key: TextKey,
    language: Language,
    difficulty: Difficulty,
    action: MenuAction,
) {
    parent
        .spawn((
            Button,
            action,
            Node {
                width: Val::Px(340.0),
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
                Text::new(label_key.resolve(language, difficulty)),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                LocalizedText(label_key),
            ));
        });
}

fn update_localized_texts(
    language: Res<Language>,
    difficulty: Res<Difficulty>,
    mut query: Query<(&mut Text, &LocalizedText)>,
) {
    if !language.is_changed() && !difficulty.is_changed() {
        return;
    }

    for (mut text, localized) in &mut query {
        text.0 = localized.0.resolve(*language, *difficulty).to_string();
    }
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
    mut next_pause_state: ResMut<NextState<PauseState>>,
    mut options_query: Query<&mut Visibility, With<OptionsPanel>>,
    mut language: ResMut<Language>,
    mut difficulty: ResMut<Difficulty>,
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
                        spawn_options_panel(&mut commands, &asset_server, *language, *difficulty);
                    }
                }
                MenuAction::CycleDifficulty => {
                    difficulty.cycle();
                }
                MenuAction::ToggleLanguage => {
                    language.toggle();
                }
                MenuAction::Resume => {
                    next_pause_state.set(PauseState::Off);
                }
                MenuAction::MainMenu => {
                    next_pause_state.set(PauseState::Off);
                    next_state.set(GameState::Menu);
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

pub fn pause_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut next_pause_state: ResMut<NextState<PauseState>>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyM) {
        next_pause_state.set(PauseState::Off);
        next_state.set(GameState::Menu);
    }
}

fn spawn_options_panel(
    commands: &mut Commands,
    asset_server: &AssetServer,
    language: Language,
    difficulty: Difficulty,
) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.0),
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
                Text::new(TextKey::Options.resolve(language, difficulty)),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(48.0),
                    ..default()
                },
                TextColor(Color::srgb(0.1, 0.9, 1.0)),
                LocalizedText(TextKey::Options),
            ));
            panel.spawn((
                Text::new(TextKey::Controls.resolve(language, difficulty)),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                LocalizedText(TextKey::Controls),
            ));
            spawn_menu_button(
                panel,
                asset_server,
                TextKey::Difficulty,
                language,
                difficulty,
                MenuAction::CycleDifficulty,
            );
            spawn_menu_button(
                panel,
                asset_server,
                TextKey::Language,
                language,
                difficulty,
                MenuAction::ToggleLanguage,
            );
            spawn_menu_button(
                panel,
                asset_server,
                TextKey::Back,
                language,
                difficulty,
                MenuAction::Back,
            );
        });
}

pub fn game_over_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Space) {
        next_state.set(GameState::InGame);
    } else if keyboard_input.just_pressed(KeyCode::KeyM)
        || keyboard_input.just_pressed(KeyCode::Escape)
    {
        next_state.set(GameState::Menu);
    }
}

pub fn setup_game_over(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    language: Res<Language>,
    difficulty: Res<Difficulty>,
    score: Res<Score>,
    mut high_score: ResMut<HighScore>,
) {
    let is_new_high_score = high_score.check_and_update(score.0);
    if is_new_high_score {
        if let Err(error) = save_high_score(&high_score_path(), high_score.0) {
            eprintln!("Could not save high score: {error}");
        }
    }

    let (score_line, high_score_line) = match *language {
        Language::English => (
            format!("Your score: {}", score.0),
            format!("High score: {}", high_score.0),
        ),
        Language::Polish => (
            format!("Twój wynik: {}", score.0),
            format!("Rekord: {}", high_score.0),
        ),
    };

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
                Text::new(TextKey::GameOver.resolve(*language, *difficulty)),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(60.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.2, 0.2)),
                GameOverText,
                LocalizedText(TextKey::GameOver),
            ));

            parent.spawn((
                Text::new(score_line),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(35.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            parent.spawn((
                Text::new(high_score_line),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(30.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.85, 0.25)),
            ));

            if is_new_high_score {
                parent.spawn((
                    Text::new(TextKey::NewHighScore.resolve(*language, *difficulty)),
                    TextFont {
                        font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                        font_size: FontSize::Px(26.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.2, 1.0, 0.4)),
                    LocalizedText(TextKey::NewHighScore),
                ));
            }

            parent.spawn((
                Text::new(TextKey::RestartHint.resolve(*language, *difficulty)),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(25.0),
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
                LocalizedText(TextKey::RestartHint),
            ));

            spawn_menu_button(
                parent,
                &asset_server,
                TextKey::MainMenu,
                *language,
                *difficulty,
                MenuAction::MainMenu,
            );
        });
}

pub fn update_score_ui(
    score: Res<Score>,
    language: Res<Language>,
    mut query_text: Query<&mut Text, With<ScoreText>>,
) {
    if score.is_changed() || language.is_changed() {
        if let Ok(mut text) = query_text.single_mut() {
            text.0 = match *language {
                Language::English => format!("SCORE: {}", score.0),
                Language::Polish => format!("WYNIK: {}", score.0),
            };
        }
    }
}

pub fn update_hud(
    player_query: Query<Ref<PlayerStats>, (With<Player>, Without<Dead>)>,
    wave_state: Res<WaveState>,
    language: Res<Language>,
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

    if !stats.is_changed() && !wave_state.is_changed() && !language.is_changed() {
        return;
    }

    let filled = "#".repeat(stats.health as usize);
    let empty = "-".repeat(stats.max_health.saturating_sub(stats.health) as usize);
    let health_text = format!(
        "HP: [{}{}] {}/{}",
        filled, empty, stats.health, stats.max_health
    );

    let (wave_text, shield_text, weapon_text, powerups_text) = match *language {
        Language::English => {
            let mut active = Vec::new();
            if stats.fire_rate_multiplier > 1.0 {
                active.push(format!("FIRE x{:.2}", stats.fire_rate_multiplier));
            }
            if stats.spread_count > 0 {
                active.push(format!("SPREAD x{}", stats.spread_count));
            }
            if stats.pierce_count > 0 {
                active.push(format!("PIERCE x{}", stats.pierce_count));
            }
            let powerups = if active.is_empty() {
                "UPGRADES: none".to_string()
            } else {
                format!("UPGRADES: {}", active.join("  |  "))
            };
            (
                format!("WAVE: {}", wave_state.current_wave),
                format!("SHIELD: {}", stats.shield),
                format!("WEAPON: LVL {}", stats.weapon_level),
                powerups,
            )
        }
        Language::Polish => {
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
            let powerups = if active.is_empty() {
                "ULEPSZENIA: brak".to_string()
            } else {
                format!("ULEPSZENIA: {}", active.join("  |  "))
            };
            (
                format!("FALA: {}", wave_state.current_wave),
                format!("TARCZA: {}", stats.shield),
                format!("BROŃ: LVL {}", stats.weapon_level),
                powerups,
            )
        }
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

pub fn setup_pause_screen(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    language: Res<Language>,
    difficulty: Res<Difficulty>,
) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(10.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
            OnGameScreen,
            PauseScreen,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(TextKey::Pause.resolve(*language, *difficulty)),
                TextFont {
                    font: FontSource::Handle(asset_server.load("fonts/Roboto-Regular.ttf")),
                    font_size: FontSize::Px(60.0),
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
                PauseText,
                LocalizedText(TextKey::Pause),
            ));

            spawn_menu_button(
                parent,
                &asset_server,
                TextKey::Resume,
                *language,
                *difficulty,
                MenuAction::Resume,
            );
            spawn_menu_button(
                parent,
                &asset_server,
                TextKey::MainMenu,
                *language,
                *difficulty,
                MenuAction::MainMenu,
            );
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
