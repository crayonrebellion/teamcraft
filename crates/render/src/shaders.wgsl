// The shader code of the world. The renderer compiles this text when the game starts.

struct Uniforms {
    view_projection: mat4x4f,
    inverse_view_projection: mat4x4f,
    shadow_matrix: mat4x4f,
    sun_direction: vec4f,   // w: shadow strength
    sun_color: vec4f,       // w: the style of all pictures, with the numbers of the enum `Style`
    ambient_color: vec4f,   // w: night sight
    sky_top: vec4f,
    sky_horizon: vec4f,     // w: quantity of stars
    camera: vec4f,          // xyz: position, w: time in seconds
    fog: vec4f,             // x: start, y: end, z: 1 when the camera is in water, w: quantity of clouds
    chosen: vec4f,          // xyz: relative corner of the selected block, w: 1 when there is one
}

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var paints: texture_2d_array<f32>;
@group(0) @binding(2) var paint_sampler: sampler;
@group(1) @binding(0) var<uniform> origin: vec4f;
@group(2) @binding(0) var shadow_map: texture_depth_2d;
@group(2) @binding(1) var shadow_sampler: sampler_comparison;

struct Quad { @location(0) place: u32, @location(1) look: u32, @location(2) corners: vec4u }

struct BlockVertex {
    @builtin(position) position: vec4f,
    @location(0) relative: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) light: vec4f,
    @location(4) open: f32,
    @location(5) @interpolate(flat) paint: u32,
    @location(6) @interpolate(flat) flags: u32,
}

fn hash21(place: vec2f) -> f32 {
    var p = fract(place * vec2f(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x);
}

fn soft_noise(p: vec2f) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2f(1.0, 0.0)), f.x), mix(hash21(i + vec2f(0.0, 1.0)), hash21(i + vec2f(1.0, 1.0)), f.x), f.y);
}

fn cloud_noise(p: vec2f) -> f32 { return soft_noise(p) * 0.55 + soft_noise(p * 2.1 + 7.0) * 0.28 + soft_noise(p * 4.3 + 3.0) * 0.17; }

fn place_corner(vid: u32, q: Quad) -> BlockVertex {
    let face = (q.place >> 21u) & 15u;
    let base = vec3f(f32(q.place & 31u), f32((q.place >> 12u) & 511u), f32((q.place >> 6u) & 31u));
    let size = vec2f(f32(((q.look >> 10u) & 31u) + 1u), f32(((q.look >> 15u) & 31u) + 1u));

    let open = q.corners >> vec4u(24u);
    let turn = open.x + open.w > open.y + open.z;
    let reverse = face == 0u || face == 2u || face == 5u || face == 8u || face == 9u;
    var orders = array<vec4u, 4>(vec4u(0u, 1u, 2u, 3u), vec4u(1u, 3u, 0u, 2u), vec4u(0u, 2u, 1u, 3u), vec4u(1u, 0u, 3u, 2u));
    let c = orders[select(0u, 1u, turn) + select(0u, 2u, reverse)][vid];
    var corner = vec2f(f32(c & 1u), f32(c >> 1u));

    var out: BlockVertex;
    var p: vec3f;
    if (face >= 10u) {
        // A slope goes up in one of four directions.
        var ways = array<vec2f, 4>(vec2f(0.0, -1.0), vec2f(1.0, 0.0), vec2f(0.0, 1.0), vec2f(-1.0, 0.0));
        let way = ways[face - 10u];
        let level = 0.5 + way * (corner.y - 0.5) + vec2f(-way.y, way.x) * (corner.x - 0.5);
        p = base + vec3f(level.x, corner.y, level.y);
        out.normal = normalize(vec3f(-way.x, 1.0, -way.y));
        out.uv = vec2f(corner.x, 1.0 - corner.y);
    } else if (face >= 6u) {
        let along = 0.12 + corner.x * 0.76;
        p = base + vec3f(along, corner.y, select(1.0 - along, along, (face & 1u) == 0u));
        out.normal = vec3f(0.0, 1.0, 0.0);
        out.uv = vec2f(corner.x, 1.0 - corner.y);
    } else {
        let axis = face >> 1u;
        let side = select(0.0, 1.0, (face & 1u) == 0u);
        let n = vec3f(f32(axis == 0u), f32(axis == 1u), f32(axis == 2u));
        let tangent_u = select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 0.0, 1.0), axis == 0u);
        let tangent_v = select(vec3f(0.0, 1.0, 0.0), vec3f(0.0, 0.0, 1.0), axis == 1u);
        out.normal = n * (side * 2.0 - 1.0);
        if ((q.place & 0x80000000u) != 0u) {
            var low = vec2f(f32((q.look >> 10u) & 15u), f32((q.look >> 14u) & 15u));
            let high = vec2f(f32(((q.look >> 18u) & 15u) + 1u), f32(((q.look >> 22u) & 15u) + 1u));
            if ((q.look & 0x80000000u) != 0u) {
                if (corner.x == low.y) { corner.y = 0.0; }
                low.y = 0.0;
            }
            out.uv = mix(low, high, corner) / 16.0;
            p = base + n * f32((q.look >> 26u) & 31u) / 16.0 + tangent_u * out.uv.x + tangent_v * out.uv.y;
        } else {
            p = base + n * side + tangent_u * corner.x * size.x + tangent_v * corner.y * size.y;
            out.uv = corner * size;
        }
        if (axis != 1u) { out.uv.y = -out.uv.y; }
        let is_top = face == 2u || (axis != 1u && corner.y > 0.5);
        if ((q.place & (1u << 25u)) != 0u && is_top) { p.y -= 0.12; }
        if ((q.place & (1u << 30u)) != 0u && is_top) { p.y -= 0.78; }
    }
    if ((q.place & (1u << 28u)) != 0u && corner.y > 0.5) {
        let w = base + origin.xyz + u.camera.xyz;
        p.x += sin(u.camera.w * 1.7 + w.x * 0.7 + w.z * 0.4) * 0.06;
        p.z += cos(u.camera.w * 1.3 + w.z * 0.6) * 0.05;
    }
    let l = q.corners[c];
    out.light = vec4f(f32(l & 63u), f32((l >> 6u) & 63u), f32((l >> 12u) & 63u), f32((l >> 18u) & 63u)) / 60.0;
    out.open = f32((l >> 24u) & 3u) / 3.0;
    out.relative = p + origin.xyz;
    out.position = u.view_projection * vec4f(out.relative, 1.0);
    out.paint = q.look & 1023u;
    out.flags = q.place >> 25u;
    return out;
}

