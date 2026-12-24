import GameCore
import simd

/// A column from above: the height and the color of each place. The map and the rain use this data.
public struct ColumnView: Sendable {
    /// The height of the ground. The value is negative in a cold area.
    public private(set) var heights = [Int16](repeating: 0, count: 1024)
    /// The colors have the byte order red, green, blue, alpha.
    public private(set) var colors = [UInt32](repeating: 0, count: 1024)

    /// The mean color of the top side of each block kind.
    private static let tops: [SIMD3<Float>] = BlockKind.allCases.map { kind in
        guard BlockDefinition.of(kind).shape != .empty else { return .zero }
        let bytes = TexturePainter.paint(TextureID.faces(of: kind).top)
        var total = SIMD3<Float>.zero, count: Float = 0
        for i in stride(from: 0, to: bytes.count, by: 4) where bytes[i + 3] > 128 {
            total += SIMD3(Float(bytes[i]), Float(bytes[i + 1]), Float(bytes[i + 2]))
            count += 1
        }
        return count > 0 ? total / count / 255 : SIMD3(1, 0.85, 0.5)
    }

    public init(_ column: Column) {
        var tops = [Int](repeating: 0, count: 1024)
        for z in 0..<32 {
            for x in 0..<32 {
                let i = x + z * 32, floor = column.surfaceHeight(x: x, z: z)
                var top = floor
                while top < WorldSize.height, column[x, top, z].definition.shape == .fluid { top += 1 }
                tops[i] = top
                let kind = floor > 0 ? column[x, floor - 1, z].kind : .rootstone
                let isCold = [.snow, .snowTurf, .ice].contains(kind)
                heights[i] = Int16(isCold ? -top : top)
                var color = Self.tops[Int(kind.rawValue)]
                if top > floor {
                    // Deep water is darker.
                    let depth = min(Float(top - floor) / 14, 1)
                    color = color * 0.25 * (1 - depth) + SIMD3(0.16, 0.45, 0.58) * (1 - depth * 0.45)
                }
                // A place that is higher than the place to the north gets more light.
                let slope = z > 0 ? Float(min(max(top - tops[i - 32], -3), 3)) : 0
                color = simd_clamp(color * (1 + slope * 0.07) * (0.86 + 0.14 * Float((top / 2) % 2)), .zero, .one) * 255
                colors[i] = UInt32(color.x) | UInt32(color.y) << 8 | UInt32(color.z) << 16 | 0xFF00_0000
            }
        }
    }
}
