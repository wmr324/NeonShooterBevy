// assets/shaders/grid_shader.wgsl

struct GridMaterial {
    color_a: vec4<f32>,
    color_b: vec4<f32>,
    grid_size: f32,
    line_thickness: f32,
    time: f32,
    camera_pos: vec2<f32>,
};

@group(2) @binding(0) var<uniform> material: GridMaterial;

struct FragmentInput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(2) uv: vec2<f32>,
};

@fragment
fn fragment(in: FragmentInput) -> @location(0) vec4<f32> {
    let camera_pos = material.camera_pos;
    
    let parallax_factor = 0.2;
    let world_pos = in.world_position.xy;
    let static_pos = world_pos + (camera_pos * parallax_factor);

    let grid_uv = fract(static_pos / material.grid_size);
    
    let dist_to_edge = min(
        min(grid_uv.x, 1.0 - grid_uv.x),
        min(grid_uv.y, 1.0 - grid_uv.y)
    ) * material.grid_size;
    
    let line_intensity = smoothstep(material.line_thickness, 0.0, dist_to_edge);
    
    let pulse = 0.85 + 0.15 * sin(material.time * 2.0);
    let color_mix = sin(static_pos.y * 0.0005 + material.time * 0.2) * 0.5 + 0.5;
    let final_neon_color = mix(material.color_a, material.color_b, color_mix);
    
    let glow = exp(-dist_to_edge * 0.1) * 0.05;
    let grid_final = final_neon_color * (line_intensity + glow) * pulse;

    let uv_centered = in.uv * 2.0 - 1.0;
    let central_dist = length(uv_centered);
    let vignette = smoothstep(1.3, 0.4, central_dist);

    let background_base = vec4<f32>(0.01, 0.01, 0.03, 1.0);
    
    return (background_base + grid_final) * vignette;
}