use crate::components::*;
use crate::config::BOUNDS_X;
use crate::config::BOUNDS_Y;
use crate::weapons::WeaponState;
use bevy::prelude::*;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            player_movement
                .run_if(in_state(GameState::InGame))
                .run_if(in_state(PauseState::Off)),
        );
    }
}

// -- PLAYER CONSTANTS --
// Collision hitbox size
pub const PLAYER_SIZE: Vec2 = Vec2::new(30.0, 30.0);
pub const PLAYER_RADIUS: f32 = PLAYER_SIZE.x / 3.0;

// Visual dimensions of the player's triangle
const PLAYER_TRIANGLE_TOP: f32 = 20.0;
const PLAYER_TRIANGLE_BASE: f32 = 15.0;
const PLAYER_COLOR: Color = Color::LinearRgba(LinearRgba::new(0.0, 5.0, 10.0, 1.0)); // Cyan neon
// ----

/// Spawns the player at the center of the arena.
pub fn spawn_player(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    let triangle_mesh = Triangle2d::new(
        Vec2::Y * PLAYER_TRIANGLE_TOP,
        Vec2::new(-PLAYER_TRIANGLE_BASE, -PLAYER_TRIANGLE_BASE),
        Vec2::new(PLAYER_TRIANGLE_BASE, -PLAYER_TRIANGLE_BASE),
    );

    commands.spawn((
        Player,
        PlayerStats::default(),
        WeaponState::default(),
        OnGameScreen,
        Speed(400.0),
        Mesh2d(meshes.add(triangle_mesh)),
        MeshMaterial2d(materials.add(ColorMaterial::from(PLAYER_COLOR))),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

pub fn player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    windows: Query<&Window>,
    mut query: Query<(&Speed, &mut Transform), With<Player>>,
) {
    if let Ok((speed, mut transform)) = query.single_mut() {
        // Rotate the player to face the cursor.
        if let Ok(window) = windows.single() {
            if let Some(cursor_pos) = window.cursor_position() {
                // Convert the cursor from screen coordinates to world coordinates.
                let screen_center = Vec2::new(window.width() / 2.0, window.height() / 2.0);
                let cursor_offset = cursor_pos - screen_center;
                // Screen Y increases downward, while world Y increases upward.
                let cursor_world = Vec2::new(cursor_offset.x, -cursor_offset.y);

                // Calculate the angle from the player to the cursor.
                let player_pos = transform.translation.xy();
                let direction = cursor_world - player_pos;

                if direction.length() > 0.1 {
                    // The triangle points along its local positive Y axis.
                    let angle = direction.y.atan2(direction.x) - std::f32::consts::FRAC_PI_2;
                    transform.rotation = Quat::from_rotation_z(angle);
                }
            }
        }

        // Read movement input in world directions, independent of player rotation.
        let mut direction = Vec3::ZERO;

        // W/Up moves up; S/Down moves down.
        if keyboard_input.pressed(KeyCode::KeyW) || keyboard_input.pressed(KeyCode::ArrowUp) {
            direction.y += 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyS) || keyboard_input.pressed(KeyCode::ArrowDown) {
            direction.y -= 1.0;
        }

        // A/Left moves left; D/Right moves right.
        if keyboard_input.pressed(KeyCode::KeyA) || keyboard_input.pressed(KeyCode::ArrowLeft) {
            direction.x -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyD) || keyboard_input.pressed(KeyCode::ArrowRight) {
            direction.x += 1.0;
        }

        if direction.length() > 0.0 {
            transform.translation += direction.normalize() * speed.0 * time.delta_secs();
        }

        transform.translation.x = transform.translation.x.clamp(-BOUNDS_X, BOUNDS_X);
        transform.translation.y = transform.translation.y.clamp(-BOUNDS_Y, BOUNDS_Y);
    }
}
