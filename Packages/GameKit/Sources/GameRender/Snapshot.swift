import CoreGraphics
import Foundation
import GameCore
import ImageIO
import Metal
import UniformTypeIdentifiers

extension Renderer {
    /// Draws one picture to a PNG file without a window. Returns the graphics time in seconds.
    @discardableResult
    public func saveSnapshot(camera: Camera, daylight: Daylight, isUnderwater: Bool = false,
                             shapes: [Shape] = [], overlays: [Shape] = [], selected: BlockPosition? = nil, width: Int, height: Int, to url: URL) throws -> Double {
        let descriptor = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: Self.outputFormat, width: width, height: height, mipmapped: false)
        descriptor.usage = .renderTarget
        descriptor.storageMode = .shared
        guard let output = device.makeTexture(descriptor: descriptor), let commands = queue.makeCommandBuffer() else {
            throw RenderError.resourceFailed("snapshot")
        }
        try draw(camera: camera, daylight: daylight, seconds: 12, isUnderwater: isUnderwater,
                 shapes: shapes, overlays: overlays, selected: selected, to: output, commands: commands)
        commands.commit()
        commands.waitUntilCompleted()
        if let error = commands.error { throw error }

        var bytes = [UInt8](repeating: 0, count: width * height * 4)
        output.getBytes(&bytes, bytesPerRow: width * 4, from: MTLRegionMake2D(0, 0, width, height), mipmapLevel: 0)
        let info = CGBitmapInfo.byteOrder32Little.rawValue | CGImageAlphaInfo.noneSkipFirst.rawValue
        guard let provider = CGDataProvider(data: Data(bytes) as CFData),
              let space = CGColorSpace(name: CGColorSpace.sRGB),
              let image = CGImage(width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32,
                                  bytesPerRow: width * 4, space: space, bitmapInfo: CGBitmapInfo(rawValue: info),
                                  provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent),
              let target = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil) else {
            throw RenderError.resourceFailed("PNG file")
        }
        CGImageDestinationAddImage(target, image, nil)
        guard CGImageDestinationFinalize(target) else { throw RenderError.resourceFailed("PNG file") }
        return commands.gpuEndTime - commands.gpuStartTime
    }
}
