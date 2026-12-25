import GameCore
import Testing

private struct Room: BlockSource {
    var blocks: [BlockPosition: Block] = [:]
    func block(x: Int32, y: Int32, z: Int32) -> Block? { blocks[.init(x: x, y: y, z: z)] ?? .air }
}

private func place(_ kind: BlockKind, on base: BlockKind, _ normal: SIMD3<Int32>, look: SIMD3<Double> = [0, 0, -1]) -> Block? {
    let center = BlockPosition(x: 0, y: 10, z: 0), room = Room(blocks: [center: Block(base)])
    let hit = BlockHit(position: center, normal: normal, distance: 2, point: [0.5, 10.5, 0.5])
    return Placement.find(kind, hit: hit, look: look, in: room)?.0
}

@Test func furnitureGoesToTheCorrectPlaces() {
    // A line of lights hangs on a wall or below a ceiling.
    #expect(place(.fairyLights, on: .stone, [0, 0, 1])?.state == 0)
    #expect(place(.fairyLights, on: .stone, [-1, 0, 0])?.state == 1)
    #expect(place(.fairyLights, on: .stone, [0, -1, 0])?.state == 4)
    #expect(place(.fairyLights, on: .stone, [0, 1, 0]) == nil)
    #expect(place(.painting, on: .stone, [0, 1, 0]) == nil)
    #expect(place(.painting, on: .stone, [0, 0, 1]) != nil)
    #expect(place(.hangingLamp, on: .stone, [0, -1, 0]) != nil)
    #expect(place(.hangingLamp, on: .stone, [0, 1, 0]) == nil)
    // Small things stand on a table and on a fireplace, but not on a chair.
    #expect(place(.flowerPot, on: .amberTable, [0, 1, 0]) != nil)
    #expect(place(.flowerPot, on: .fireplace, [0, 1, 0]) != nil)
    #expect(place(.flowerPot, on: .amberChair, [0, 1, 0]) == nil)
    // The front of a chair is on the side of the player.
    #expect(place(.sofa, on: .stone, [0, 1, 0], look: [1, 0, 0])?.state == 1)
}

@Test func eachLookOfFurnitureIsCorrect() {
    for kind in BlockKind.allCases where Furniture.hasLooks(kind) {
        var block = Block(kind, state: kind == .fairyLights ? 4 : kind == .painting || kind.isSeat ? 3 : 0), states: Set<UInt8> = []
        let direction = block.state
        for _ in 0..<8 {
            states.insert(block.state)
            #expect(Placement.isCorrect(block))
            block = Furniture.next(block)
        }
        #expect(states.count == 8, "\(kind)")
        #expect(block.state == direction, "The direction stays")
    }
    for kind in BlockKind.allCases where kind.isFurniture && kind != .bookshelf {
        for state in UInt8(0)..<64 {
            let boxes = Block(kind, state: state).boxes
            #expect(!boxes.isEmpty)
            #expect(boxes.allSatisfy { $0.low.x < $0.high.x && $0.low.y < $0.high.y && $0.low.z < $0.high.z && $0.high.max() <= 16 }, "\(kind) \(state)")
        }
    }
    #expect(!Placement.isCorrect(Block(.coldFireplace)) && !Placement.isCorrect(Block(.fairyLights, state: 5)))
}

@Test func playerLooksAwayFromTheBackOfAChair() throws {
    let seat = try #require(Furniture.seat(on: Block(.amberChair, state: 1), at: .init(x: 4, y: 70, z: 2)))
    // The back is at positive x, so the player looks at negative x.
    #expect(abs(Double(seat.yaw).remainder(dividingBy: 2 * .pi) + .pi / 2) < 0.001)
    #expect(seat.position.x < 4.5 && seat.position.y == 70.5)
    #expect(Furniture.seat(on: Block(.amberTable), at: .init(x: 0, y: 0, z: 0)) == nil)
}

@Test func foodPlantsGiveMoreFood() {
    #expect(Farming.crops.count == 6)
    for (plant, food) in Farming.crops {
        #expect(plant.isCrop && Farming.crop(from: .thing(food)) == plant)
        #expect(Farming.canStand(plant, on: .tilledSoil) && !Farming.canStand(plant, on: .turf))
        #expect(Mining.drops(from: Block(plant, state: 1), with: nil, random: 0.9) == [ItemStack(.thing(food))])
        for random in [Float(0), 0.5, 0.99] {
            let drops = Mining.drops(from: Block(plant, state: Farming.ripeStage), with: nil, random: random)
            #expect(drops.count == 1 && drops[0].item == .thing(food) && (2...4).contains(drops[0].count))
        }
        #expect(Item.thing(food).food != nil)
        #expect(Glimmer.points(for: plant, state: Farming.ripeStage) == 1)
    }
    #expect(Farming.crop(from: .thing(.apple)) == nil && Farming.crop(from: .thing(.grainSeed)) == .grainCrop)
}
