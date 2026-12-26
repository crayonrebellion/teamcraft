// The look "Color pencils": a drawing on paper. This file is a part of `shaders.wgsl`, which calls the four functions at the end.

fn has_pencils() -> bool { return u.sun_color.w == 4.0; }

const PAPER = vec3f(0.975, 0.960, 0.925);

// Changes a color of the screen into the scene color that gives it after the last step in `finish.wgsl`.
fn for_screen(color: vec3f) -> vec3f {
    let y = min(color * color, vec3f(0.97));
    let b = 0.03 - 0.59 * y;
    let a = 2.51 - 2.43 * y;
    return (sqrt(b * b + 0.56 * a * y) - b) / (2.0 * a);
}

// One layer of short strokes with almost the same direction. `cover` is the part of the paper with pencil on it.
fn stroke_layer(place: vec2f, count: f32, angle: f32, cover: f32) -> f32 {
    let p = place * count;
    let along = p.x * cos(angle) + p.y * sin(angle);
    let across = p.y * cos(angle) - p.x * sin(angle) + (soft_noise(p * 0.06 + angle) - 0.5) * 2.2 + (soft_noise(p * 0.45) - 0.5) * 0.35;
    let line = floor(across);
    let start = hash21(vec2f(line, angle * 7.0 + 3.0));
    // Each line has many strokes. A stroke is strong at its start and weak at its end.
    let part = along / (9.0 + 9.0 * start) + start * 31.0;
    let stroke = hash21(vec2f(floor(part), line + 0.5));
    let f = fract(part);
    let pressure = (0.45 + 0.75 * stroke) * smoothstep(0.0, 0.07, f) * (1.0 - 0.75 * smoothstep(0.45, 1.0, f));
    let middle = 0.5 + (stroke - 0.5) * 0.35;
    let width = cover * (0.45 + 0.75 * pressure);
    let far = abs(fract(across) - middle) * 2.0;
    return (1.0 - smoothstep(width - 0.32, width + 0.32, far)) * (0.35 + 0.75 * pressure);
}

// The strokes have almost the same size on the screen for all distances. `dot_size` is the size of one point of the screen.
fn strokes(place: vec2f, dot_size: f32, angle: f32, cover: f32) -> f32 {
    if (cover < 0.01) { return 0.0; }
    let level = clamp(-log2(max(dot_size, 0.00001) * 3.7), 1.0, 9.0);
    let low = floor(level);
    return mix(stroke_layer(place, exp2(low), angle, cover), stroke_layer(place, exp2(low + 1.0), angle, cover), smoothstep(0.25, 0.75, level - low));
}

// Draws one point. `paint`: its color, `lit`: 0 in the shadow and 1 in the sun, `line`: the strength of an edge line, `screen`: the point on the paper.
fn draw_point(paint: vec3f, lit: f32, line: f32, place: vec2f, dot_size: f32, screen: vec2f) -> vec3f {
    let grain = 0.74 + 0.52 * (0.6 * soft_noise(screen * 0.55) + 0.4 * hash21(floor(screen)));
    let p = sqrt(max(paint, vec3f(0.0)));
    let gray = dot(p, vec3f(0.30, 0.59, 0.11));
    // The first layer has the color, and a darker pencil of the same color makes the shadows.
    let high = max(p.x, max(p.y, p.z));
    let pure = mix(vec3f(gray), p, 1.40) / max(high, 0.05);
    let color = saturate(pure * mix(0.46, 0.97, smoothstep(0.05, 0.80, high)));
    let range = high - min(p.x, min(p.y, p.z));
    let dark = saturate(1.05 - gray * mix(0.60, 1.30, lit));
    let first = strokes(place, dot_size, 0.85, 0.30 + 0.42 * smoothstep(0.05, 0.60, max(dark, range * 1.4)));
    let second = strokes(place + 31.0, dot_size, 0.35, 0.60 * smoothstep(0.15, 0.80, dark));
    let third = strokes(place + 67.0, dot_size, -0.60, 0.80 * smoothstep(0.45, 0.95, dark));
    var result = mix(PAPER, color, saturate((0.34 + first * 0.52) * grain * smoothstep(0.0, 0.25, 1.06 - gray + range)));
    result *= mix(vec3f(1.0), mix(color, vec3f(0.62, 0.58, 0.72), 0.35), saturate(second * 0.52 * grain));
    result *= mix(vec3f(1.0), mix(color * 0.6, vec3f(0.36, 0.33, 0.50), 0.45), saturate(third * 0.55 * grain));
    return mix(result, color * 0.30 + vec3f(0.07, 0.05, 0.08), saturate(line * 0.80 * grain));
}

