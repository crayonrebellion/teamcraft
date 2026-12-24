import GameCore

/// One flat rectangle. The vertex shader reads this data directly.
public struct Quad: Sendable, Equatable {
    /// x: 5 bits, z: 5 bits at 6, y: 9 bits at 12, face: 4 bits at 21, flags from 25.
    var place: UInt32
    /// Texture: 10 bits, width - 1: 5 bits at 10, height - 1: 5 bits at 15.
    var look: UInt32
    /// Sky, red, green, and blue light with 6 bits each, then 2 bits of corner shadow.
    var corner0, corner1, corner2, corner3: UInt32

    static let lowered: UInt32 = 1 << 25
    static let cutout: UInt32 = 1 << 26
    static let glow: UInt32 = 1 << 27
    static let sway: UInt32 = 1 << 28
    /// A large tuft of leaves that goes past the edges of its block.
    static let puff: UInt32 = 1 << 29
    /// A flat block, such as a bedroll.
    static let flat: UInt32 = 1 << 30
}

public struct ColumnMesh: Sendable {
    public internal(set) var solid: [Quad] = []
    public internal(set) var water: [Quad] = []
    /// The quads that belong to each section, from the bottom to the top.
    var solidRanges: [Range<Int>] = []
    var waterRanges: [Range<Int>] = []
}

/// Changes blocks into rectangles, and joins equal faces to decrease their number.
public enum Mesher {
    private struct Face: Equatable {
        var texture: UInt32 = .max
        var flags: UInt32 = 0
        var c0: UInt32 = 0, c1: UInt32 = 0, c2: UInt32 = 0, c3: UInt32 = 0
        var isWater = false
        var canJoin: Bool { c0 == c1 && c1 == c2 && c2 == c3 }
        static let none = Face()
    }

    private struct Look {
        var shape = BlockShape.empty
        var isOpaque = false
        var isLeaf = false
        var isCrop = false
        var flags: UInt32 = 0
        var top: UInt32 = 0, side: UInt32 = 0, bottom: UInt32 = 0, tuft: UInt32 = 0
    }

    private static let looks: [Look] = {
        var table = [Look](repeating: Look(), count: 1024)
        for block in BlockDefinition.all {
            let faces = TextureID.faces(of: block.kind)
            var flags: UInt32 = 0
            if block.shape == .plant { flags = Quad.cutout | Quad.sway }
            if block.tool == .shears || block.kind == .glass { flags = Quad.cutout }
            if block.shape == .mat { flags = Quad.flat }
            if block.light != .zero { flags |= Quad.glow }
            table[Int(block.kind.rawValue)] = Look(
                shape: block.shape, isOpaque: block.shape == .cube && block.opacity == 15,
                isLeaf: block.tool == .shears, isCrop: block.kind == .grainCrop, flags: flags,
                top: faces.top.rawValue, side: faces.side.rawValue, bottom: faces.bottom.rawValue,
                tuft: TextureID.tuft(of: block.kind).rawValue)
        }
        return table
    }()

    public static func build(_ region: LitRegion) -> ColumnMesh {
        var mesh = ColumnMesh()
        region.blocks.withUnsafeBufferPointer { blocks in
            region.sky.withUnsafeBufferPointer { sky in
                region.red.withUnsafeBufferPointer { red in
                    region.green.withUnsafeBufferPointer { green in
                        region.blue.withUnsafeBufferPointer { blue in
                            looks.withUnsafeBufferPointer { looks in
                                Builder(blocks: blocks, sky: sky, red: red, green: green, blue: blue,
                                        looks: looks, height: region.height).run(&mesh)
                            }
                        }
                    }
                }
            }
        }
        return mesh
    }

    private struct Builder {
        let blocks: UnsafeBufferPointer<Block>
        let sky, red, green, blue: UnsafeBufferPointer<UInt8>
        let looks: UnsafeBufferPointer<Look>
        let height: Int

        @inline(__always) func look(_ i: Int) -> Look { looks[Int(blocks[i].rawValue & 0x3FF)] }

        func run(_ mesh: inout ColumnMesh) {
            var mask = [Face](repeating: .none, count: 1024)
            for section in 0..<WorldSize.sectionsPerColumn {
                let solidStart = mesh.solid.count, waterStart = mesh.water.count
                if section * 32 < height - 2, hasBlocks(section) {
                    for face in 0..<6 {
                        for slice in 0..<32 {
                            if fillMask(&mask, face: face, slice: slice, bottom: section * 32) {
                                join(&mask, face: face, slice: slice, bottom: section * 32, &mesh)
                            }
                        }
                    }
                    addPlants(bottom: section * 32, &mesh)
                }
                mesh.solidRanges.append(solidStart..<mesh.solid.count)
                mesh.waterRanges.append(waterStart..<mesh.water.count)
            }
        }

        private func hasBlocks(_ section: Int) -> Bool {
            for y in (section * 32)..<(section * 32 + 32) {
                for z in 16..<48 {
                    for x in 16..<48 where !blocks[LitRegion.index(x, y, z)].isAir { return true }
                }
            }
            return false
        }

        /// The position of a cell from its slice, u, and v values.
        @inline(__always)
        private func cell(_ axis: Int, _ slice: Int, _ u: Int, _ v: Int) -> (Int, Int, Int) {
            switch axis {
            case 0: (slice, v, u)
            case 1: (u, slice, v)
            default: (u, v, slice)
            }
        }