@vertex fn block_vertex(@builtin(vertex_index) vid: u32, q: Quad) -> BlockVertex { return place_corner(vid, q); }

// Large pixels keep hard edges near the camera. Far pixels use the usual smooth picture.
fn paint_at(uv: vec2f, layer: u32) -> vec4f {
    let dx = dpdx(uv);
    let dy = dpdy(uv);
    if (textureDimensions(paints).x > 64u) { return textureSampleGrad(paints, paint_sampler, uv, layer, dx, dy); }
    let place = uv * 64.0;
    let width = clamp((abs(dx) + abs(dy)) * 64.0, vec2f(0.0001), vec2f(1.0));
    let seam = floor(place + 0.5);
    let sharp = (seam + clamp((place - seam) / width, vec2f(-0.5), vec2f(0.5))) / 64.0;
    return textureSampleGrad(paints, paint_sampler, sharp, layer, dx, dy);
}

// Is there no surface at this place of the picture?
fn is_hole(uv: vec2f, layer: u32, flags: u32, alpha: f32) -> bool {
    if ((flags & 2u) == 0u) { return false; }
    if (alpha < 0.5) { return true; }
    // The edge of a plant must not show the opposite side of its picture. The large squares do not have this problem.
    if ((flags & 8u) == 0u || textureDimensions(paints).x <= 64u) { return false; }
    return textureSampleLevel(paints, paint_sampler, clamp(uv, vec2f(0.008), vec2f(0.992)), layer, 0.0).a < 0.5;
}

struct ShadowVertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) paint: u32,
    @location(2) @interpolate(flat) flags: u32,
}

@vertex fn shadow_vertex(@builtin(vertex_index) vid: u32, q: Quad) -> ShadowVertex {
    let v = place_corner(vid, q);
    var out: ShadowVertex;
    out.position = u.shadow_matrix * vec4f(v.relative, 1.0);
    out.uv = v.uv;
    out.paint = v.paint;
    out.flags = v.flags;
    return out;
}

@fragment fn shadow_fragment(in: ShadowVertex) {
    let paint = paint_at(in.uv, in.paint);
    if (is_hole(in.uv, in.paint, in.flags, paint.a)) { discard; }
}

fn shadow_at(relative: vec3f, normal: vec3f) -> f32 {
    let s = u.shadow_matrix * vec4f(relative + normal * 0.09, 1.0);
    let uv = vec2f(s.x * 0.5 + 0.5, 0.5 - s.y * 0.5);
    let edge = max(abs(s.x), abs(s.y));
    if (edge > 1.0 || s.z > 1.0) { return 1.0; }
    let texel = 1.2 / f32(textureDimensions(shadow_map).x);
    var total = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) { total += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + vec2f(f32(x), f32(y)) * texel, s.z - 0.0007); }
    }
    return mix(total / 9.0, 1.0, smoothstep(0.82, 1.0, edge));
}

fn sky_color(direction: vec3f) -> vec3f {
    let color = mix(u.sky_horizon.rgb, u.sky_top.rgb, pow(saturate(direction.y), 0.55));
    let sun = saturate(dot(direction, u.sun_direction.xyz));
    return color + u.sun_color.rgb * (pow(sun, 24.0) * 0.10 + pow(sun, 5.0) * 0.05);
}

