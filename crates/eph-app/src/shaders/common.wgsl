// Shared uniform block. Every position is camera-relative (floating origin), so f32 is
// plenty even though the world spans the whole solar system.
struct Body {
    center: vec4<f32>,  // xyz camera-relative centre, w radius
    color: vec4<f32>,   // rgb albedo, w style id
    atmo: vec4<f32>,    // x atmosphere height, y density multiplier, z unused, w (|c|-R)(|c|+R)
    rx: vec4<f32>,      // body-fixed -> inertial rotation, columns
    ry: vec4<f32>,
    rz: vec4<f32>,
    tint: vec4<f32>,    // Rayleigh tint multiplier
};

struct Globals {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    cam_fwd: vec4<f32>,   // xyz forward, w near plane
    sun: vec4<f32>,       // xyz camera-relative Sun centre, w Sun radius
    light: vec4<f32>,     // xyz direction to the Sun at the vessel, w sunlight visibility
    params: vec4<f32>,    // x time, y exposure, z body count
    bodies: array<Body, 16>,
};

@group(0) @binding(0) var<uniform> g: Globals;

fn tonemap(c: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(1.0) - exp(-c * g.params.y);
}
