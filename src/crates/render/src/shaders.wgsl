// The shader code of the world. The renderer compiles this text when the game starts.

struct Uniforms {
    view_projection: mat4x4f,
    inverse_view_projection: mat4x4f,
    shadow_matrix: mat4x4f,
    sun_direction: vec4f,   // w: shadow strength
    sun_color: vec4f,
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
    let place = uv * 64.0;
    let width = clamp((abs(dx) + abs(dy)) * 64.0, vec2f(0.0001), vec2f(1.0));
    let seam = floor(place + 0.5);
    let sharp = (seam + clamp((place - seam) / width, vec2f(-0.5), vec2f(0.5))) / 64.0;
    return textureSampleGrad(paints, paint_sampler, sharp, layer, dx, dy);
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
    if ((in.flags & 2u) != 0u && paint.a < 0.5) { discard; }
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

@fragment fn block_fragment(in: BlockVertex) -> @location(0) vec4f {
    let paint = paint_at(in.uv, in.paint);
    if ((in.flags & 2u) != 0u && paint.a < 0.5) { discard; }
    let world = in.relative + u.camera.xyz;
    let color = paint.rgb * (0.9 + 0.2 * soft_noise(world.xz * 0.09 + world.y * 0.05));
    let normal = normalize(in.normal);
    let light = in.light.yzw;
    let sky = in.light.x;
    let facing = saturate(dot(normal, u.sun_direction.xyz));
    var shadow = 1.0;
    if (facing > 0.0 && sky > 0.05) { shadow = shadow_at(in.relative, in.normal); }
    let sun = u.sun_color.rgb * facing * mix(1.0, shadow, u.sun_direction.w) * smoothstep(0.25, 0.8, sky);
    let ambient = u.ambient_color.rgb * (0.62 + 0.38 * normal.y) * pow(max(sky, 0.0), 1.7);
    let total = (ambient + light * light * LAMP + least_light()) * mix(0.42, 1.0, in.open) + sun * mix(0.75, 1.0, in.open);
    var result = color * total;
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
    out.position = u.view_projection * vec4f(out.relative, 1.0);
    return out;
}

@vertex fn shape_shadow_vertex(s: ShapeInput) -> @builtin(position) vec4f { return u.shadow_matrix * vec4f(shape_place(s), 1.0); }

@fragment fn shape_fragment(in: ShapeVertex) -> @location(0) vec4f {
    let n = normalize(in.normal);
    let facing = saturate(dot(n, u.sun_direction.xyz) * 0.8 + 0.2);
    var light = u.sun_color.rgb * facing * mix(1.0, shadow_at(in.relative, n), u.sun_direction.w) * smoothstep(0.25, 0.8, in.light.x);
    light += u.ambient_color.rgb * (0.65 + 0.35 * n.y) * pow(max(in.light.x, 0.0), 1.7);
    light += in.light.yzw * in.light.yzw * LAMP + least_light();
    let rim = pow(1.0 - saturate(dot(n, -normalize(in.relative))), 3.0);
    let color = in.color * light * (1.0 + rim * 0.5) + in.color * in.glow;
    return vec4f(add_fog(color, in.relative), 1.0);
}

@fragment fn water_fragment(in: BlockVertex) -> @location(0) vec4f {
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

@fragment fn sky_fragment(in: ScreenVertex) -> @location(0) vec4f {
    let far = u.inverse_view_projection * vec4f(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0, 1.0, 1.0);
    let d = normalize(far.xyz / far.w);
    if (u.fog.z > 0.5) { return vec4f(add_fog(vec3f(0.0), d * 60.0), 1.0); }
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
        return vec4f(color, 1.0);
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
    return vec4f(color, 1.0);
}
