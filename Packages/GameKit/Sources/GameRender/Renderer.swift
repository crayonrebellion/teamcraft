import Foundation
import GameCore
import Metal
import simd

public enum RenderError: Error {
    case noGraphicsDevice
    case resourceFailed(String)
}

/// Draws the world with Metal. Use one renderer from one thread only.
public final class Renderer {
    public struct Statistics {
        public var quads = 0
        public var drawCalls = 0
    }

    private struct Uniforms {
        var viewProjection, inverseViewProjection, shadowMatrix: simd_float4x4
        var sunDirection, sunColor, ambientColor, skyTop, skyHorizon, camera, fog, selected: SIMD4<Float>
    }

    private struct ColumnBuffers {
        var solid: MTLBuffer?
        var water: MTLBuffer?
        var solidRanges: [Range<Int>]
        var waterRanges: [Range<Int>]
    }

    public static let outputFormat = MTLPixelFormat.bgra8Unorm_srgb
    private static let sceneFormat = MTLPixelFormat.rgba16Float
    private static let samples = 4
    private static let shadowSize = 2048
    private static let shadowRadius: Float = 88

    public let device: MTLDevice
    public let queue: MTLCommandQueue
    public private(set) var statistics = Statistics()
    /// The distance in blocks where the fog hides the world.
    public var viewDistance: Float = 192

    private let blockPipeline, waterPipeline, skyPipeline, shadowPipeline, finishPipeline: MTLRenderPipelineState
    private let shapePipeline, shapeShadowPipeline: MTLRenderPipelineState
    private let boxModel: BoxModel
    private let writeDepth, readDepth, skyDepth, shadowDepth: MTLDepthStencilState
    private let textures, shadowMap: MTLTexture
    private let sampler: MTLSamplerState
    private var sceneSamples, sceneDepth, scene: MTLTexture?
    private var columns: [ColumnPosition: ColumnBuffers] = [:]

