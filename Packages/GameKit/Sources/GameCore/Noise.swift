/// Repeatable random values that depend only on a position and a seed.
public enum PositionHash {
    @inlinable public static func value(_ x: Int32, _ y: Int32, _ z: Int32, _ seed: UInt32) -> UInt32 {
        var h = seed &+ 0x9E37_79B9
        h = (h ^ UInt32(bitPattern: x)) &* 0x85EB_CA77
        h ^= h >> 15
        h = (h ^ UInt32(bitPattern: y)) &* 0xC2B2_AE3D
        h ^= h >> 13
        h = (h ^ UInt32(bitPattern: z)) &* 0x27D4_EB2F
        h ^= h >> 16
        h = h &* 0x1656_67B1
        return h ^ (h >> 15)
    }

    /// A value from 0 to less than 1.
    @inlinable public static func unit(_ x: Int32, _ y: Int32, _ z: Int32, _ seed: UInt32) -> Float {
        Float(value(x, y, z, seed) >> 8) * (1 / 16_777_216)
    }
}

/// Smooth gradient noise. The result is near the range from -1 to 1.
public struct Noise: Sendable {
    public let seed: UInt32

    public init(seed: UInt32) { self.seed = seed }

    @inline(__always) private func fade(_ t: Float) -> Float { t * t * t * (t * (t * 6 - 15) + 10) }
    @inline(__always) private func mix(_ a: Float, _ b: Float, _ t: Float) -> Float { a + (b - a) * t }

    @inline(__always)
    private func gradient(_ ix: Int32, _ iy: Int32, _ iz: Int32, _ x: Float, _ y: Float, _ z: Float) -> Float {
        let h = PositionHash.value(ix, iy, iz, seed) & 15
        let u = h < 8 ? x : y
        let v = h < 4 ? y : (h == 12 || h == 14 ? x : z)
        return (h & 1 == 0 ? u : -u) + (h & 2 == 0 ? v : -v)
    }

    public func sample(_ x: Float, _ y: Float, _ z: Float) -> Float {
        let fx = x.rounded(.down), fy = y.rounded(.down), fz = z.rounded(.down)
        let ix = Int32(fx), iy = Int32(fy), iz = Int32(fz)
        let dx = x - fx, dy = y - fy, dz = z - fz
        let u = fade(dx), v = fade(dy), w = fade(dz)
        let near = mix(
            mix(gradient(ix, iy, iz, dx, dy, dz), gradient(ix + 1, iy, iz, dx - 1, dy, dz), u),
            mix(gradient(ix, iy + 1, iz, dx, dy - 1, dz), gradient(ix + 1, iy + 1, iz, dx - 1, dy - 1, dz), u), v)
        let far = mix(
            mix(gradient(ix, iy, iz + 1, dx, dy, dz - 1), gradient(ix + 1, iy, iz + 1, dx - 1, dy, dz - 1), u),
            mix(gradient(ix, iy + 1, iz + 1, dx, dy - 1, dz - 1),
                gradient(ix + 1, iy + 1, iz + 1, dx - 1, dy - 1, dz - 1), u), v)
        return mix(near, far, w)
    }

    /// The sum of some layers. Each layer has more detail and less strength.
    public func layered(_ x: Float, _ z: Float, octaves: Int) -> Float {
        var total: Float = 0, strength: Float = 1, scale: Float = 1, limit: Float = 0
        for octave in 0..<octaves {
            total += sample(x * scale, Float(octave) * 17.37 + 0.5, z * scale) * strength
            limit += strength
            strength *= 0.5
            scale *= 2.03
        }
        return total / limit
    }
}
