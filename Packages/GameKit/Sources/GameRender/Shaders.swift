/// The Metal shader code. The renderer compiles this text when the game starts.
let shaderSource = """
#include <metal_stdlib>
using namespace metal;

struct Uniforms {
    float4x4 viewProjection;
    float4x4 inverseViewProjection;
    float4x4 shadowMatrix;
    float4 sunDirection;   // w: shadow strength
    float4 sunColor;
    float4 ambientColor;   // w: night sight
    float4 skyTop;
    float4 skyHorizon;     // w: quantity of stars
    float4 camera;         // xyz: position, w: time in seconds
    float4 fog;            // x: start, y: end, z: 1 when the camera is in water, w: quantity of clouds
    float4 selected;       // xyz: relative corner of the selected block, w: 1 when there is one
};

struct Quad { uint place; uint look; uint corner[4]; };

struct BlockVertex {
    float4 position [[position]];
    float3 relative;
    float3 normal;
    float2 uv;
    float4 light;
    float open;
    uint texture [[flat]];
    uint flags [[flat]];
};

static float hash21(float2 p) {
    p = fract(p * float2(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x);
}

static float softNoise(float2 p) {
    float2 i = floor(p), f = fract(p);
    f = f * f * (3 - 2 * f);
    return mix(mix(hash21(i), hash21(i + float2(1, 0)), f.x),
               mix(hash21(i + float2(0, 1)), hash21(i + float2(1, 1)), f.x), f.y);
}

static float cloudNoise(float2 p) {
    return softNoise(p) * 0.55 + softNoise(p * 2.1 + 7) * 0.28 + softNoise(p * 4.3 + 3) * 0.17;
}

static BlockVertex placeCorner(uint vid, Quad q, constant Uniforms& u, constant float4& origin) {
    uint face = (q.place >> 21) & 15;
    float3 base = float3(q.place & 31, (q.place >> 12) & 511, (q.place >> 6) & 31);
    float2 size = float2(((q.look >> 10) & 31) + 1, ((q.look >> 15) & 31) + 1);

    uint4 open = uint4(q.corner[0], q.corner[1], q.corner[2], q.corner[3]) >> 24;
    bool turn = open.x + open.w > open.y + open.z;
    bool reverse = face == 0 || face == 2 || face == 5 || face == 8 || face == 9;
    const uint orders[4][4] = {{0, 1, 2, 3}, {1, 3, 0, 2}, {0, 2, 1, 3}, {1, 0, 3, 2}};
    uint c = orders[(turn ? 1 : 0) + (reverse ? 2 : 0)][vid];
    float2 corner = float2(c & 1, c >> 1);

    BlockVertex out;
    float3 p, tangentU, tangentV;
    if (face >= 10) {
        // A slope goes up in one of four directions.
        const float2 ways[4] = {float2(0, -1), float2(1, 0), float2(0, 1), float2(-1, 0)};
        float2 way = ways[face - 10], across = float2(-way.y, way.x);
        float2 flat = 0.5 + way * (corner.y - 0.5) + across * (corner.x - 0.5);
        p = base + float3(flat.x, corner.y, flat.y);
        out.normal = normalize(float3(-way.x, 1, -way.y));
        out.uv = float2(corner.x, 1 - corner.y);
    } else if (face >= 6) {
        bool first = (face & 1) == 0;
        float along = 0.12 + corner.x * 0.76;
        p = base + float3(along, corner.y, first ? along : 1 - along);
        out.normal = float3(0, 1, 0);
        out.uv = float2(corner.x, 1 - corner.y);
    } else {
        uint axis = face >> 1;
        float side = (face & 1) == 0 ? 1 : 0;
        float3 n = float3(axis == 0, axis == 1, axis == 2);
        tangentU = axis == 0 ? float3(0, 0, 1) : float3(1, 0, 0);
        tangentV = axis == 1 ? float3(0, 0, 1) : float3(0, 1, 0);
        out.normal = n * (side * 2 - 1);
        if ((q.place & (1u << 31)) != 0) {
            float2 low = float2((q.look >> 10) & 15, (q.look >> 14) & 15);
            float2 high = float2(((q.look >> 18) & 15) + 1, ((q.look >> 22) & 15) + 1);
            if ((q.look & (1u << 31)) != 0) {
                if (corner.x == low.y) corner.y = 0;
                low.y = 0;
            }
            out.uv = mix(low, high, corner) / 16;
            p = base + n * float((q.look >> 26) & 31) / 16 + tangentU * out.uv.x + tangentV * out.uv.y;
        } else {
            p = base + n * side + tangentU * corner.x * size.x + tangentV * corner.y * size.y;
            out.uv = corner * size;
        }
        if (axis != 1) out.uv.y = -out.uv.y;
        if ((q.place & (1u << 25)) != 0 && (face == 2 || (axis != 1 && corner.y > 0.5))) p.y -= 0.12;
        if ((q.place & (1u << 30)) != 0 && (face == 2 || (axis != 1 && corner.y > 0.5))) p.y -= 0.78;
    }
    if ((q.place & (1u << 28)) != 0 && corner.y > 0.5) {
        float3 w = base + origin.xyz + u.camera.xyz;
        p.x += sin(u.camera.w * 1.7 + w.x * 0.7 + w.z * 0.4) * 0.06;
        p.z += cos(u.camera.w * 1.3 + w.z * 0.6) * 0.05;
    }
    uint l = q.corner[c];
    out.light = float4(l & 63, (l >> 6) & 63, (l >> 12) & 63, (l >> 18) & 63) / 60.0;
    out.open = float((l >> 24) & 3) / 3.0;
    out.relative = p + origin.xyz;
    out.position = u.viewProjection * float4(out.relative, 1);
    out.texture = q.look & 1023;
    out.flags = q.place >> 25;
    return out;
}

vertex BlockVertex blockVertex(uint vid [[vertex_id]], uint iid [[instance_id]],
                               const device Quad* quads [[buffer(0)]],
                               constant Uniforms& u [[buffer(1)]],
                               constant float4& origin [[buffer(2)]]) {
    return placeCorner(vid, quads[iid], u, origin);
}

struct ShadowVertex {
    float4 position [[position]];
    float2 uv;
    uint texture [[flat]];
    uint flags [[flat]];
};

vertex ShadowVertex shadowVertex(uint vid [[vertex_id]], uint iid [[instance_id]],
                                 const device Quad* quads [[buffer(0)]],
                                 constant Uniforms& u [[buffer(1)]],
                                 constant float4& origin [[buffer(2)]]) {
    BlockVertex v = placeCorner(vid, quads[iid], u, origin);
    ShadowVertex out;
    out.position = u.shadowMatrix * float4(v.relative, 1);
    out.uv = v.uv;
    out.texture = v.texture;
    out.flags = v.flags;
    return out;
}

fragment void shadowFragment(ShadowVertex in [[stage_in]],
                             texture2d_array<float> textures [[texture(0)]],
                             sampler smp [[sampler(0)]]) {
    if ((in.flags & 2) != 0 && textures.sample(smp, in.uv, in.texture).a < 0.5) discard_fragment();
}

static float shadowAt(float3 relative, float3 normal, constant Uniforms& u, depth2d<float> map) {
    constexpr sampler compare(filter::linear, address::clamp_to_edge, compare_func::less_equal);
    float4 s = u.shadowMatrix * float4(relative + normal * 0.09, 1);
    float2 uv = float2(s.x * 0.5 + 0.5, 0.5 - s.y * 0.5);
    float edge = max(abs(s.x), abs(s.y));
    if (edge > 1 || s.z > 1) return 1;
    float texel = 1.0 / map.get_width(), total = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++)
            total += map.sample_compare(compare, uv + float2(x, y) * texel * 1.2, s.z - 0.0007);
    return mix(total / 9, 1, smoothstep(0.82, 1.0, edge));
}

static float3 skyColor(float3 direction, constant Uniforms& u) {
    float up = saturate(direction.y);
    float3 color = mix(u.skyHorizon.rgb, u.skyTop.rgb, pow(up, 0.55));
    float sun = saturate(dot(direction, u.sunDirection.xyz));
    return color + u.sunColor.rgb * (pow(sun, 24.0) * 0.10 + pow(sun, 5.0) * 0.05);
}

static float3 addFog(float3 color, float3 relative, constant Uniforms& u) {
    float distance = length(relative);
    if (u.fog.z > 0.5) {
        float amount = 1 - exp(-distance * 0.07);
        return mix(color * float3(0.45, 0.85, 0.9), float3(0.02, 0.13, 0.16) * (0.2 + u.ambientColor.g), amount);
    }
    float amount = smoothstep(u.fog.x, u.fog.y, distance);
    float3 direction = relative / max(distance, 0.001);
    return mix(color, skyColor(float3(direction.x, max(direction.y, 0.0), direction.z), u), amount);
}

fragment float4 blockFragment(BlockVertex in [[stage_in]],
                              constant Uniforms& u [[buffer(1)]],
                              texture2d_array<float> textures [[texture(0)]],
                              depth2d<float> shadowMap [[texture(1)]],
                              sampler smp [[sampler(0)]]) {
    float4 paint = textures.sample(smp, in.uv, in.texture);
    if ((in.flags & 2) != 0 && paint.a < 0.5) discard_fragment();
    float3 world = in.relative + u.camera.xyz;
    float3 color = paint.rgb * (0.9 + 0.2 * softNoise(world.xz * 0.09 + world.y * 0.05));

    float3 normal = normalize(in.normal);

    float3 light = in.light.yzw;
    float sky = in.light.x;
    float facing = saturate(dot(normal, u.sunDirection.xyz));
    float shadow = facing > 0 && sky > 0.05 ? shadowAt(in.relative, in.normal, u, shadowMap) : 1;
    float3 sun = u.sunColor.rgb * facing * mix(1.0, shadow, u.sunDirection.w) * smoothstep(0.25, 0.8, sky);
    float3 ambient = u.ambientColor.rgb * (0.62 + 0.38 * normal.y) * pow(sky, 1.7);
    float3 lamp = light * light * float3(1.9, 1.7, 1.6);
    float corner = mix(0.42, 1.0, in.open);
    float3 total = (ambient + lamp + float3(0.012, 0.016, 0.022) + u.ambientColor.w * float3(0.30, 0.34, 0.42)) * corner + sun * mix(0.75, 1.0, in.open);
    float3 result = color * total;
    if ((in.flags & 4) != 0) result += paint.rgb * (1 - paint.a) * 2.2;
    if (u.selected.w > 0.5) {
        float3 local = in.relative - u.selected.xyz;
        if (all(local > -0.02) && all(local < 1.02)) {
            float2 edge = abs(fract(in.uv) - 0.5);
            float progress = u.selected.w - 1;
            float rim = smoothstep(0.36 - progress * 0.36, 0.5, max(edge.x, edge.y));
            result += float3(1.0, 0.72, 0.30) * (0.05 + rim * (0.45 + progress * 0.5)) * (0.35 + u.ambientColor.g);
        }
    }
    return float4(addFog(result, in.relative, u), 1);
}

struct ShapeInstance { float4 x; float4 y; float4 z; float4 place; float4 color; float4 light; };

struct ShapeVertex {
    float4 position [[position]];
    float3 relative;
    float3 normal;
    float3 color [[flat]];
    float4 light [[flat]];
    float glow [[flat]];
};

vertex ShapeVertex shapeVertex(uint vid [[vertex_id]], uint iid [[instance_id]],
                               const device packed_float3* points [[buffer(0)]],
                               constant Uniforms& u [[buffer(1)]],
                               const device ShapeInstance* shapes [[buffer(2)]]) {
    ShapeInstance s = shapes[iid];
    float3 p = points[vid * 2], n = points[vid * 2 + 1];
    ShapeVertex out;
    out.relative = s.x.xyz * p.x + s.y.xyz * p.y + s.z.xyz * p.z + s.place.xyz;
    out.normal = s.x.xyz * (n.x / dot(s.x.xyz, s.x.xyz)) + s.y.xyz * (n.y / dot(s.y.xyz, s.y.xyz))
               + s.z.xyz * (n.z / dot(s.z.xyz, s.z.xyz));
    out.color = s.color.rgb;
    out.glow = s.place.w;
    out.light = s.light;
    out.position = u.viewProjection * float4(out.relative, 1);
    return out;
}

vertex float4 shapeShadowVertex(uint vid [[vertex_id]], uint iid [[instance_id]],
                                const device packed_float3* points [[buffer(0)]],
                                constant Uniforms& u [[buffer(1)]],
                                const device ShapeInstance* shapes [[buffer(2)]]) {
    ShapeInstance s = shapes[iid];
    float3 p = points[vid * 2];
    return u.shadowMatrix * float4(s.x.xyz * p.x + s.y.xyz * p.y + s.z.xyz * p.z + s.place.xyz, 1);
}

fragment float4 shapeFragment(ShapeVertex in [[stage_in]], constant Uniforms& u [[buffer(1)]],
                              depth2d<float> shadowMap [[texture(1)]]) {
    float3 n = normalize(in.normal);
    float facing = saturate(dot(n, u.sunDirection.xyz) * 0.8 + 0.2);
    float shadow = shadowAt(in.relative, n, u, shadowMap);
    float3 light = u.sunColor.rgb * facing * mix(1.0, shadow, u.sunDirection.w) * smoothstep(0.25, 0.8, in.light.x);
    light += u.ambientColor.rgb * (0.65 + 0.35 * n.y) * pow(in.light.x, 1.7);
    light += in.light.yzw * in.light.yzw * float3(1.9, 1.7, 1.6) + float3(0.012, 0.016, 0.022) + u.ambientColor.w * float3(0.30, 0.34, 0.42);
    float rim = pow(1 - saturate(dot(n, -normalize(in.relative))), 3.0);
    float3 color = in.color * light * (1 + rim * 0.5) + in.color * in.glow;
    return float4(addFog(color, in.relative, u), 1);
}

fragment float4 waterFragment(BlockVertex in [[stage_in]],
                              constant Uniforms& u [[buffer(1)]],
                              texture2d_array<float> textures [[texture(0)]],
                              depth2d<float> shadowMap [[texture(1)]],
                              sampler smp [[sampler(0)]]) {
    float3 world = in.relative + u.camera.xyz;
    float t = u.camera.w;
    float2 p = world.xz * 0.55;
    float a = softNoise(p + float2(t * 0.35, t * 0.2)), b = softNoise(p * 1.9 - float2(t * 0.3, t * 0.45));
    float3 normal = in.normal;
    if (abs(normal.y) > 0.5) normal = normalize(normal + float3(a - 0.5, 0, b - 0.5) * 0.30);
    float3 toEye = -normalize(in.relative);
    float edge = 0.04 + 0.96 * pow(1 - saturate(abs(dot(normal, toEye))), 5.0);
    float3 paint = textures.sample(smp, in.uv * 0.5 + (a - 0.5) * 0.2, in.texture).rgb;
    float sky = in.light.x;
    float shadow = shadowAt(in.relative, in.normal, u, shadowMap);
    float3 base = paint * (u.ambientColor.rgb * sky * 0.8 + u.sunColor.rgb * 0.25 * shadow * sky
                           + in.light.yzw * in.light.yzw * 1.6 + 0.01);
    float3 mirror = reflect(-toEye, normal);
    mirror.y = abs(mirror.y);
    float3 color = mix(base, skyColor(mirror, u) * sky, edge);
    float spark = pow(saturate(dot(mirror, u.sunDirection.xyz)), 220.0);
    color += u.sunColor.rgb * spark * 2.5 * shadow * sky;
    return float4(addFog(color, in.relative, u), mix(0.70, 0.96, edge));
}

struct ScreenVertex { float4 position [[position]]; float2 uv; };

vertex ScreenVertex screenVertex(uint vid [[vertex_id]]) {
    float2 p = float2((vid << 1) & 2, vid & 2);
    ScreenVertex out;
    out.position = float4(p * 2 - 1, 0, 1);
    out.uv = float2(p.x, 1 - p.y);
    return out;
}

fragment float4 skyFragment(ScreenVertex in [[stage_in]], constant Uniforms& u [[buffer(1)]]) {
    float4 far = u.inverseViewProjection * float4(in.uv.x * 2 - 1, 1 - in.uv.y * 2, 1, 1);
    float3 d = normalize(far.xyz / far.w);
    if (u.fog.z > 0.5) return float4(addFog(float3(0), d * 60, u), 1);
    float3 color = skyColor(d, u);
    if (u.skyHorizon.w < 0) {
        // Square crystals are in the roof of the Underglow.
        if (d.y > 0.05) {
            float2 grid = d.xz / (d.y + 0.25) * 26;
            float value = hash21(floor(grid));
            float shape = step(max(abs(fract(grid.x) - 0.5), abs(fract(grid.y) - 0.5)), 0.12 + 0.30 * fract(value * 37));
            float3 crystal = mix(float3(0.25, 0.95, 0.88), float3(0.95, 0.45, 0.75), step(0.5, fract(value * 91)));
            color += step(0.93, value) * shape * crystal * (0.5 + 0.25 * sin(u.camera.w + value * 60)) * smoothstep(0.05, 0.4, d.y);
        }
        return float4(color, 1);
    }
    // The sun is a square.
    float3 s = u.sunDirection.xyz, right = normalize(cross(float3(0, 0, 1), s)), above = cross(s, right);
    float2 place = float2(dot(d, right), dot(d, above)) / max(dot(d, s), 0.001);
    if (dot(d, s) > 0 && max(abs(place.x), abs(place.y)) < 0.045) color += u.sunColor.rgb * 5 * (1 - u.fog.w);
    if (d.y > 0.02) {
        float2 grid = d.xz / (d.y + 0.35) * 90;
        float star = step(0.9955, hash21(floor(grid))) * step(max(abs(fract(grid.x) - 0.5), abs(fract(grid.y) - 0.5)), 0.22);
        color += star * u.skyHorizon.w * float3(0.85, 0.93, 1.0) * smoothstep(0.02, 0.3, d.y);
        float2 p = d.xz / (d.y + 0.08) * 1.6 + u.camera.xz * 0.0015 + u.camera.w * 0.006;
        float cloud = step(0.56 - 0.30 * u.fog.w, cloudNoise(floor(p * 9) / 9)) * smoothstep(0.02, 0.22, d.y);
        float3 cloudColor = u.ambientColor.rgb * 0.75 + u.sunColor.rgb * 0.30;
        color = mix(color, cloudColor, cloud * 0.75);
    }
    return float4(color, 1);
}

fragment float4 finishFragment(ScreenVertex in [[stage_in]], texture2d<float> scene [[texture(0)]]) {
    constexpr sampler smp(filter::linear, address::clamp_to_edge);
    float3 c = scene.sample(smp, in.uv).rgb;
    c = saturate((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14));
    float grey = dot(c, float3(0.2126, 0.7152, 0.0722));
    c = mix(float3(grey), c, 0.94);
    float2 d = in.uv - 0.5;
    return float4(c * (1 - dot(d, d) * 0.28), 1);
}
"""
