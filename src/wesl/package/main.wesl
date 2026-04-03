// Зеркало `assets/shaders/grid_highlight.wgsl` для WESL (`wesl compile package::main`).
// Сборка: см. `build.rs` и https://wesl-lang.dev/docs/Getting-Started-Rust

#import bevy_sprite::{
    mesh2d_vertex_output::VertexOutput,
    mesh2d_view_bindings::view,
}

#ifdef TONEMAP_IN_SHADER
#import bevy_core_pipeline::tonemapping
#endif

struct GridHighlightUniform {
    mode: u32,
    time: f32,
    _pad: vec2<f32>,
    color_hover: vec4<f32>,
    color_valid: vec4<f32>,
    color_invalid: vec4<f32>,
    color_path: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> material: GridHighlightUniform;

fn pick_color(m: u32) -> vec4<f32> {
    if m == 0u {
        return material.color_hover;
    }
    if m == 1u {
        return material.color_valid;
    }
    if m == 2u {
        return material.color_invalid;
    }
    return material.color_path;
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let uv = mesh.uv;
    let ax = min(uv.x, 1.0 - uv.x);
    let ay = min(uv.y, 1.0 - uv.y);
    let edge_dist = min(ax, ay);
    let border = 1.0 - smoothstep(0.02, 0.11, edge_dist);
    let fill = smoothstep(0.02, 0.14, edge_dist);

    let base = pick_color(material.mode);
    let pulse = 0.78 + 0.22 * sin(material.time * 5.0);
    let inner_a = base.a * (0.22 + 0.18 * fill);
    let border_a = base.a * (0.42 + 0.2 * border);
    var a = max(inner_a, border_a) * pulse;
    a = clamp(a, 0.0, 1.0);

    var out = vec4<f32>(base.rgb, a);

#ifdef TONEMAP_IN_SHADER
    out = tonemapping::tone_mapping(out, view.color_grading);
#endif
    return out;
}
