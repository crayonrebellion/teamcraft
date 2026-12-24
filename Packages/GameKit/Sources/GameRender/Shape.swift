import Foundation
import Metal
import simd

/// A simple solid form. Figures and creatures are groups of these forms.
public struct Shape: Sendable {
    public enum Model: CaseIterable, Sendable { case ball, softBox }

    public var model: Model
    public var position: SIMD3<Double>
    /// The three axes of the form. Their lengths are half of the size.
    public var axes: simd_float3x3
    /// The color in linear light.
    public var color: SIMD3<Float>
    public var glow: Float
    /// Sky, red, green, and blue light from 0 to 1.
    public var light: SIMD4<Float>

    public init(_ model: Model, position: SIMD3<Double>, axes: simd_float3x3, color: SIMD3<Float>,
                glow: Float = 0, light: SIMD4<Float>) {
        self.model = model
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

/// The triangles of one form.
struct ShapeModel {
    let points: MTLBuffer
    let indices: MTLBuffer
    let indexCount: Int

    init(_ model: Shape.Model, _ device: MTLDevice) throws {
        let power: Float = model == .ball ? 1 : 0.35, rows = 14, sides = 24
        func curve(_ value: Float, _ power: Float) -> Float { copysign(powf(abs(value), power), value) }
        var values: [Float] = [], order: [UInt16] = []
        for row in 0...rows {
            let up = (Float(row) / Float(rows) - 0.5) * .pi
            for side in 0...sides {
                let around = Float(side) / Float(sides) * 2 * .pi
                values += [curve(cos(up), power) * curve(cos(around), power), curve(sin(up), power),
                           curve(cos(up), power) * curve(sin(around), power)]
                let n = 2 - power
                values += [curve(cos(up), n) * curve(cos(around), n), curve(sin(up), n),
                           curve(cos(up), n) * curve(sin(around), n)]
                guard row < rows, side < sides else { continue }
                let a = UInt16(row * (sides + 1) + side), b = a + UInt16(sides + 1)
                order += [a, b, a + 1, a + 1, b, b + 1]
            }
        }
        guard let points = device.makeBuffer(bytes: values, length: values.count * 4),
              let indices = device.makeBuffer(bytes: order, length: order.count * 2) else {
            throw RenderError.resourceFailed("shape")
        }
        self.points = points
        self.indices = indices
        indexCount = order.count
    }
}

/// Makes groups of forms that turn together around one point.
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
    mutating func add(_ model: Shape.Model, _ center: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>,
                      rotation: simd_quatf = simd_quatf(angle: 0, axis: [0, 1, 0]), glow: Float = 0) {
        let axes = turn * simd_float3x3(rotation) * simd_float3x3(diagonal: half)
        shapes.append(Shape(model, position: origin + SIMD3<Double>(turn * center), axes: axes, color: color,
                            glow: glow, light: light))
    }
}