fn add_fog(color: vec3f, relative: vec3f) -> vec3f {
    let distance = length(relative);
    if (u.fog.z > 0.5) {
        return mix(color * vec3f(0.45, 0.85, 0.9), vec3f(0.02, 0.13, 0.16) * (0.2 + u.ambient_color.g), 1.0 - exp(-distance * 0.07));
    }
    let direction = relative / max(distance, 0.001);
    return mix(color, sky_color(vec3f(direction.x, max(direction.y, 0.0), direction.z)), smoothstep(u.fog.x, u.fog.y, distance));
}

const LAMP = vec3f(1.9, 1.7, 1.6);
fn least_light() -> vec3f { return vec3f(0.012, 0.016, 0.022) + u.ambient_color.w * vec3f(0.30, 0.34, 0.42); }

// Large pools of water go across many blocks, so the eye does not see a pattern that repeats.
fn wash(paint: vec3f, world: vec3f, normal: vec3f) -> vec3f {
    let n = abs(normal);
    var p = world.xz;
    if (n.x > 0.7) { p = world.zy + 40.0; } else if (n.z > 0.7) { p = world.xy + 80.0; }
    p += (vec2f(soft_noise(p * 1.3), soft_noise(p * 1.3 + 19.0)) - 0.5) * 0.9;
    let first = soft_noise(p * 0.31) * 0.62 + soft_noise(p * 0.83) * 0.28 + soft_noise(p * 3.1) * 0.10;
    let second = soft_noise(p * 0.55 + 57.0) * 0.62 + soft_noise(p * 1.4 + 23.0) * 0.28 + soft_noise(p * 4.3) * 0.10;
    let a = smoothstep(0.500, 0.515, first) * (1.0 + 0.9 * exp(-max(first - 0.5, 0.0) * 38.0));
    let b = smoothstep(0.560, 0.575, second) * (1.0 + 0.9 * exp(-max(second - 0.56, 0.0) * 38.0));
    let wet = 0.76 + a * 0.20 + b * 0.18 + (first - 0.5) * 0.5;
    let hue = mix(vec3f(1.07, 1.0, 0.90), vec3f(0.92, 1.0, 1.10), smoothstep(0.35, 0.65, soft_noise(p * 0.17 + 7.0)));
    return pow(max(paint, vec3f(0.001)), vec3f(wet)) * hue;
}

@fragment fn block_fragment(in: BlockVertex) -> @location(0) vec4f {
    let dots = max(fwidth(in.uv), vec2f(0.00001));
    let paint = paint_at(in.uv, in.paint);
    if (is_hole(in.uv, in.paint, in.flags, paint.a)) { discard; }
    let world = in.relative + u.camera.xyz;
    var color = paint.rgb * (0.9 + 0.2 * soft_noise(world.xz * 0.09 + world.y * 0.05));
    if (u.sun_color.w == 3.0) { color = wash(paint.rgb, world, in.normal); }
    let normal = normalize(in.normal);
    let light = in.light.yzw;
    let sky = in.light.x;
    let facing = saturate(dot(normal, u.sun_direction.xyz));
    var shadow = 1.0;
    if (facing > 0.0 && sky > 0.05) { shadow = shadow_at(in.relative, in.normal); }
    let sun = u.sun_color.rgb * facing * mix(1.0, shadow, u.sun_direction.w) * smoothstep(0.25, 0.8, sky);
    let ambient = u.ambient_color.rgb * (0.62 + 0.38 * normal.y) * pow(max(sky, 0.0), 1.7);
    let total = (ambient + light * light * LAMP + least_light()) * mix(0.42, 1.0, in.open) + sun * mix(0.75, 1.0, in.open);
    if (has_pencils()) { return pencil_block(in, paint, total, dots); }
    var result = color * styled_light(total);
    if ((in.flags & 4u) != 0u) { result += paint.rgb * (1.0 - paint.a) * 2.2; }
    if (u.chosen.w > 0.5) {
        let near = in.relative - u.chosen.xyz;
        if (all(near > vec3f(-0.02)) && all(near < vec3f(1.02))) {
            let edge = abs(fract(in.uv) - 0.5);
            let progress = u.chosen.w - 1.0;
            let rim = smoothstep(0.36 - progress * 0.36, 0.5, max(edge.x, edge.y));
            result += vec3f(1.0, 0.72, 0.30) * (0.05 + rim * (0.45 + progress * 0.5)) * (0.35 + u.ambient_color.g);
        }
    }
    return vec4f(add_fog(result, in.relative), 1.0);
}

struct ShapeInput {
    @location(0) point: vec3f, @location(1) normal: vec3f,
    @location(2) x: vec4f, @location(3) y: vec4f, @location(4) z: vec4f, @location(5) place: vec4f, @location(6) color: vec4f, @location(7) light: vec4f,
}

struct ShapeVertex {
    @builtin(position) position: vec4f,
    @location(0) relative: vec3f,
    @location(1) normal: vec3f,
    @location(2) @interpolate(flat) color: vec3f,
    @location(3) @interpolate(flat) light: vec4f,
    @location(4) @interpolate(flat) glow: f32,
    @location(5) grid: vec2f,
    // xy: the squares on this side of the box, z: the skin, w: the seed
    @location(6) @interpolate(flat) side: vec4f,
    @location(7) @interpolate(flat) mark: vec3f,
}

