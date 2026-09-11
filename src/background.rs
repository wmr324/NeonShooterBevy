use bevy::{
    asset::Asset,
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

#[derive(Clone, Copy, Debug, ShaderType)]
pub struct GridMaterialUniform {
    pub color_a: LinearRgba,
    pub color_b: LinearRgba,
    pub grid_size: f32,
    pub line_thickness: f32,
    pub time: f32,
    pub camera_pos: Vec2,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct GridMaterial {
    #[uniform(0)]
    pub data: GridMaterialUniform,
}

impl Material2d for GridMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path("shaders/grid_shader.wgsl".into())
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Opaque
    }
}

#[derive(Component)]
pub struct BackgroundQuad;

#[derive(Component)]
pub struct BackgroundMaterialHandle(pub Handle<GridMaterial>);

pub struct BackgroundPlugin;

impl Plugin for BackgroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<GridMaterial>::default())
            .add_systems(Startup, setup_grid_background)
            .add_systems(Update, (update_grid_time, update_grid_camera));
    }
}

fn setup_grid_background(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<GridMaterial>>,
) {
    let material = materials.add(GridMaterial {
        data: GridMaterialUniform {
            color_a: LinearRgba::new(0.0, 0.9, 1.0, 1.0),
            color_b: LinearRgba::new(1.0, 0.0, 0.8, 1.0),
            grid_size: 70.0,
            line_thickness: 1.8,
            time: 0.0,
            camera_pos: Vec2::ZERO,
        },
    });

    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(20000.0, 20000.0))),
        MeshMaterial2d(material.clone()),
        Transform::from_xyz(0.0, 0.0, -100.0),
        BackgroundQuad,
        BackgroundMaterialHandle(material),
    ));
}

fn update_grid_time(time: Res<Time>, mut materials: ResMut<Assets<GridMaterial>>) {
    for (_, material) in materials.iter_mut() {
        material.data.time = time.elapsed_secs();
    }
}

fn update_grid_camera(
    camera_q: Query<&Transform, (With<Camera2d>, Without<BackgroundQuad>)>,
    background_q: Query<&BackgroundMaterialHandle, With<BackgroundQuad>>,
    mut materials: ResMut<Assets<GridMaterial>>,
) {
    let Ok(camera_transform) = camera_q.single() else {
        return;
    };

    let Ok(background_handle) = background_q.single() else {
        return;
    };

    if let Some(mut material) = materials.get_mut(&background_handle.0) {
        material.data.camera_pos = camera_transform.translation.xy();
    }
}
