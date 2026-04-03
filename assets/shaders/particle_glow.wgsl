// Additive radial glow для мелких mesh-частиц (пыль при ударе и т.п.).
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct ParticleMaterial {
    color: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> material: ParticleMaterial;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let center = vec2<f32>(0.5, 0.5);
    let dist = distance(mesh.uv, center) * 2.0;
    let radial = 1.0 - smoothstep(0.0, 1.0, dist);
    let glow = pow(1.0 - dist, 3.0);
    let intensity = radial * 0.7 + glow * 0.5;
    let brightness = 1.0 + glow * 0.5;
    let final_rgb = material.color.rgb * brightness;
    let final_alpha = material.color.a * intensity;
    return vec4<f32>(final_rgb, final_alpha);
}
