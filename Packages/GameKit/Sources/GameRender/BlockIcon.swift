import CoreGraphics
import Foundation
import GameCore

/// Makes the small block pictures for the menus.
public enum BlockIcon {
    public static func image(for kind: BlockKind, size: Int = 96) -> CGImage? {
        let faces = TextureID.faces(of: kind)
        guard let space = CGColorSpace(name: CGColorSpace.sRGB),
              let context = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0,
                                      space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        else { return nil }
        let isCutout = kind.isCutout
        let s = CGFloat(size), unit = CGRect(x: 0, y: 0, width: 1, height: 1)
        if BlockDefinition.of(kind).shape == .plant {
            guard let picture = picture(kind.isCrop ? faces.side.next(3) : faces.side, isCutout: true, shade: 1) else { return nil }
            context.draw(picture, in: CGRect(x: s * 0.08, y: s * 0.06, width: s * 0.84, height: s * 0.84))
            return context.makeImage()
        }
        if BlockDefinition.of(kind).shape == .parts {
            draw(kind, in: context, size: s)
            return context.makeImage()
        }
        // Each row gives the picture, the brightness, the x direction, the y direction, and the corner.
        let parts: [(TextureID, Float, CGVector, CGVector, CGPoint)] = [
            (faces.top, 1.08, .init(dx: 0.44, dy: 0.22), .init(dx: -0.44, dy: 0.22), .init(x: 0.5, y: 0.5)),
            (faces.side, 0.86, .init(dx: 0.44, dy: -0.22), .init(dx: 0, dy: 0.48), .init(x: 0.06, y: 0.24)),
            (faces.side, 0.66, .init(dx: 0.44, dy: 0.22), .init(dx: 0, dy: 0.48), .init(x: 0.5, y: 0.02)),
        ]
        for (id, shade, across, up, corner) in parts {
            guard let picture = picture(id, isCutout: isCutout, shade: shade) else { return nil }
            context.saveGState()
            context.concatenate(CGAffineTransform(a: across.dx * s, b: across.dy * s, c: up.dx * s, d: up.dy * s,
                                                  tx: corner.x * s, ty: corner.y * s))
            context.draw(picture, in: unit)
            context.restoreGState()
        }
        return context.makeImage()
    }

    /// Draws the small boxes of a block from the back to the front.
    private static func draw(_ kind: BlockKind, in context: CGContext, size: CGFloat) {
        let block = Block(kind, state: kind.isDoor ? 0 : [.ladder, .pusher, .puller].contains(kind) ? 2 : 0)
        var boxes = block.boxes
        if kind.isFence { boxes = [1, 3].flatMap { d in [UInt8(5), 11].map { BlockBox(from: [7, $0, 0], to: [9, $0 + 3, 6], .main).turned(to: d) } } + boxes }
        if kind == .sofa { boxes += [Furniture.sofaArm(side: -1), Furniture.sofaArm(side: 1)] }
        if block.isWire { boxes += (0..<4).map { BlockBox(from: [7, 0, 0], to: [9, 1, 6], .dark).turned(to: $0) } }
        if [.painting, .fairyLights].contains(kind) { return drawFront(boxes, of: block, in: context, size: size) }
        func point(_ a: CGFloat, _ b: CGFloat, _ h: CGFloat) -> CGPoint {
            CGPoint(x: 0.5 + 0.44 * (a - b), y: 0.02 + 0.22 * (a + b) + 0.48 * h)
        }
        for box in fromBack(boxes) {
            let faces = TextureID.faces(of: block, box.part)
            func v(_ value: UInt8) -> CGFloat { CGFloat(value) / 16 }
            let a0 = 1 - v(box.high.z), a1 = 1 - v(box.low.z), b0 = v(box.low.x), b1 = v(box.high.x), h0 = v(box.low.y), h1 = v(box.high.y)
            // Each row gives the picture, the brightness, the corner of the full face, its two sides, and the visible part.
            let sides: [(TextureID, Float, CGPoint, CGPoint, CGPoint, CGRect)] = [
                (faces.top, 1.08, point(0, 0, h1), point(1, 0, h1), point(0, 1, h1), CGRect(x: a0, y: b0, width: a1 - a0, height: b1 - b0)),
                (faces.side, 0.86, point(a0, 0, 0), point(a0, 1, 0), point(a0, 0, 1), CGRect(x: b0, y: h0, width: b1 - b0, height: h1 - h0)),
                (faces.side, 0.66, point(0, b0, 0), point(1, b0, 0), point(0, b0, 1), CGRect(x: a0, y: h0, width: a1 - a0, height: h1 - h0)),
            ]
            for (id, shade, corner, across, up, part) in sides {
                guard let picture = picture(id, isCutout: false, shade: shade) else { continue }
                context.saveGState()
                context.concatenate(CGAffineTransform(a: (across.x - corner.x) * size, b: (across.y - corner.y) * size,
                                                      c: (up.x - corner.x) * size, d: (up.y - corner.y) * size,
                                                      tx: corner.x * size, ty: corner.y * size))
                context.clip(to: part)
                context.draw(picture, in: CGRect(x: 0, y: 0, width: 1, height: 1))
                context.restoreGState()
            }
        }
    }

    /// The order in which no box covers a box that is nearer. The left side of the picture shows the side with positive z.
    private static func fromBack(_ boxes: [BlockBox]) -> [BlockBox] {
        func isBehind(_ a: BlockBox, _ b: BlockBox) -> Bool { a.low.x >= b.high.x || a.high.z <= b.low.z || a.high.y <= b.low.y }
        var rest = boxes, result: [BlockBox] = []
        while !rest.isEmpty {
            let next = rest.indices.first { i in rest.indices.allSatisfy { $0 == i || !isBehind(rest[$0], rest[i]) || isBehind(rest[i], rest[$0]) } }
            result.append(rest.remove(at: next ?? 0))
        }
        return result
    }

    /// Draws a flat object on a wall from the front.
    private static func drawFront(_ boxes: [BlockBox], of block: Block, in context: CGContext, size: CGFloat) {
        for box in boxes.sorted(by: { $0.high.z < $1.high.z }) {
            guard let picture = picture(TextureID.faces(of: block, box.part).side, isCutout: false, shade: 1) else { continue }
            let unit = size / 16
            context.saveGState()
            context.clip(to: CGRect(x: CGFloat(box.low.x) * unit, y: CGFloat(box.low.y) * unit, width: CGFloat(box.high.x - box.low.x) * unit, height: CGFloat(box.high.y - box.low.y) * unit))
            context.draw(picture, in: CGRect(x: 0, y: 0, width: size, height: size))
            context.restoreGState()
        }
    }

    private static func picture(_ id: TextureID, isCutout: Bool, shade: Float) -> CGImage? {
        var bytes = TexturePainter.paint(id)
        for i in stride(from: 0, to: bytes.count, by: 4) {
            let isEmpty = isCutout && bytes[i + 3] < 128
            for part in 0..<3 { bytes[i + part] = isEmpty ? 0 : UInt8(min(Float(bytes[i + part]) * shade, 255)) }
            bytes[i + 3] = isEmpty ? 0 : 255
        }
        let size = TexturePainter.size
        guard let provider = CGDataProvider(data: Data(bytes) as CFData),
              let space = CGColorSpace(name: CGColorSpace.sRGB) else { return nil }
        return CGImage(width: size, height: size, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: size * 4,
                       space: space, bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
                       provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent)
    }
}

extension BlockKind {
    fileprivate var isCutout: Bool {
        let block = BlockDefinition.of(self)
        return block.shape == .plant || block.tool == .shears || self == .glass
    }
}