    public init(device: MTLDevice? = MTLCreateSystemDefaultDevice()) throws {
        guard let device, let queue = device.makeCommandQueue() else { throw RenderError.noGraphicsDevice }
        self.device = device
        self.queue = queue
        let library = try device.makeLibrary(source: shaderSource, options: nil)

        func pipeline(_ vertex: String, _ fragment: String?, color: MTLPixelFormat, depth: MTLPixelFormat,
                      samples: Int, blend: Bool = false) throws -> MTLRenderPipelineState {
            let descriptor = MTLRenderPipelineDescriptor()
            descriptor.label = fragment ?? vertex
            descriptor.vertexFunction = library.makeFunction(name: vertex)
            descriptor.fragmentFunction = fragment.flatMap { library.makeFunction(name: $0) }
            descriptor.colorAttachments[0].pixelFormat = color
            descriptor.depthAttachmentPixelFormat = depth
            descriptor.rasterSampleCount = samples
            if blend {
                let target = descriptor.colorAttachments[0]!
                target.isBlendingEnabled = true
                target.sourceRGBBlendFactor = .sourceAlpha
                target.destinationRGBBlendFactor = .oneMinusSourceAlpha
                target.sourceAlphaBlendFactor = .one
                target.destinationAlphaBlendFactor = .oneMinusSourceAlpha
            }
            return try device.makeRenderPipelineState(descriptor: descriptor)
        }
        let hdr = Self.sceneFormat, count = Self.samples
        blockPipeline = try pipeline("blockVertex", "blockFragment", color: hdr, depth: .depth32Float, samples: count)
        waterPipeline = try pipeline("blockVertex", "waterFragment", color: hdr, depth: .depth32Float,
                                     samples: count, blend: true)
        skyPipeline = try pipeline("screenVertex", "skyFragment", color: hdr, depth: .depth32Float, samples: count)
        shadowPipeline = try pipeline("shadowVertex", "shadowFragment", color: .invalid, depth: .depth32Float, samples: 1)
        finishPipeline = try pipeline("screenVertex", "finishFragment", color: Self.outputFormat, depth: .invalid, samples: 1)

        shapePipeline = try pipeline("shapeVertex", "shapeFragment", color: hdr, depth: .depth32Float, samples: count)
        shapeShadowPipeline = try pipeline("shapeShadowVertex", nil, color: .invalid, depth: .depth32Float, samples: 1)
        boxModel = try BoxModel(device)

        func depthState(_ compare: MTLCompareFunction, write: Bool) throws -> MTLDepthStencilState {
            let descriptor = MTLDepthStencilDescriptor()
            descriptor.depthCompareFunction = compare
            descriptor.isDepthWriteEnabled = write
            guard let state = device.makeDepthStencilState(descriptor: descriptor) else {
                throw RenderError.resourceFailed("depth state")
            }
            return state
        }
        writeDepth = try depthState(.greater, write: true)
        readDepth = try depthState(.greater, write: false)
        skyDepth = try depthState(.equal, write: false)
        shadowDepth = try depthState(.less, write: true)

        let samplerDescriptor = MTLSamplerDescriptor()
        samplerDescriptor.minFilter = .linear
        samplerDescriptor.magFilter = .nearest
        samplerDescriptor.mipFilter = .linear
        samplerDescriptor.maxAnisotropy = 4
        samplerDescriptor.sAddressMode = .repeat
        samplerDescriptor.tAddressMode = .repeat
        guard let sampler = device.makeSamplerState(descriptor: samplerDescriptor) else {
            throw RenderError.resourceFailed("sampler")
        }
        self.sampler = sampler
        textures = try Self.makeTextures(device, queue)

        let shadowDescriptor = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .depth32Float, width: Self.shadowSize, height: Self.shadowSize, mipmapped: false)
        shadowDescriptor.usage = [.renderTarget, .shaderRead]
        shadowDescriptor.storageMode = .private
        guard let shadowMap = device.makeTexture(descriptor: shadowDescriptor) else {
            throw RenderError.resourceFailed("shadow map")
        }
        self.shadowMap = shadowMap
    }

    private static func makeTextures(_ device: MTLDevice, _ queue: MTLCommandQueue) throws -> MTLTexture {
        let size = TexturePainter.size, ids = TextureID.allCases
        let descriptor = MTLTextureDescriptor()
        descriptor.textureType = .type2DArray
        descriptor.pixelFormat = .rgba8Unorm_srgb
        descriptor.width = size
        descriptor.height = size
        descriptor.arrayLength = ids.count
        descriptor.mipmapLevelCount = 7
        descriptor.usage = [.shaderRead, .renderTarget]
        guard let texture = device.makeTexture(descriptor: descriptor),
              let commands = queue.makeCommandBuffer(), let blit = commands.makeBlitCommandEncoder() else {
            throw RenderError.resourceFailed("block textures")
        }
        for id in ids {
            let bytes = TexturePainter.paint(id)
            texture.replace(region: MTLRegionMake2D(0, 0, size, size), mipmapLevel: 0, slice: Int(id.rawValue),
                            withBytes: bytes, bytesPerRow: size * 4, bytesPerImage: bytes.count)
        }
        blit.generateMipmaps(for: texture)
        blit.endEncoding()
        commands.commit()
        return texture
    }

    // MARK: World data

    public func setMesh(_ mesh: ColumnMesh, at position: ColumnPosition) {
        func buffer(_ quads: [Quad]) -> MTLBuffer? {
            guard !quads.isEmpty else { return nil }
            return device.makeBuffer(bytes: quads, length: quads.count * MemoryLayout<Quad>.stride)
        }
        columns[position] = ColumnBuffers(solid: buffer(mesh.solid), water: buffer(mesh.water),
                                          solidRanges: mesh.solidRanges, waterRanges: mesh.waterRanges)
    }

    public func removeMesh(at position: ColumnPosition) { columns[position] = nil }

    // MARK: Drawing

    /// The overlays are shapes without a shadow, such as rain and the hand of the player.
    public func draw(camera: Camera, daylight: Daylight, seconds: Float, isUnderwater: Bool = false,
                     shapes: [Shape] = [], overlays: [Shape] = [], selected: BlockPosition? = nil, progress: Float = 0, to output: MTLTexture, commands: MTLCommandBuffer) throws {
        try prepareTargets(width: output.width, height: output.height)
        statistics = Statistics()
        let colors = daylight.colors
        let matrix = camera.viewProjection(aspect: Float(output.width) / Float(output.height))
        let shadowMatrix = makeShadowMatrix(camera: camera, sun: colors.direction)
        var uniforms = Uniforms(
            viewProjection: matrix, inverseViewProjection: matrix.inverse, shadowMatrix: shadowMatrix,
            sunDirection: SIMD4(colors.direction, 0.94), sunColor: SIMD4(colors.sun, 0),
            ambientColor: SIMD4(colors.ambient, daylight.nightSight), skyTop: SIMD4(colors.top, 0),
            skyHorizon: SIMD4(colors.horizon, colors.stars),
            // The numbers in the Underglow are large, so the shader gets a smaller position.
            camera: SIMD4(SIMD3<Float>(camera.position - [Underglow.contains(camera.position.x) ? Double(Underglow.center.x) : 0, 0, 0]), seconds),
            fog: SIMD4(viewDistance * (daylight.isUnderglow ? 0.35 : 0.62 - daylight.clouds * 0.25), viewDistance * 0.97, isUnderwater ? 1 : 0, daylight.clouds),
            selected: selected.map {
                SIMD4(SIMD3<Float>(SIMD3(Double($0.x), Double($0.y), Double($0.z)) - camera.position), 1 + progress)
            } ?? .zero)
        let shapeBuffer = makeShapeBuffer(shapes, camera: camera), overlayBuffer = makeShapeBuffer(overlays, camera: camera)

        let shadowPass = MTLRenderPassDescriptor()
        shadowPass.depthAttachment.texture = shadowMap
        shadowPass.depthAttachment.loadAction = .clear
        shadowPass.depthAttachment.storeAction = .store
        shadowPass.depthAttachment.clearDepth = 1
        try encode(shadowPass, commands, "Shadows") { encoder in
            encoder.setRenderPipelineState(shadowPipeline)
            encoder.setDepthStencilState(shadowDepth)
            encoder.setDepthClipMode(.clamp)
            encoder.setDepthBias(2, slopeScale: 2.2, clamp: 0.02)
            encoder.setVertexBytes(&uniforms, length: MemoryLayout<Uniforms>.stride, index: 1)
            encoder.setFragmentTexture(textures, index: 0)
            encoder.setFragmentSamplerState(sampler, index: 0)
            drawColumns(encoder, camera: camera, planes: Self.planes(shadowMatrix, hasFar: false), water: false)
            encoder.setRenderPipelineState(shapeShadowPipeline)
            drawShapes(encoder, shapeBuffer, shapes.count)
        }

        let scenePass = MTLRenderPassDescriptor()
        scenePass.colorAttachments[0].texture = sceneSamples
        scenePass.colorAttachments[0].resolveTexture = scene
        scenePass.colorAttachments[0].loadAction = .dontCare
        scenePass.colorAttachments[0].storeAction = .multisampleResolve
        scenePass.depthAttachment.texture = sceneDepth
        scenePass.depthAttachment.loadAction = .clear
        scenePass.depthAttachment.storeAction = .dontCare
        scenePass.depthAttachment.clearDepth = 0
        let planes = Self.planes(matrix, hasFar: false)
        try encode(scenePass, commands, "Scene") { encoder in
            encoder.setFrontFacing(.counterClockwise)
            encoder.setCullMode(.back)
            encoder.setVertexBytes(&uniforms, length: MemoryLayout<Uniforms>.stride, index: 1)
            encoder.setFragmentBytes(&uniforms, length: MemoryLayout<Uniforms>.stride, index: 1)
            encoder.setFragmentTexture(textures, index: 0)
            encoder.setFragmentTexture(shadowMap, index: 1)
            encoder.setFragmentSamplerState(sampler, index: 0)
            encoder.setRenderPipelineState(blockPipeline)
            encoder.setDepthStencilState(writeDepth)
            drawColumns(encoder, camera: camera, planes: planes, water: false)

            encoder.setRenderPipelineState(shapePipeline)
            encoder.setCullMode(.none)
            drawShapes(encoder, shapeBuffer, shapes.count)
            drawShapes(encoder, overlayBuffer, overlays.count)

            encoder.setRenderPipelineState(skyPipeline)
            encoder.setDepthStencilState(skyDepth)
            encoder.setCullMode(.none)
            encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)

            encoder.setRenderPipelineState(waterPipeline)
            encoder.setDepthStencilState(readDepth)
            drawColumns(encoder, camera: camera, planes: planes, water: true)
        }

        let finishPass = MTLRenderPassDescriptor()
        finishPass.colorAttachments[0].texture = output
        finishPass.colorAttachments[0].loadAction = .dontCare
        finishPass.colorAttachments[0].storeAction = .store
        try encode(finishPass, commands, "Finish") { encoder in
            encoder.setRenderPipelineState(finishPipeline)
            encoder.setFragmentTexture(scene, index: 0)
            encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        }
    }

    private func encode(_ pass: MTLRenderPassDescriptor, _ commands: MTLCommandBuffer, _ label: String,
                        _ body: (MTLRenderCommandEncoder) -> Void) throws {
        guard let encoder = commands.makeRenderCommandEncoder(descriptor: pass) else {
            throw RenderError.resourceFailed(label)
        }
        encoder.label = label
        body(encoder)
        encoder.endEncoding()
    }

    private func drawColumns(_ encoder: MTLRenderCommandEncoder, camera: Camera, planes: [SIMD4<Float>], water: Bool) {
        func center(_ position: ColumnPosition) -> SIMD2<Double> {
            SIMD2(Double(position.x) * 32 + 16 - camera.position.x, Double(position.z) * 32 + 16 - camera.position.z)
        }
        var visible = columns.keys.map { ($0, simd_length_squared(center($0))) }
        // Solid blocks go from near to far. Water goes from far to near.
        visible.sort { water ? $0.1 > $1.1 : $0.1 < $1.1 }
        for (position, _) in visible {
            guard let column = columns[position], let buffer = water ? column.water : column.solid else { continue }
            var origin = SIMD4<Float>(Float(Double(position.x) * 32 - camera.position.x), Float(-camera.position.y),
                                      Float(Double(position.z) * 32 - camera.position.z), 0)
            var isBound = false
            for (section, range) in (water ? column.waterRanges : column.solidRanges).enumerated() where !range.isEmpty {
                let low = SIMD3(origin.x, origin.y + Float(section * 32), origin.z)
                guard Self.isVisible(low, low + 32, planes) else { continue }
                if !isBound {
                    encoder.setVertexBuffer(buffer, offset: 0, index: 0)
                    encoder.setVertexBytes(&origin, length: MemoryLayout<SIMD4<Float>>.stride, index: 2)
                    isBound = true
                }
                encoder.drawPrimitives(type: .triangleStrip, vertexStart: 0, vertexCount: 4,
                                       instanceCount: range.count, baseInstance: range.lowerBound)
                statistics.quads += range.count
                statistics.drawCalls += 1
            }
        }
    }

    /// The data of all boxes for one picture.
    private func makeShapeBuffer(_ shapes: [Shape], camera: Camera) -> MTLBuffer? {
        guard !shapes.isEmpty else { return nil }
        let data = shapes.flatMap { item in
            [SIMD4(item.axes[0], 0), SIMD4(item.axes[1], 0), SIMD4(item.axes[2], 0),
             SIMD4(SIMD3<Float>(item.position - camera.position), item.glow), SIMD4(item.color, 1), item.light]
        }
        return device.makeBuffer(bytes: data, length: data.count * 16)
    }

    private func drawShapes(_ encoder: MTLRenderCommandEncoder, _ buffer: MTLBuffer?, _ count: Int) {
        guard let buffer else { return }
        encoder.setVertexBuffer(boxModel.points, offset: 0, index: 0)
        encoder.setVertexBuffer(buffer, offset: 0, index: 2)
        encoder.drawIndexedPrimitives(type: .triangle, indexCount: boxModel.indexCount, indexType: .uint16,
                                      indexBuffer: boxModel.indices, indexBufferOffset: 0, instanceCount: count)
    }

    /// The planes that limit the visible space.
    private static func planes(_ m: simd_float4x4, hasFar: Bool) -> [SIMD4<Float>] {
        let r = m.transpose
        var result = [r[3] + r[0], r[3] - r[0], r[3] + r[1], r[3] - r[1]]
        if hasFar { result.append(r[3] - r[2]) }
        return result
    }

    private static func isVisible(_ low: SIMD3<Float>, _ high: SIMD3<Float>, _ planes: [SIMD4<Float>]) -> Bool {
        for plane in planes {
            let far = SIMD3(plane.x > 0 ? high.x : low.x, plane.y > 0 ? high.y : low.y, plane.z > 0 ? high.z : low.z)
            if dot(SIMD3(plane.x, plane.y, plane.z), far) + plane.w < 0 { return false }
        }
        return true
    }

    private func makeShadowMatrix(camera: Camera, sun: SIMD3<Float>) -> simd_float4x4 {
        let right = normalize(cross(SIMD3<Float>(0, 0, 1), sun)), up = cross(sun, right)
        let radius = Self.shadowRadius, depth: Float = 260
        // The map moves in full pixels, so the shadow edges stay still when the camera moves.
        let texel = Double(2 * radius) / Double(Self.shadowSize)
        func snap(_ axis: SIMD3<Float>) -> Float {
            let position = simd_dot(SIMD3<Double>(axis), camera.position)
            return Float(position - (position / texel).rounded(.down) * texel)
        }
        let ahead = SIMD3(camera.forward.x, 0, camera.forward.z) * radius * 0.45
        let aheadRight = (dot(right, ahead) / Float(texel)).rounded() * Float(texel)
        let aheadUp = (dot(up, ahead) / Float(texel)).rounded() * Float(texel)
        return simd_float4x4(rows: [
            SIMD4(right / radius, (snap(right) - aheadRight) / radius),
            SIMD4(up / radius, (snap(up) - aheadUp) / radius),
            SIMD4(-sun / (2 * depth), 0.5),
            SIMD4(0, 0, 0, 1),
        ])
    }

    private func prepareTargets(width: Int, height: Int) throws {
        if let scene, scene.width == width, scene.height == height { return }
        func make(_ format: MTLPixelFormat, samples: Int) throws -> MTLTexture {
            let descriptor = MTLTextureDescriptor.texture2DDescriptor(
                pixelFormat: format, width: width, height: height, mipmapped: false)
            descriptor.usage = samples > 1 ? .renderTarget : [.renderTarget, .shaderRead]
            descriptor.storageMode = samples > 1 ? .memoryless : .private
            if samples > 1 {
                descriptor.textureType = .type2DMultisample
                descriptor.sampleCount = samples
            }
            guard let texture = device.makeTexture(descriptor: descriptor) else {
                throw RenderError.resourceFailed("scene texture")
            }
            return texture
        }
        sceneSamples = try make(Self.sceneFormat, samples: Self.samples)
        sceneDepth = try make(.depth32Float, samples: Self.samples)
        scene = try make(Self.sceneFormat, samples: 1)
    }
}
