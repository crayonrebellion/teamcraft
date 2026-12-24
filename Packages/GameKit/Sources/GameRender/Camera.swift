import simd

/// The position and the direction of the view. A yaw of zero looks along -z.
public struct Camera: Sendable {
    public var position: SIMD3<Double>
    public var yaw: Float
    public var pitch: Float
    public var fieldOfView: Float

    public init(position: SIMD3<Double>, yaw: Float = 0, pitch: Float = 0, fieldOfView: Float = 70 * .pi / 180) {
        self.position = position
        self.yaw = yaw
        self.pitch = pitch
        self.fieldOfView = fieldOfView
    }

    public var forward: SIMD3<Float> {
        SIMD3(sin(yaw) * cos(pitch), sin(pitch), -cos(yaw) * cos(pitch))
    }

    /// The place of a point on the screen, from 0 to 1. The result is nil when the point is behind the camera.
    public func screenPoint(_ point: SIMD3<Double>, aspect: Float) -> SIMD2<Float>? {
        let clip = viewProjection(aspect: aspect) * SIMD4(SIMD3<Float>(point - position), 1)
        guard clip.w > 0.1 else { return nil }
        return SIMD2(clip.x / clip.w * 0.5 + 0.5, 0.5 - clip.y / clip.w * 0.5)
    }

    /// The matrix for positions that are relative to the camera. Near depth is 1, and far depth is 0.
    func viewProjection(aspect: Float) -> simd_float4x4 {
        let f = forward
        let right = SIMD3<Float>(cos(yaw), 0, sin(yaw))
        let up = cross(right, f)
        let view = simd_float4x4(rows: [
            SIMD4(right, 0), SIMD4(up, 0), SIMD4(-f, 0), SIMD4(0, 0, 0, 1),
        ])
        let scale = 1 / tan(fieldOfView / 2), near: Float = 0.06
        let projection = simd_float4x4(rows: [
            SIMD4(scale / aspect, 0, 0, 0), SIMD4(0, scale, 0, 0), SIMD4(0, 0, 0, near), SIMD4(0, 0, -1, 0),
        ])
        return projection * view
    }
}

/// The light and the sky colors for one time of the day.
public struct Daylight: Sendable {
    /// Zero is midnight, and 0.5 is noon.
    public var time: Float

    public init(time: Float) { self.time = time }

    struct Colors {
        var direction: SIMD3<Float>
        var sun, ambient, top, horizon: SIMD3<Float>
        var stars: Float
    }

    var colors: Colors {
        let angle = (time - 0.25) * 2 * .pi
        let sun = normalize(SIMD3<Float>(cos(angle), sin(angle), 0.38))
        func smooth(_ a: Float, _ b: Float) -> Float {
            let t = min(max((sun.y - a) / (b - a), 0), 1)
            return t * t * (3 - 2 * t)
        }
        let day = smooth(-0.12, 0.28), glow = max(0, 1 - abs(sun.y - 0.03) / 0.3)
        func blend(_ night: SIMD3<Float>, _ noon: SIMD3<Float>) -> SIMD3<Float> { night + (noon - night) * day }
        let top = blend([0.006, 0.012, 0.045], [0.10, 0.33, 0.56])
        var horizon = blend([0.018, 0.045, 0.085], [0.58, 0.77, 0.80])
        horizon += (SIMD3<Float>(0.95, 0.42, 0.16) - horizon) * glow * 0.75
        let ambient = blend([0.035, 0.055, 0.10], [0.46, 0.56, 0.62])
        if sun.y > -0.04 {
            let strength = smooth(-0.04, 0.2)
            let warm = SIMD3<Float>(2.1, 1.05, 0.48), white = SIMD3<Float>(1.85, 1.62, 1.30)
            return Colors(direction: sun, sun: (warm + (white - warm) * smooth(0.02, 0.45)) * strength,
                          ambient: ambient, top: top, horizon: horizon, stars: 1 - day)
        }
        let moon = SIMD3(-sun.x, -sun.y, sun.z)
        let strength = min(max((-sun.y - 0.04) / 0.2, 0), 1)
        return Colors(direction: moon, sun: SIMD3(0.10, 0.16, 0.26) * strength,
                      ambient: ambient, top: top, horizon: horizon, stars: 1 - day)
    }
}
