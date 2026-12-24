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
            guard let picture = picture(kind == .grainCrop ? .grain3 : faces.side, isCutout: true, shade: 1) else { return nil }
            context.draw(picture, in: CGRect(x: s * 0.08, y: s * 0.06, width: s * 0.84, height: s * 0.84))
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
                       provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    }
}

extension BlockKind {
    fileprivate var isCutout: Bool {
        let block = BlockDefinition.of(self)
        return block.shape == .plant || block.tool == .shears || self == .glass
    }
}