fn shape_place(s: ShapeInput) -> vec3f { return s.x.xyz * s.point.x + s.y.xyz * s.point.y + s.z.xyz * s.point.z + s.place.xyz; }

@vertex fn shape_vertex(s: ShapeInput) -> ShapeVertex {
    var out: ShapeVertex;
    let n = s.normal;
    out.relative = shape_place(s);
    out.normal = s.x.xyz * (n.x / dot(s.x.xyz, s.x.xyz)) + s.y.xyz * (n.y / dot(s.y.xyz, s.y.xyz)) + s.z.xyz * (n.z / dot(s.z.xyz, s.z.xyz));
    out.color = s.color.rgb;
    out.glow = s.place.w;
    out.light = s.light;
    // The picture starts at a corner of the box, and its squares have the same size on each side.
    let count = 2.0 * vec3f(length(s.x.xyz), length(s.y.xyz), length(s.z.xyz)) / max(s.y.w, 0.001);
    let local = (s.point + 1.0) * 0.5 * count;
    var side = vec4f(local.xy, count.xy);
    var face = 0.0;
    if (abs(n.x) > 0.5) { side = vec4f(local.zy, count.zy); face = 3.0; } else if (abs(n.y) > 0.5) { side = vec4f(local.xz, count.xz); face = 5.0; }
    out.grid = side.xy;
    out.side = vec4f(side.zw, s.x.w, s.z.w + face);
    let packed = u32(s.color.w);
    let mark = vec3f(f32(packed >> 16u), f32((packed >> 8u) & 255u), f32(packed & 255u)) / 255.0;
    out.mark = mark * mark;
    out.position = u.view_projection * vec4f(out.relative, 1.0);
    return out;
}

@vertex fn shape_shadow_vertex(s: ShapeInput) -> @builtin(position) vec4f { return u.shadow_matrix * vec4f(shape_place(s), 1.0); }