// A line with one changing width, such as a line from a hand. `far` is the distance to the edge in points of the screen.
fn pencil_line(far: f32, place: vec2f, width: f32) -> f32 {
    let press = soft_noise(place * 2.3 + 5.0);
    return (1.0 - smoothstep(width * (0.5 + press * 0.7), width * (0.5 + press * 0.7) + 1.0, far)) * (0.45 + 0.75 * press);
}

// Far places become light, and then only paper stays. A dark night makes the complete paper dark.
fn on_paper(color: vec3f, relative: vec3f, bright: f32) -> vec3f {
    let night = mix(vec3f(0.27, 0.29, 0.38), vec3f(1.0), smoothstep(0.02, 0.60, bright));
    let day = smoothstep(0.02, 0.34, dot(u.sky_horizon.rgb, vec3f(0.30, 0.59, 0.11)));
    let horizon = PAPER * mix(vec3f(0.27, 0.29, 0.38), vec3f(1.0), day);
    let distance = length(relative);
    if (u.fog.z > 0.5) { return for_screen(mix(color * vec3f(0.62, 0.86, 0.90), vec3f(0.30, 0.50, 0.54), 1.0 - exp(-distance * 0.06))); }
    return for_screen(mix(color * night, horizon, smoothstep(u.fog.x, u.fog.y, distance)));
}

// MARK: The four parts of a picture

// `total`: the light on this place, `dots`: the size of one point of the screen on the picture of the block
fn pencil_block(in: BlockVertex, paint: vec4f, total: vec3f, dots: vec2f) -> vec4f {
    let world = in.relative + u.camera.xyz;
    let n = abs(normalize(in.normal));
    var place = world.xz;
    if (n.x > 0.7) { place = world.zy; } else if (n.z > 0.7) { place = world.xy; }
    let bright = dot(total, vec3f(0.30, 0.59, 0.11));
    let shine = select(0.0, 1.0 - paint.a, (in.flags & 4u) != 0u);
    // The edges of the blocks. Plants have no block edges.
    let edge = (0.5 - abs(fract(in.uv) - 0.5)) / dots;
    let is_near = 1.0 - smoothstep(0.02, 0.10, max(dots.x, dots.y));
    var line = pencil_line(min(edge.x, edge.y), place, 1.1) * is_near * select(0.66, 0.30, n.y > 0.7);
    if ((in.flags & 2u) != 0u) {
        line = 0.0;
        // A plant uses the place on its own picture, because it stands on the ground.
        if (n.y > 0.7) {
            place = vec2f(in.uv.x + floor(world.x) * 1.7 + floor(world.z) * 2.3, in.uv.y);
            // The line around a plant is where a point near this one is clear.
            let step = min(dots * 1.6, vec2f(0.03));
            var least = 1.0;
            for (var i = 0; i < 4; i++) {
                let way = vec2f(f32(i & 1) * 2.0 - 1.0, f32(i >> 1u) * 2.0 - 1.0);
                least = min(least, textureSampleLevel(paints, paint_sampler, in.uv + way * step, in.paint, 0.0).a);
            }
            line = (1.0 - smoothstep(0.35, 0.65, least)) * 0.72 * is_near;
        }
    }
    line = max(line, (1.0 - in.open) * 0.18);
    if (u.chosen.w > 0.5) {
        let near = in.relative - u.chosen.xyz;
        if (all(near > vec3f(-0.02)) && all(near < vec3f(1.02))) { line = max(line, pencil_line(min(edge.x, edge.y), place, 4.0 + u.chosen.w * 4.0)); }
    }
    let drawing = draw_point(mix(paint.rgb, paint.rgb * 1.6, shine), max(smoothstep(0.12, 1.15, bright), shine), line, place, sqrt(dots.x * dots.y), in.position.xy);
    return vec4f(on_paper(drawing, in.relative, max(bright, shine)), 1.0);
}

