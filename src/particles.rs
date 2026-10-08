use crate::components::*;
use bevy::prelude::*;
use rand::RngExt;

pub struct ParticlePlugin;

impl Plugin for ParticlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (update_particles,)
                .run_if(in_state(GameState::InGame))
                .run_if(in_state(PauseState::Off)),
        );
    }
}

pub fn spawn_burst(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    position: Vec3,
    color: Color,
    count: u32,
) {
    let mut rng = rand::rng();
    for _ in 0..count {
        let angle = rng.random_range(0.0..std::f32::consts::TAU);
        let speed = rng.random_range(50.0..200.0);
        let velocity = Vec3::new(angle.cos(), angle.sin(), 0.0);
        let size = rng.random_range(2.0..5.0);

        commands.spawn((
            Particle,
            OnGameScreen,
            Velocity(velocity),
            Speed(speed),
            Lifetime(Timer::from_seconds(
                rng.random_range(0.5..1.2),
                TimerMode::Once,
            )),
            Mesh2d(meshes.add(Rectangle::new(size, size))),
            MeshMaterial2d(materials.add(ColorMaterial::from(color))),
            Transform::from_translation(position),
        ));
    }
}

fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<
        (
            Entity,
            &mut Transform,
            &Velocity,
            &Speed,
            &mut Lifetime,
            &mut MeshMaterial2d<ColorMaterial>,
        ),
        (With<Particle>, Without<Dead>),
    >,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    for (entity, mut transform, velocity, speed, mut lifetime, material_handle) in &mut query {
        lifetime.0.tick(time.delta());

        if lifetime.0.is_finished() {
            commands.entity(entity).insert(Dead);
            continue;
        }

        // Move
        transform.translation += velocity.0 * speed.0 * time.delta_secs();

        // Fade out
        if let Some(mut material) = materials.get_mut(material_handle.0.id()) {
            let pct = lifetime.0.fraction_remaining();
            material.color.set_alpha(pct);
        }
    }
}