// One square of the picture on a box. x: brightness, y: part of the mark color, z: glow of the mark.
// The numbers are the same as in the list `Skin` of the figures.
fn skin_at(skin: u32, c: vec2f, size: vec2f, seed: f32) -> vec3f {
    let shift = vec2f(seed * 7.0, seed * 13.0);
    let r = hash21(c + shift);
    switch skin {
        case 1u, 25u, 26u: { // Fur: short hairs that hang down. The other two have stripes or spots.
            let column = hash21(vec2f(c.x + shift.x, 3.0));
            let hair = hash21(vec2f(c.x + shift.x, floor((c.y + column * 5.0) / 3.0) + shift.y));
            let shade = 0.84 + hair * 0.26 + r * 0.08;
            if (skin == 25u) {
                let wave = c.y + floor(hash21(vec2f(floor(c.x / 2.0) + shift.x, 9.0)) * 2.0);
                return vec3f(shade, select(0.0, 0.75, (u32(wave) % 5u) < 2u && r > 0.12), 0.0);
            }
            if (skin == 26u) { return vec3f(shade, smoothstep(0.52, 0.60, soft_noise((c + shift) * 0.24)) * 0.9, 0.0); }
            return vec3f(shade, 0.0, 0.0);
        }
        case 2u: { // Wool: small square curls
            let row = floor(c.y / 3.0);
            let p = vec2f(c.x + (row - 2.0 * floor(row / 2.0)) * 2.0, c.y);
            let q = p - 3.0 * floor(p / 3.0);
            let curl = hash21(floor(p / 3.0) + shift);
            var shade = 0.96 + curl * 0.08;
            if (q.y < 0.5) { shade -= 0.14; }
            if (q.x < 0.5 && q.y > 0.5) { shade -= 0.07; }
            if (q.x > 0.5 && q.x < 1.5 && q.y > 1.5) { shade += 0.09; }
            return vec3f(shade, 0.0, 0.0);
        }
        case 3u, 4u, 27u: { // Rows of feathers or scales. Each row covers a part of the row below it.
            // Each scale is wide at its top and becomes narrow at its lower end, so the dark gaps have the form of steps.
            let wide = select(4.0, 6.0, skin == 27u);
            let high = select(3.0, 4.0, skin == 27u);
            let row = floor(c.y / high);
            let x = c.x + (row - 2.0 * floor(row / 2.0)) * wide * 0.5;
            let q = vec2f(x - wide * floor(x / wide), c.y - high * row);
            let tone = hash21(vec2f(floor(x / wide), row) + shift);
            let side = min(q.x, wide - 1.0 - q.x);
            var shade = 0.92 + tone * 0.14 + q.y * 0.05;
            if (side < 0.5) { shade = select(select(0.66, 0.80, q.y > 0.5), 1.0, q.y > high - 1.5); } else if (q.y < 0.5) { shade = 1.10 + tone * 0.06; }
            if (skin == 3u) { return vec3f(mix(1.0, shade, 0.65), 0.0, 0.0); }
            return vec3f(shade, select(0.0, 0.5, tone > 0.82 && side > 0.5), 0.0);
        }
        case 5u: { // Wide plates, as on a belly
            let band = floor(c.y / 4.0);
            let line = c.y - band * 4.0;
            return vec3f(select(0.97 + hash21(vec2f(band, seed)) * 0.10 + r * 0.03, 0.74, line < 0.5), 0.0, 0.0);
        }
        case 6u: { // The skin of a wing: thin lines and soft areas
            let bend = floor(c.y / 5.0 + hash21(vec2f(floor(c.y / 5.0), shift.x)) * 2.0);
            let line = c.x + bend - 7.0 * floor((c.x + bend) / 7.0);
            let across = c.y + floor(c.x / 4.0) - 9.0 * floor((c.y + floor(c.x / 4.0)) / 9.0);
            let shade = 0.93 + soft_noise((c + shift) * 0.22) * 0.18 + r * 0.03;
            return vec3f(shade - select(0.0, 0.17, line < 0.5) - select(0.0, 0.09, across < 0.5), 0.0, 0.0);
        }
        case 7u: { // Cloth: threads that cross
            let odd = (u32(c.x) + u32(c.y)) % 2u == 0u;
            return vec3f(select(0.93, 1.05, odd) + r * 0.05 - select(0.0, 0.07, u32(c.y) % 5u == 0u), 0.0, 0.0);
        }
        case 8u: { return vec3f(0.92 + soft_noise((c + shift) * 0.5) * 0.16 - select(0.0, 0.14, r > 0.93), 0.0, 0.0); } // Leather
        case 9u: { // Bark
            let column = hash21(vec2f(c.x + shift.x, floor((c.y + c.x * 2.0) / 6.0)));
            return vec3f(select(0.88 + column * 0.24 + r * 0.06, 0.62, column < 0.22), 0.0, 0.0);
        }
        case 10u: { // Stone
            let area = soft_noise((c + shift) * 0.30);
            return vec3f(0.84 + floor(area * 4.0) * 0.09 + r * 0.09 - select(0.0, 0.18, abs(area - 0.5) < 0.025), 0.0, 0.0);
        }
        case 11u: { // Ice with bright cracks
            let area = soft_noise((c + shift) * 0.20);
            let crack = abs(area - 0.5) < 0.035 || abs(soft_noise((c.yx + shift) * 0.16) - 0.45) < 0.022;
            return vec3f(0.93 + area * 0.14 + r * 0.03, select(0.0, 0.8, crack), select(0.0, 0.10, crack));
        }
        case 12u: { // Leaves
            let leaf = hash21(floor((c + vec2f(floor(c.y / 2.0), 0.0)) / 2.0) + shift);
            return vec3f(0.74 + leaf * 0.42 + r * 0.08, 0.0, 0.0);
        }
        case 13u: { // Sand with long waves
            let wave = c.y + floor(soft_noise(vec2f(c.x * 0.22 + shift.x, shift.y)) * 4.0);
            let line = wave - 4.0 * floor(wave / 4.0);
            return vec3f(0.99 + r * 0.07 - select(0.0, 0.17, line < 0.5) + select(0.0, 0.05, line > 2.5), 0.0, 0.0);
        }
        case 14u: { // Metal with a rivet near each corner
            let near = min(c, size - 1.0 - c);
            let rivet = all(near > vec2f(0.5)) && all(near < vec2f(1.6)) && min(size.x, size.y) > 6.0;
            return vec3f(0.95 + hash21(vec2f(c.y, seed)) * 0.08 + r * 0.03, select(0.0, 0.7, rivet), 0.0);
        }
        case 15u: { return vec3f(0.97 + soft_noise((c + shift) * 0.4) * 0.05 + r * 0.02, 0.0, 0.0); } // Skin
        case 16u: { // Horn with rings
            return vec3f(select(0.98, 0.80, u32(c.y) % 3u == 0u) + r * 0.08, 0.0, 0.0);
        }
        case 17u: { // Crystal with flat areas that shine
            let area = floor((c.x + c.y * 1.5 + seed) / 4.0);
            let tone = hash21(vec2f(area, floor((c.x - c.y) / 5.0)) + shift);
            return vec3f(0.80 + tone * 0.36, select(0.0, 0.75, tone > 0.86), select(0.0, 0.35, tone > 0.86));
        }
        case 18u: { // A shell with large plates
            let q = c - 6.0 * floor(c / 6.0);
            let near = min(min(q.x, q.y), min(5.0 - q.x, 5.0 - q.y));
            return vec3f(select(0.98 + near * 0.07, 0.68, min(q.x, q.y) < 0.5) + r * 0.05, 0.0, 0.0);
        }
        case 19u: { // The cap of a mushroom with square spots
            let block = floor(c / 4.0);
            let tone = hash21(block + shift);
            let q = c - block * 4.0;
            let is_spot = tone > 0.66 && max(q.x, q.y) < 2.5 && min(q.x, q.y) > 0.5;
            return vec3f(0.90 + soft_noise((c + shift) * 0.35) * 0.18 + r * 0.03, select(0.0, 0.85, is_spot), select(0.0, 0.25, is_spot));
        }
        case 20u: { return vec3f(0.96 + r * 0.07 - select(0.0, 0.16, r > 0.94), 0.0, 0.0); } // Bone
        case 21u: { // Dark rock with cracks of lava
            let area = soft_noise((c + shift) * 0.24);
            let crack = abs(area - 0.5) < 0.045;
            let pulse = 0.75 + 0.25 * sin(u.camera.w * 1.6 + c.x * 0.4 + seed);
            return vec3f(0.80 + floor(area * 4.0) * 0.10 + r * 0.10, select(0.0, 0.95, crack), select(0.0, 0.75 * pulse, crack));
        }
        case 22u: { // The night sky with stars
            let star = r > 0.955;
            let pulse = 0.7 + 0.3 * sin(u.camera.w * 1.8 + r * 900.0);
            return vec3f(0.86 + soft_noise((c + shift) * 0.18) * 0.34, select(0.0, 0.9, star), select(0.0, 0.9 * pulse, star));
        }
        case 23u: { // Petals
            let row = floor(c.y / 4.0);
            let x = c.x + (row - 2.0 * floor(row / 2.0)) * 2.0;
            let q = vec2f(x - 4.0 * floor(x / 4.0), c.y - row * 4.0);
            let is_mark = hash21(vec2f(floor(x / 4.0), row) + shift) > 0.72;
            return vec3f(0.90 + q.y * 0.05 - select(0.0, 0.14, q.x < 0.5), select(0.0, 0.45 + q.y * 0.1, is_mark && q.x > 0.5), 0.0);
        }
        case 24u: { // A storm: long clouds and small flashes
            let cloud = soft_noise(vec2f(c.x * 0.14, c.y * 0.42) + shift);
            let step = floor(hash21(vec2f(floor(c.x / 2.0), shift.y)) * 3.0);
            let is_flash = abs(c.y - size.y * 0.5 - step + 1.0) < 0.6 && hash21(vec2f(floor(c.x / 9.0), shift.x)) > 0.62;
            return vec3f(0.80 + cloud * 0.38 + r * 0.03, select(0.0, 0.9, is_flash), select(0.0, 0.30, is_flash));
        }
        case 28u: { // The thick skin of a cow, a horse, or a monster
            return vec3f(0.84 + soft_noise((c + shift) * vec2f(0.45, 0.22)) * 0.24 + r * 0.09, 0.0, 0.0);
        }
        default: { return vec3f(1.0, 0.0, 0.0); }
    }
}

