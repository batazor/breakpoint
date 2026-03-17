shader_type canvas_item;
render_mode blend_mix, unshaded;

// Base textures
uniform sampler2D texture_albedo : source_color;
uniform sampler2D texture_noise : repeat_enable;
uniform sampler2D texture_foam : source_color, repeat_enable;
uniform sampler2D shore_mask : repeat_disable;

// Animation and look controls
uniform float time_scale : hint_range(0.0, 4.0, 0.01) = 1.0;
uniform float wave_speed : hint_range(0.0, 4.0, 0.01) = 1.0;
uniform float distortion_strength : hint_range(0.0, 0.08, 0.001) = 0.012;
uniform float foam_intensity : hint_range(0.0, 2.0, 0.01) = 0.85;
uniform float foam_width : hint_range(0.01, 1.0, 0.01) = 0.28;
uniform vec3 water_tint = vec3(0.78, 0.92, 1.0);
uniform float opacity : hint_range(0.0, 1.0, 0.01) = 1.0;
uniform vec2 uv_offset = vec2(0.0, 0.0);
uniform float phase_offset : hint_range(0.0, 6.28318, 0.001) = 0.0;
uniform float foam_anim_speed : hint_range(0.0, 24.0, 0.5) = 8.0;
uniform float foam_frame_count : hint_range(1.0, 144.0, 1.0) = 48.0;

const float TWO_PI = 6.28318530718;
const vec2 ISO_FLOW_A = vec2(0.8944272, 0.4472136);
const vec2 ISO_FLOW_B = vec2(-0.5144958, 0.8574929);

vec3 desaturate(vec3 color, float amount) {
	float luma = dot(color, vec3(0.299, 0.587, 0.114));
	return mix(color, vec3(luma), amount);
}

void fragment() {
	float t = (TIME * time_scale) + phase_offset;
	vec2 base_uv = UV;
	vec2 flow_uv = UV + uv_offset;

	// Two scrolling noise layers create subtle, non-uniform water flow.
	vec2 noise_uv_a = flow_uv * 2.15 + ISO_FLOW_A * (t * wave_speed * 0.045);
	vec2 noise_uv_b = flow_uv * 3.75 + ISO_FLOW_B * (t * wave_speed * 0.032);
	float noise_a = texture(texture_noise, noise_uv_a).r;
	float noise_b = texture(texture_noise, noise_uv_b).r;

	// A small sinusoidal wave keeps the motion smooth and gently looping.
	float wave_a = sin(dot(flow_uv, vec2(3.2, 4.8)) * TWO_PI + t * wave_speed);
	float wave_b = sin(dot(flow_uv, vec2(-2.4, 3.6)) * TWO_PI - t * wave_speed * 0.82);
	vec2 wave_offset = vec2(wave_a, wave_b) * 0.0035;

	// Combine layered noise and wave motion into a subtle UV distortion.
	vec2 distortion = ((vec2(noise_a, noise_b) - 0.5) * 2.0) * distortion_strength;
	distortion += wave_offset * distortion_strength * 0.6;

	// Distort only inside the tile shape. Clamp avoids wrapped corner artifacts.
	vec2 water_uv = clamp(base_uv + distortion + ISO_FLOW_A * (t * wave_speed * 0.015), vec2(0.001), vec2(0.999));
	vec4 water_sample = texture(texture_albedo, water_uv);
	float tile_alpha = texture(texture_albedo, base_uv).a;

	// Layered shimmer/current terms make movement readable even on subtle painted albedo.
	float current_large = 0.5 + 0.5 * sin(dot(flow_uv, vec2(2.1, 1.7)) * TWO_PI + t * wave_speed * 0.75);
	float current_small_a = texture(texture_noise, flow_uv * 5.6 + ISO_FLOW_A * (t * wave_speed * 0.085)).r;
	float current_small_b = texture(texture_noise, flow_uv * 7.4 + ISO_FLOW_B * (t * wave_speed * 0.068)).r;
	float shimmer = smoothstep(0.5, 0.82, (current_small_a * 0.5) + (current_small_b * 0.35) + (current_large * 0.25));
	float trough = smoothstep(0.18, 0.78, noise_a * 0.6 + noise_b * 0.4);

	// Build water color from a stable blue base first.
	// The albedo texture only adds painted detail, so broken/black RGB import
	// cannot turn the whole ocean black.
	float albedo_luma = dot(water_sample.rgb, vec3(0.299, 0.587, 0.114));
	vec3 deep_water = mix(vec3(0.06, 0.18, 0.34), water_tint, 0.45);
	vec3 shallow_water = mix(vec3(0.12, 0.32, 0.56), water_tint, 0.72);
	vec3 painted_water = max(water_sample.rgb * water_tint, shallow_water * 0.82);
	float painted_presence = smoothstep(0.03, 0.22, albedo_luma + water_sample.a * 0.35);
	vec3 water_color = mix(deep_water, painted_water, painted_presence);
	water_color += vec3(0.055, 0.085, 0.095) * shimmer;
	water_color -= vec3(0.018, 0.022, 0.028) * (1.0 - trough);
	water_color = clamp(water_color, vec3(0.0), vec3(1.0));
	float water_alpha = tile_alpha;

	// Shoreline mask: 1.0 near land, 0.0 in deep water.
	float shore = texture(shore_mask, base_uv).r;
	float shore_fade = smoothstep(max(0.0, 1.0 - foam_width), 1.0, shore);

	// Foam uses the same distortion family but a different drift to avoid obvious tiling.
	vec2 foam_base = flow_uv * vec2(1.28, 1.16) + distortion * 0.75 + ISO_FLOW_B * (t * wave_speed * 0.028);
	float frame_index = mod(TIME * foam_anim_speed, foam_frame_count);
	float frames_per_row = foam_frame_count;
	float rows = 3.0;
	vec2 foam_uv = vec2(
		(frame_index + fract(foam_base.x)) / frames_per_row,
		fract(foam_base.y) / rows
	);
	vec4 foam_sample = texture(texture_foam, foam_uv);

	// Gentle pulsing and breakup keep foam alive without looking cartoonish.
	float foam_pulse = 0.88 + 0.12 * sin(dot(flow_uv, vec2(1.6, 2.2)) * TWO_PI + t * wave_speed * 1.15);
	float foam_breakup = mix(0.8, 1.15, noise_b);
	float foam_alpha = foam_sample.a * shore_fade * foam_intensity * foam_pulse * foam_breakup * tile_alpha;

	// Foam is brighter and more desaturated than the underlying water.
	vec3 foam_color = desaturate(foam_sample.rgb, 0.78);
	foam_color = mix(foam_color, vec3(1.0), 0.22);
	foam_color *= 1.08;

	// Final blend: tinted water plus foam overlay, preserving alpha.
	vec3 final_rgb = min(water_color + foam_color * foam_alpha, vec3(1.0));
	float final_alpha = clamp(water_alpha + foam_alpha * (1.0 - water_alpha), 0.0, 1.0) * opacity;

	COLOR = vec4(final_rgb, final_alpha);
}
