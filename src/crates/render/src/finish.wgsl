// Changes the bright scene colors into screen colors.

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;

struct ScreenVertex { @builtin(position) position: vec4f, @location(0) uv: vec2f }

@vertex fn screen_vertex(@builtin(vertex_index) vid: u32) -> ScreenVertex {
    let p = vec2f(f32((vid << 1u) & 2u), f32(vid & 2u));
    return ScreenVertex(vec4f(p * 2.0 - 1.0, 0.0, 1.0), vec2f(p.x, 1.0 - p.y));
}

fn finished(uv: vec2f) -> vec3f {
    var c = textureSampleLevel(scene, scene_sampler, uv, 0.0).rgb;
    c = saturate((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14));
    c = mix(vec3f(dot(c, vec3f(0.2126, 0.7152, 0.0722))), c, 0.94);
    let d = uv - 0.5;
    return c * (1.0 - dot(d, d) * 0.28);
}

@fragment fn finish_linear(in: ScreenVertex) -> @location(0) vec4f { return vec4f(finished(in.uv), 1.0); }

// For a screen format that does not change linear light into screen values.
@fragment fn finish_encoded(in: ScreenVertex) -> @location(0) vec4f {
    let c = finished(in.uv);
    return vec4f(select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308)), 1.0);
}