fn pencil_shape(in: ShapeVertex, paint: vec3f, light: vec3f, glow: f32, dots: vec2f) -> vec4f {
    let bright = dot(light, vec3f(0.30, 0.59, 0.11));
    let size = max(in.side.xy, vec2f(1.0));
    let edge = min(in.grid, size - in.grid) / max(dots, vec2f(0.00001));
    let place = in.grid / 16.0 + in.side.w * 3.0;
    let line = pencil_line(min(edge.x, edge.y), place * 3.0, 1.4);
    let drawing = draw_point(paint, max(smoothstep(0.12, 1.15, bright), saturate(glow)), line, place, max(dots.x, dots.y) / 16.0, in.position.xy);
    return vec4f(on_paper(drawing, in.relative, max(bright, saturate(glow))), 1.0);
}

// `wave`: 0 for light water and 1 for the dark lines of the waves
fn pencil_water(in: BlockVertex, wave: f32, shadow: f32, dots: vec2f) -> vec4f {
    let world = in.relative + u.camera.xyz;
    let sky = in.light.x;
    let bright = dot(u.ambient_color.rgb * sky + u.sun_color.rgb * 0.4 * shadow * sky + in.light.yzw * in.light.yzw * 1.6, vec3f(0.30, 0.59, 0.11));
    let drawing = draw_point(mix(vec3f(0.42, 0.72, 0.86), vec3f(0.10, 0.36, 0.56), wave), 0.35 + 0.5 * shadow, 0.0, vec2f(world.x + world.z * 0.2, world.z * 0.6 + world.y), max(dots.x, dots.y), in.position.xy);
    return vec4f(on_paper(drawing, in.relative, bright), 0.88);
}

// `d`: the direction, `change`: its change between two points of the screen
fn pencil_sky(color: vec3f, d: vec3f, change: vec3f, screen: vec2f) -> vec4f {
    if (u.fog.z > 0.5) { return vec4f(on_paper(PAPER, d * 60.0, 1.0), 1.0); }
    let seen = saturate((color * (2.51 * color + 0.03)) / (color * (2.43 * color + 0.59) + 0.14));
    let gray = dot(sqrt(seen), vec3f(0.30, 0.59, 0.11));
    let day = smoothstep(0.02, 0.34, dot(u.sky_horizon.rgb, vec3f(0.30, 0.59, 0.11)));
    // The clouds are paper without strokes. The strokes become fewer near the ground.
    let blue = smoothstep(0.03, 0.16, sqrt(seen.z) - sqrt(seen.x)) * smoothstep(0.0, 0.30, d.y);
    let part = max(blue * 0.95, (1.0 - day) * 0.75) * (1.0 - smoothstep(0.75, 0.95, gray) * day);
    let drawing = draw_point(mix(vec3f(1.0), mix(seen, vec3f(0.22, 0.52, 0.86), 0.7 * day), part), 1.0, 0.0, vec2f(atan2(d.x, -d.z), d.y) * 2.0, max(change.x, max(change.y, change.z)) * 2.0, screen);
    return vec4f(for_screen(drawing * mix(vec3f(0.27, 0.29, 0.38), vec3f(1.0), day)), 1.0);
}
