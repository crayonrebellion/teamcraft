import GameCore
import Testing

private func villages(_ generator: TerrainGenerator, _ count: Int) -> [Village] {
    var found: [Village] = []
    for z in Int32(-3)...3 {
        for x in Int32(-3)...3 {
            guard found.count < count, let village = generator.nearestVillage(x: x * 500, z: z * 500),
                  !found.contains(where: { $0.center == village.center }) else { continue }
            found.append(village)
        }
    }
    return found
}

@Test(arguments: [UInt32(1), 42, 2026]) func villagesAreNearEachStart(seed: UInt32) throws {
    let generator = TerrainGenerator(seed: seed), start = generator.spawnPoint()
    let village = try #require(generator.nearestVillage(x: start.x, z: start.z))
    let dx = Double(village.center.x - start.x), dz = Double(village.center.z - start.z)
    #expect((dx * dx + dz * dz).squareRoot() < 500)
    #expect(generator.villages(around: start.x, start.z).first == village.center)
    #expect(generator.villages(around: start.x, start.z).count >= 10)
}

/// Each building must be complete, also when it is in two or more columns.
@Test func housesHaveADoorAFullChestAndARoof() throws {
    let generator = TerrainGenerator(seed: 42)
    for village in villages(generator, 5) {
        var columns: [ColumnPosition: Column] = [:]
        func block(_ x: Int32, _ y: Int32, _ z: Int32) -> Block {
            let p = BlockPosition(x: x, y: y, z: z)
            if columns[p.column] == nil { columns[p.column] = generator.makeColumn(at: p.column) }
            return columns[p.column]![p.localX, Int(y), p.localZ]
        }
        var houses = 0
        for plot in village.plots where plot.kind != .field && plot.kind != .pen {
            houses += 1
            var doors = 0, chests = 0, lanterns = 0
            for z in Int32(-4)...4 {
                for x in Int32(-4)...4 {
                    for y in Int32(0)..<8 {
                        let block = block(plot.place.x + x, plot.place.y + y, plot.place.z + z)
                        if block.kind.isDoor { doors += 1 }
                        if block.kind == .lantern { lanterns += 1 }
                        if block.kind == .chest {
                            #expect(Treasure.isNew(block))
                            let items = Treasure.items(at: BlockPosition(x: plot.place.x + x, y: plot.place.y + y, z: plot.place.z + z), state: block.state, seed: 42)
                            // A name tag and a leash can come in addition to the six usual items.
                            #expect((6...8).contains(items.count))
                            if plot.kind == .home { #expect(items.contains { $0.item == .thing(.apple) || $0.item == .thing(.bone) }) }
                            chests += 1
                        }
                    }
                }
            }
            #expect(doors == 2 && chests >= 1 && lanterns >= 1, "\(plot.kind) at \(plot.place): \(doors) \(chests) \(lanterns)")
            #expect(!block(plot.place.x, plot.place.y + 6, plot.place.z).isAir, "The roof is open")
            #expect(block(plot.place.x, plot.place.y, plot.place.z).isAir, "The room is not empty")
            #expect(block(plot.place.x, plot.place.y - 1, plot.place.z).definition.isSolid, "There is no floor")
        }
        #expect(houses >= 3)
    }
}

@Test func applesHangBelowLeaves() {
    // Apples grow in the amber forest, in the silver grove, and in the blossom valley.
    let generator = TerrainGenerator(seed: 42), start = generator.spawnPoint().column
    var apples = 0
    for z in Int32(-5)...5 {
        for x in Int32(-5)...5 {
            let column = generator.makeColumn(at: .init(x: start.x + x, z: start.z + z))
            for bz in 0..<32 { for bx in 0..<32 { for y in 96..<180 where column[bx, y, bz].kind == .hangingApple {
                apples += 1
                #expect(column[bx, y + 1, bz].definition.isSolid)
            } } }
        }
    }
    #expect(apples > 40, "\(apples) apples")
}

@Test func theLookOfAnAnimalFitsInItsDetail() {
    for breed in UInt8(0)..<8 {
        let look = AnimalLook(isYoung: breed % 2 == 0, isTame: true, isSitting: breed > 3, isFlying: true, breed: breed, ownerColor: 7 - breed)
        #expect(AnimalLook(look.detail) == look)
    }
}
