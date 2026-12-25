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
    /// A flat block, such as a bedroll.
    static let flat: UInt32 = 1 << 30
    /// A small box in a block. The look value then holds u0, v0, u1 - 1, v1 - 1 (4 bits each), and the depth.
    static let box: UInt32 = 1 << 31
    /// In a box, this bit of the look value makes a triangle. The v0 value gives the side that goes down.
    static let triangle: UInt32 = 1 << 31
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
        /// A block of small boxes that stops light. Its own cell is dark.
        var isDark = false
        var isCrop = false
        var flags: UInt32 = 0
        var top: UInt32 = 0, side: UInt32 = 0, bottom: UInt32 = 0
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
                shape: block.shape, isOpaque: block.shape == .cube && block.opacity == 15, isDark: block.shape == .parts && block.opacity == 15,
                isCrop: block.kind.isCrop, flags: flags,
                top: faces.top.rawValue, side: faces.side.rawValue, bottom: faces.bottom.rawValue)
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
                    addParts(bottom: section * 32, &mesh)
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
            @inline(__always) func light(_ i: Int) -> SIMD4<Int32> {
                SIMD4(Int32(sky[i]), Int32(red[i]), Int32(green[i]), Int32(blue[i]))
            }
            @inline(__always) func add(_ i: Int) {
                count += 1
                guard look(i).isDark else { return total &+= light(i) }
                var best = SIMD4<Int32>.zero
                for j in [i + 1, i - 1, i + 64, i - 64, i + 4096, i - 4096] where j >= 0 && j < sky.count && !look(j).isOpaque {
                    best = pointwiseMax(best, light(j))
                }
                total &+= best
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

        private func addPlants(bottom: Int, _ mesh: inout ColumnMesh) {
            for y in bottom..<(bottom + 32) {
                for z in 0..<32 {
                    for x in 0..<32 {
                        let i = LitRegion.index(x + 16, y, z + 16)
                        if blocks[i].isAir { continue }
                        let own = look(i)
                        guard own.shape == .plant else { continue }
                        let light = UInt32(sky[i]) * 4 | UInt32(red[i]) * 4 << 6
                            | UInt32(green[i]) * 4 << 12 | UInt32(blue[i]) * 4 << 18 | 3 << 24
                        for face in UInt32(6)...9 {
                            mesh.solid.append(Quad(
                                place: UInt32(x) | UInt32(z) << 6 | UInt32(y) << 12 | face << 21 | own.flags,
                                look: own.side + (own.isCrop ? UInt32(min(blocks[i].state, 3)) : 0),
                                corner0: light, corner1: light, corner2: light, corner3: light))
                        }
                    }
                }
            }
        }

        // MARK: Small boxes

        private func addParts(bottom: Int, _ mesh: inout ColumnMesh) {
            for y in bottom..<(bottom + 32) {
                for z in 0..<32 {
                    for x in 0..<32 {
                        let i = LitRegion.index(x + 16, y, z + 16)
                        guard !blocks[i].isAir, look(i).shape == .parts else { continue }
                        let block = blocks[i], place = UInt32(x) | UInt32(z) << 6 | UInt32(y) << 12
                        if block.kind.form?.form == .slope {
                            addSlope(block, i, y, place, &mesh)
                        } else {
                            for box in block.boxes { add(box, of: block, i, y, place, &mesh) }
                            addArms(of: block, i, y, place, &mesh)
                        }
                    }
                }
            }
        }

        private func isHidden(_ face: Int, _ i: Int, _ y: Int) -> Bool {
            if face == 3, y == 0 { return true }
            return look(i + step(face)).isOpaque
        }

        private func step(_ face: Int) -> Int { [1, -1, 4096, -4096, 64, -64][face] }

        /// The light of the four corners of a face.
        private func corners(_ face: Int, _ i: Int, _ y: Int, isAtEdge: Bool) -> [UInt32] {
            let axis = face >> 1, front = isAtEdge ? i + step(face) : i
            let u = axis == 0 ? 64 : 1, v = axis == 1 ? 64 : 4096
            let down: Int? = axis != 1 && y == 0 ? nil : -v
            return [corner(front, -u, down), corner(front, u, down), corner(front, -u, v), corner(front, u, v)]
        }

        private func add(_ box: BlockBox, of block: Block, _ i: Int, _ y: Int, _ place: UInt32, _ mesh: inout ColumnMesh) {
            let faces = TextureID.faces(of: block, box.part)
            let glow = faces.side.isLit ? Quad.glow : 0
            for face in 0..<6 {
                let axis = face >> 1, isPositive = face & 1 == 0
                let depth = isPositive ? box.high[axis] : box.low[axis], isAtEdge = depth == (isPositive ? 16 : 0)
                if isAtEdge, isHidden(face, i, y) { continue }
                let u = axis == 0 ? 2 : 0, v = axis == 1 ? 2 : 1
                let texture = face == 2 ? faces.top : face == 3 ? faces.bottom : faces.side
                let light = corners(face, i, y, isAtEdge: isAtEdge)
                var look = texture.rawValue | UInt32(box.low[u]) << 10 | UInt32(box.low[v]) << 14
                look |= UInt32(box.high[u] - 1) << 18 | UInt32(box.high[v] - 1) << 22 | UInt32(depth) << 26
                mesh.solid.append(Quad(place: place | UInt32(face) << 21 | Quad.box | glow, look: look,
                                       corner0: light[0], corner1: light[1], corner2: light[2], corner3: light[3]))
            }
        }

        private func addSlope(_ block: Block, _ i: Int, _ y: Int, _ place: UInt32, _ mesh: inout ColumnMesh) {
            let facing = Int(block.state & 3), faces = TextureID.faces(of: block, .main)
            let light = corner(i, 0, 0)
            mesh.solid.append(Quad(place: place | UInt32(10 + facing) << 21, look: faces.top.rawValue,
                                   corner0: light, corner1: light, corner2: light, corner3: light))
            // The face numbers of the high side for each direction.
            let back = [5, 0, 4, 1][facing], isAlongX = facing % 2 == 1
            let lowSide: UInt32 = facing == 0 || facing == 3 ? 1 : 0
            for face in [3, back] + (isAlongX ? [4, 5] : [0, 1]) where !isHidden(face, i, y) {
                let depth: UInt32 = face & 1 == 0 ? 16 : 0, light = corners(face, i, y, isAtEdge: true)
                var look = (face == 3 ? faces.bottom : faces.side).rawValue | 15 << 18 | 15 << 22 | depth << 26
                if face != 3, face != back { look |= Quad.triangle | lowSide << 14 }
                mesh.solid.append(Quad(place: place | UInt32(face) << 21 | Quad.box, look: look,
                                       corner0: light[0], corner1: light[1], corner2: light[2], corner3: light[3]))
            }
        }

        /// Adds the parts that go from a fence or a wire to its neighbors.
        private func addArms(of block: Block, _ i: Int, _ y: Int, _ place: UInt32, _ mesh: inout ColumnMesh) {
            let steps = [-64, 1, 64, -1]
            if block.kind.isFence {
                for (direction, step) in steps.enumerated() {
                    let other = blocks[i + step]
                    guard other.kind.isFence || other.kind.isDoor || look(i + step).isOpaque else { continue }
                    for low in [UInt8(5), 11] {
                        add(BlockBox(from: [7, low, 0], to: [9, low + 3, 6], .main).turned(to: direction), of: block, i, y, place, &mesh)
                    }
                }
            } else if block.kind == .sofa {
                // Only the two ends of a long sofa have an arm.
                let facing = Int(block.state & 3)
                for side in [-1, 1] {
                    let other = blocks[i + steps[(facing + side + 4) % 4]]
                    if other.kind == .sofa, other.state & 3 == block.state & 3 { continue }
                    add(Furniture.sofaArm(side: side).turned(to: facing), of: block, i, y, place, &mesh)
                }
            } else if block.isWire {
                let part: BlockBox.Part = block.state > 0 ? .lit : .dark
                for (direction, step) in steps.enumerated() {
                    let other = blocks[i + step], isUp = blocks[i + step + 4096].isWire && !look(i + 4096).isOpaque
                    let isDown = y > 0 && !look(i + step).isOpaque && blocks[i + step - 4096].isWire
                    guard other.isCircuitPart || isUp || isDown else { continue }
                    add(BlockBox(from: [7, 0, 0], to: [9, 1, 6], part).turned(to: direction), of: block, i, y, place, &mesh)
                    if isUp { add(BlockBox(from: [7, 0, 0], to: [9, 16, 1], part).turned(to: direction), of: block, i, y, place, &mesh) }
                }
            }
        }
    }
}
