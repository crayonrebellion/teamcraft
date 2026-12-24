import Foundation
import Metal
import simd

/// A box with flat sides. All figures and creatures are groups of boxes, so they agree with the block world.
public struct Shape: Sendable {
    public var position: SIMD3<Double>
    /// The three axes of the box. Their lengths are half of the size.
    public var axes: simd_float3x3
    /// The color in linear light.
    public var color: SIMD3<Float>
    public var glow: Float
    /// Sky, red, green, and blue light from 0 to 1.
    public var light: SIMD4<Float>

    public init(position: SIMD3<Double>, axes: simd_float3x3, color: SIMD3<Float>,
                glow: Float = 0, light: SIMD4<Float>) {
        self.position = position
        self.axes = axes
        self.color = color
        self.glow = glow
        self.light = light
    }

    /// Changes a usual screen color, such as 0xFFCC00, into linear light.
    public static func color(_ hex: UInt32) -> SIMD3<Float> {
        let c = SIMD3(Float((hex >> 16) & 255), Float((hex >> 8) & 255), Float(hex & 255)) / 255
        return SIMD3(powf(c.x, 2.2), powf(c.y, 2.2), powf(c.z, 2.2))
    }
}

/// The triangles of the box. Each side has its own corners, so the edges are hard.
struct BoxModel {
    let points: MTLBuffer
    let indices: MTLBuffer
    let indexCount = 36

    init(_ device: MTLDevice) throws {
        var values: [Float] = [], order: [UInt16] = []
        for axis in 0..<3 {
            for sign in [Float(1), -1] {
                var normal = SIMD3<Float>.zero, across = SIMD3<Float>.zero
                normal[axis] = sign
                across[(axis + 1) % 3] = 1
                let up = cross(normal, across), first = UInt16(values.count / 6)
                for (u, v) in [(Float(-1), Float(-1)), (1, -1), (-1, 1), (1, 1)] {
                    let p = normal + across * u + up * v
                    values += [p.x, p.y, p.z, normal.x, normal.y, normal.z]
                }
                order += [0, 1, 2, 2, 1, 3].map { first + $0 }
            }
        }
        guard let points = device.makeBuffer(bytes: values, length: values.count * 4),
              let indices = device.makeBuffer(bytes: order, length: order.count * 2) else {
            throw RenderError.resourceFailed("box")
        }
        self.points = points
        self.indices = indices
    }
}

/// Makes groups of boxes that turn together around one point.
struct ShapeBuilder {
    var shapes: [Shape] = []
    let origin: SIMD3<Double>
    let turn: simd_float3x3
    let light: SIMD4<Float>

    /// A yaw of zero looks along -z, as the camera does.
    init(origin: SIMD3<Double>, yaw: Float, light: SIMD4<Float>) {
        self.origin = origin
        self.light = light
        turn = simd_float3x3(simd_quatf(angle: -yaw, axis: [0, 1, 0]))
    }

    /// The center uses blocks: x to the right, y up, and -z to the front.
    mutating func add(_ center: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>,
                      rotation: simd_quatf = simd_quatf(angle: 0, axis: [0, 1, 0]), glow: Float = 0) {
        let axes = turn * simd_float3x3(rotation) * simd_float3x3(diagonal: half)
        shapes.append(Shape(position: origin + SIMD3<Double>(turn * center), axes: axes, color: color,
                            glow: glow, light: light))
    }
}