        private func fillMask(_ mask: inout [Face], face: Int, slice: Int, bottom: Int) -> Bool {
            let axis = face >> 1, sign = face & 1 == 0 ? 1 : -1
            let step = [1, 4096, 64][axis] * sign
            let uStep = axis == 0 ? 64 : 1, vStep = axis == 1 ? 64 : 4096
            var found = false
            for v in 0..<32 {
                for u in 0..<32 {
                    let slot = u | (v << 5)
                    mask[slot] = .none
                    let (x, localY, z) = cell(axis, slice, u, v)
                    let y = bottom + localY
                    let i = LitRegion.index(x + 16, y, z + 16)
                    let block = blocks[i]
                    if block.isAir { continue }
                    let own = look(i)
                    guard own.shape == .cube || own.shape == .fluid || own.shape == .mat else { continue }
                    if axis == 1, y + sign < 0 { continue }
                    let front = i + step
                    let other = look(front)
                    if other.isOpaque { continue }
                    if !own.isOpaque, blocks[front].rawValue & 0x3FF == block.rawValue & 0x3FF { continue }
                    var result = Face()
                    result.texture = face == 2 ? own.top : face == 3 ? own.bottom : own.side
                    result.flags = own.flags
                    result.isWater = own.shape == .fluid
                    if result.isWater, look(i + 4096).shape != .fluid { result.flags |= Quad.lowered }
                    // The layer below the world does not exist, so it must count as a wall.
                    let floor = axis != 1 && y == 0
                    result.c0 = corner(front, -uStep, floor ? nil : -vStep)
                    result.c1 = corner(front, uStep, floor ? nil : -vStep)
                    result.c2 = corner(front, -uStep, vStep)
                    result.c3 = corner(front, uStep, vStep)
                    mask[slot] = result
                    found = true
                }
            }
            return found
        }

        /// The mean light of the four cells that touch one corner.
        private func corner(_ front: Int, _ du: Int, _ dv: Int?) -> UInt32 {
            var total = SIMD4<Int32>.zero, count: Int32 = 0
            @inline(__always) func add(_ i: Int) {
                total &+= SIMD4(Int32(sky[i]), Int32(red[i]), Int32(green[i]), Int32(blue[i]))
                count += 1
            }
            add(front)
            let sideU = look(front + du).isOpaque
            let sideV = dv.map { look(front + $0).isOpaque } ?? true
            if !sideU { add(front + du) }
            if let dv, !sideV { add(front + dv) }
            let diagonal: Bool
            if let dv, !(sideU && sideV) {
                diagonal = look(front + du + dv).isOpaque
                if !diagonal { add(front + du + dv) }
            } else {
                diagonal = true
            }
            let open: UInt32 = sideU && sideV ? 0 : 3 - (sideU ? 1 : 0) - (sideV ? 1 : 0) - (diagonal ? 1 : 0)
            let light = total &* 4 / SIMD4(repeating: count)
            return UInt32(light.x) | UInt32(light.y) << 6 | UInt32(light.z) << 12 | UInt32(light.w) << 18 | open << 24
        }

        private func join(_ mask: inout [Face], face: Int, slice: Int, bottom: Int, _ mesh: inout ColumnMesh) {
            for v in 0..<32 {
                var u = 0
                while u < 32 {
                    let item = mask[u | (v << 5)]
                    if item.texture == .max {
                        u += 1
                        continue
                    }
                    var width = 1, height = 1
                    if item.canJoin {
                        while u + width < 32, mask[(u + width) | (v << 5)] == item { width += 1 }
                        grow: while v + height < 32 {
                            for k in 0..<width where mask[(u + k) | ((v + height) << 5)] != item { break grow }
                            height += 1
                        }
                    }
                    for dv in 0..<height {
                        for du in 0..<width { mask[(u + du) | ((v + dv) << 5)] = .none }
                    }
                    let (x, y, z) = cell(face >> 1, slice, u, v)
                    let quad = Quad(
                        place: UInt32(x) | UInt32(z) << 6 | UInt32(bottom + y) << 12 | UInt32(face) << 21 | item.flags,
                        look: item.texture | UInt32(width - 1) << 10 | UInt32(height - 1) << 15,
                        corner0: item.c0, corner1: item.c1, corner2: item.c2, corner3: item.c3)
                    if item.isWater { mesh.water.append(quad) } else { mesh.solid.append(quad) }
                    u += width
                }
            }
        }

        private func isOpenToAir(_ i: Int, _ y: Int) -> Bool {
            for step in [1, -1, 64, -64, 4096] where blocks[i + step].isAir { return true }
            return y > 0 && blocks[i - 4096].isAir
        }

        private func addPlants(bottom: Int, _ mesh: inout ColumnMesh) {
            for y in bottom..<(bottom + 32) {
                for z in 0..<32 {
                    for x in 0..<32 {
                        let i = LitRegion.index(x + 16, y, z + 16)
                        if blocks[i].isAir { continue }
                        let own = look(i)
                        guard own.shape == .plant || (own.isLeaf && isOpenToAir(i, y)) else { continue }
                        let flags = own.isLeaf ? own.flags | Quad.sway | Quad.puff : own.flags
                        let light = UInt32(sky[i]) * 4 | UInt32(red[i]) * 4 << 6
                            | UInt32(green[i]) * 4 << 12 | UInt32(blue[i]) * 4 << 18 | 3 << 24
                        for face in UInt32(6)...9 {
                            mesh.solid.append(Quad(
                                place: UInt32(x) | UInt32(z) << 6 | UInt32(y) << 12 | face << 21 | flags,
                                look: own.isLeaf ? own.tuft : own.side + (own.isCrop ? UInt32(min(blocks[i].state, 3)) : 0), corner0: light, corner1: light, corner2: light, corner3: light))
                        }
                    }
                }
            }
        }
    }
}