// The picture of a skin without hard squares. The marks stay at the same places, and their edges become soft.
fn soft_skin(skin: u32, grid: vec2f, size: vec2f, seed: f32) -> vec3f {
    let p = grid - 0.5;
    let low = floor(p);
    let f = smoothstep(vec2f(0.15), vec2f(0.85), p - low);
    let top = max(ceil(size) - 1.0, vec2f(0.0));
    let a = skin_at(skin, clamp(low, vec2f(0.0), top), size, seed);
    let b = skin_at(skin, clamp(low + vec2f(1.0, 0.0), vec2f(0.0), top), size, seed);
    let c = skin_at(skin, clamp(low + vec2f(0.0, 1.0), vec2f(0.0), top), size, seed);
    let d = skin_at(skin, clamp(low + 1.0, vec2f(0.0), top), size, seed);
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// The material of a figure in each style. x, y, z: the color, w: the part that gives light.
fn styled_paint(style: u32, skin: u32, grid: vec2f, size: vec2f, seed: f32, color: vec3f, mark: vec3f, dot_size: f32) -> vec4f {
    let shift = vec2f(seed * 7.0, seed * 13.0);
    let g = grid + shift;
    let detail = 1.0 - smoothstep(0.10, 0.45, dot_size);
    let border = min(min(grid.x, grid.y), min(size.x - grid.x, size.y - grid.y));
    let is_large = min(size.x, size.y) > 3.5;
    switch style {
        case 1u: { // Brush marks
            let bend = vec2f(soft_noise(g * 0.55), soft_noise(g * 0.55 + 31.0)) - 0.5;
            let s = soft_skin(skin, grid + bend * 2.2, size, seed);
            let hair = (soft_noise(vec2f(g.x * 3.4, g.y * 0.38) + bend * 1.5) - 0.5) * detail;
            let tone = s.x + hair * 0.24 + (soft_noise(g * 0.20) - 0.5) * 0.20;
            var c = mix(color * tone, mark, s.y);
            c = mix(c * vec3f(0.88, 0.91, 1.06), c * vec3f(1.05, 1.01, 0.95), smoothstep(0.80, 1.12, tone));
            return vec4f(c, s.z);
        }
        case 3u: { // Layers of clear color on paper, without lines
            let bend = vec2f(soft_noise(g * 0.5), soft_noise(g * 0.5 + 31.0)) - 0.5;
            let s = soft_skin(skin, grid + bend * 2.0, size, seed);
            let pool = soft_noise(g * 0.16) * 0.55 + soft_noise(g * 0.37) * 0.30 + soft_noise(g * 0.9) * 0.15;
            let level = 0.50;
            let layer = smoothstep(level - 0.012, level + 0.012, pool) * (1.0 + 1.1 * exp(-max(pool - level, 0.0) * 30.0));
            let hue = mix(vec3f(1.10, 1.0, 0.88), vec3f(0.88, 0.98, 1.14), smoothstep(0.35, 0.65, soft_noise(g * 0.12 + 9.0)));
            let pigment = clamp(mix(color * mix(1.0, s.x, 0.75) * hue, mark, s.y), vec3f(0.004), vec3f(0.95));
            let wet = 0.66 + layer * 0.16 + (pool - 0.5) * 0.6 + smoothstep(0.9, 0.15, border) * 0.30 + (soft_noise(g * 7.0) - 0.5) * 0.25 * detail;
            return vec4f(vec3f(0.98, 0.95, 0.89) * pow(pigment, vec3f(clamp(mix(wet, 1.0, s.y * 0.8), 0.3, 1.6))), s.z);
        }
        default: { // Thin color on paper with lines from a pen
            let s = soft_skin(skin, grid + (soft_noise(g * 0.6) - 0.5) * 2.0, size, seed);
            let pool = soft_noise(g * 0.22) * 0.6 + soft_noise(g * 0.55) * 0.4;
            var c = mix(color * mix(1.0, s.x, 0.5), mark, s.y);
            c = mix(vec3f(0.95, 0.89, 0.74), c, clamp(0.88 + (pool - 0.5) * 0.6 + smoothstep(1.6, 0.4, border) * 0.2, 0.3, 1.0));
            let press = 0.10 + 0.16 * soft_noise(g * 0.8);
            let line = smoothstep(press + dot_size, press, border) * 0.88;
            let is_hatch = is_large && soft_noise(g * 0.25) > 0.60 && fract((g.x + g.y) * 0.42) < 0.16;
            c = mix(c, vec3f(0.022, 0.018, 0.045), max(line, select(0.0, 0.55 * detail, is_hatch)));
            return vec4f(c, s.z);
        }
    }
}

// The light of each style: painted styles have cool shadows, and a drawing has only a small number of steps.
fn styled_light(light: vec3f) -> vec3f {
    let style = u32(u.sun_color.w);
    let bright = dot(light, vec3f(0.30, 0.59, 0.11));
    if (style == 1u) { return light * mix(vec3f(0.88, 0.91, 1.06), vec3f(1.10, 1.02, 0.86), smoothstep(0.25, 1.5, bright)); }
    if (style == 3u) { return light * mix(vec3f(0.96, 0.92, 1.12), vec3f(1.03, 1.0, 0.95), smoothstep(0.25, 1.4, bright)) * 0.94 + 0.07 * smoothstep(0.05, 0.3, bright); }
    if (style == 2u) { return mix(light, vec3f(bright), 0.35) * 0.92 + 0.10 * smoothstep(0.05, 0.3, bright); }
    return light;
}

@fragment fn shape_fragment(in: ShapeVertex) -> @location(0) vec4f {
    let n = normalize(in.normal);
    let facing = saturate(dot(n, u.sun_direction.xyz) * 0.8 + 0.2);
    var light = u.sun_color.rgb * facing * mix(1.0, shadow_at(in.relative, n), u.sun_direction.w) * smoothstep(0.25, 0.8, in.light.x);
    light += u.ambient_color.rgb * (0.65 + 0.35 * n.y) * pow(max(in.light.x, 0.0), 1.7);
    light += in.light.yzw * in.light.yzw * LAMP + least_light();
    let rim = pow(1.0 - saturate(dot(n, -normalize(in.relative))), 3.0);
    // The picture becomes one flat color when its squares are smaller than the points of the screen.
    let grid = fwidth(in.grid);
    let near = 1.0 - smoothstep(0.45, 1.3, max(grid.x, grid.y));
    var paint = in.color;
    var glow = in.glow;
    let skin = u32(in.side.z);
    let style = u32(u.sun_color.w);
    if (style != 0u && !has_pencils()) {
        let s = styled_paint(style, skin, in.grid, in.side.xy, in.side.w, in.color, in.mark, max(grid.x, grid.y));
        paint = s.rgb;
        glow += s.w;
        light = styled_light(light);
    } else if (skin != 0u && near > 0.0) {
        let cell = clamp(floor(in.grid), vec2f(0.0), max(ceil(in.side.xy) - 1.0, vec2f(0.0)));
        let picture = skin_at(skin, cell, in.side.xy, in.side.w);
        let edge = min(cell, in.side.xy - 1.0 - cell);
        let shade = picture.x * select(1.0, 0.93, min(edge.x, edge.y) < 0.5 && min(in.side.x, in.side.y) > 5.0);
        paint = mix(paint, mix(paint * shade, in.mark, picture.y), near);
        glow += picture.z * near;
    }
    if (has_pencils()) { return pencil_shape(in, paint, light, glow, grid); }
    let color = paint * light * (1.0 + rim * 0.5) + paint * glow;
    return vec4f(add_fog(color, in.relative), 1.0);
}

@fragment fn water_fragment(in: BlockVertex) -> @location(0) vec4f {
    let dots = fwidth(in.uv);
    let world = in.relative + u.camera.xyz;
    let t = u.camera.w;
    let p = world.xz * 0.55;
    let a = soft_noise(p + vec2f(t * 0.35, t * 0.2));
    let b = soft_noise(p * 1.9 - vec2f(t * 0.3, t * 0.45));
    let paint = paint_at(in.uv * 0.5 + (a - 0.5) * 0.2, in.paint).rgb;
    var normal = in.normal;
    if (abs(normal.y) > 0.5) { normal = normalize(normal + vec3f(a - 0.5, 0.0, b - 0.5) * 0.30); }
    let to_eye = -normalize(in.relative);
    let edge = 0.04 + 0.96 * pow(1.0 - saturate(abs(dot(normal, to_eye))), 5.0);
    let sky = in.light.x;
    let shadow = shadow_at(in.relative, in.normal);
    if (has_pencils()) { return pencil_water(in, smoothstep(0.52, 0.60, soft_noise(vec2f(p.x * 0.8 + a * 0.6, p.y * 3.4) + b * 0.3)), shadow, dots); }
    let base = paint * (u.ambient_color.rgb * sky * 0.8 + u.sun_color.rgb * 0.25 * shadow * sky + in.light.yzw * in.light.yzw * 1.6 + 0.01);
    var mirror = reflect(-to_eye, normal);
    mirror.y = abs(mirror.y);
    var color = mix(base, sky_color(mirror) * sky, edge);
    color += u.sun_color.rgb * pow(saturate(dot(mirror, u.sun_direction.xyz)), 220.0) * 2.5 * shadow * sky;
    return vec4f(add_fog(color, in.relative), mix(0.70, 0.96, edge));
}

struct ScreenVertex { @builtin(position) position: vec4f, @location(0) uv: vec2f }

@vertex fn screen_vertex(@builtin(vertex_index) vid: u32) -> ScreenVertex {
    let p = vec2f(f32((vid << 1u) & 2u), f32(vid & 2u));
    return ScreenVertex(vec4f(p * 2.0 - 1.0, 0.0, 1.0), vec2f(p.x, 1.0 - p.y));
}

fn cell_edge(grid: vec2f) -> f32 { return max(abs(fract(grid.x) - 0.5), abs(fract(grid.y) - 0.5)); }

fn sky_picture(d: vec3f) -> vec3f {
    if (u.fog.z > 0.5) { return add_fog(vec3f(0.0), d * 60.0); }
    var color = sky_color(d);
    if (u.sky_horizon.w < 0.0) {
        // Square crystals are in the roof of the Underglow.
        if (d.y > 0.05) {
            let grid = d.xz / (d.y + 0.25) * 26.0;
            let value = hash21(floor(grid));
            let form = step(cell_edge(grid), 0.12 + 0.30 * fract(value * 37.0));
            let crystal = mix(vec3f(0.25, 0.95, 0.88), vec3f(0.95, 0.45, 0.75), step(0.5, fract(value * 91.0)));
            color += step(0.93, value) * form * crystal * (0.5 + 0.25 * sin(u.camera.w + value * 60.0)) * smoothstep(0.05, 0.4, d.y);
        }
        return color;
    }
    // The sun is a square.
    let s = u.sun_direction.xyz;
    let right = normalize(cross(vec3f(0.0, 0.0, 1.0), s));
    let place = vec2f(dot(d, right), dot(d, cross(s, right))) / max(dot(d, s), 0.001);
    if (dot(d, s) > 0.0 && max(abs(place.x), abs(place.y)) < 0.045) { color += u.sun_color.rgb * 5.0 * (1.0 - u.fog.w); }
    if (d.y > 0.02) {
        let grid = d.xz / (d.y + 0.35) * 90.0;
        let star = step(0.9955, hash21(floor(grid))) * step(cell_edge(grid), 0.22);
        color += star * u.sky_horizon.w * vec3f(0.85, 0.93, 1.0) * smoothstep(0.02, 0.3, d.y);
        let p = d.xz / (d.y + 0.08) * 1.6 + u.camera.xz * 0.0015 + u.camera.w * 0.006;
        let cloud = step(0.56 - 0.30 * u.fog.w, cloud_noise(floor(p * 9.0) / 9.0)) * smoothstep(0.02, 0.22, d.y);
        color = mix(color, u.ambient_color.rgb * 0.75 + u.sun_color.rgb * 0.30, cloud * 0.75);
    }
    return color;
}

@fragment fn sky_fragment(in: ScreenVertex) -> @location(0) vec4f {
    let far = u.inverse_view_projection * vec4f(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0, 1.0, 1.0);
    let d = normalize(far.xyz / far.w);
    let change = fwidth(d);
    let color = sky_picture(d);
    if (has_pencils()) { return pencil_sky(color, d, change, in.position.xy); }
    return vec4f(color, 1.0);
}
