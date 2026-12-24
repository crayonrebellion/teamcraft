import Testing
import GameCore

@Test func blockKeepsKindAndState() {
    for kind in BlockKind.allCases {
        let block = Block(kind, state: 45)
        #expect(block.kind == kind)
        #expect(block.state == 45)
        #expect(BlockDefinition.of(kind).kind == kind)
    }
}

@Test func negativePositionsUseTheCorrectColumn() {
    let position = BlockPosition(x: -1, y: 5, z: -33)
    #expect(position.column == ColumnPosition(x: -1, z: -2))
    #expect(position.localX == 31)
    #expect(position.localZ == 31)
}

@Test func columnStoresOneChangedBlock() {
    var column = Column(position: .init(x: 0, z: 0))
    column[3, 100, 7] = Block(.lantern)
    column[3, 999, 7] = Block(.stone)
    #expect(column[3, 100, 7].kind == .lantern)
    #expect(column[4, 100, 7].isAir)
    #expect(column.sections.filter { !$0.isUniform }.count == 1)
    #expect(column.surfaceHeight(x: 3, z: 7) == 101)
}

@Test func sameSeedGivesSameTerrain() {
    let position = ColumnPosition(x: -4, z: 9)
    let first = TerrainGenerator(seed: 42).makeColumn(at: position)
    #expect(first == TerrainGenerator(seed: 42).makeColumn(at: position))
    #expect(first != TerrainGenerator(seed: 43).makeColumn(at: position))
}

@Test(arguments: [UInt32(1), 42, 2026, 99_999])
func spawnPointIsOnDryOpenGround(seed: UInt32) {
    let generator = TerrainGenerator(seed: seed)
    let spawn = generator.spawnPoint()
    let column = generator.makeColumn(at: spawn.column)
    #expect(spawn.y > Int32(WorldSize.seaLevel))
    #expect(column[spawn.localX, Int(spawn.y) - 1, spawn.localZ].definition.isSolid)
}

@Test func worldHasAllBiomesLandAndWater() {
    let generator = TerrainGenerator(seed: 42)
    var counts: [Biome: Int] = [:], water = 0, total = 0
    for z in stride(from: Int32(-4000), to: 4000, by: 40) {
        for x in stride(from: Int32(-4000), to: 4000, by: 40) {
            let ground = generator.surface(x: x, z: z)
            counts[ground.biome, default: 0] += 1
            if ground.height < WorldSize.seaLevel { water += 1 }
            total += 1
        }
    }
    let waterShare = Double(water) / Double(total)
    print("BIOMES", counts.map { "\($0.key)=\($0.value * 100 / total)%" }.sorted(), "WATER", waterShare)
    for biome in Biome.allCases { #expect(counts[biome, default: 0] * 100 > total, "\(biome) is too rare") }
    #expect(waterShare > 0.08 && waterShare < 0.55)
}

@Test func columnsHaveCavesOresAndTrees() {
    let generator = TerrainGenerator(seed: 42)
    var counts: [BlockKind: Int] = [:], hollow = 0, underground = 0
    let clock = ContinuousClock()
    var time = Duration.zero
    for z in Int32(-4)..<4 {
        for x in Int32(-4)..<4 {
            var column = Column(position: .init(x: 0, z: 0))
            time += clock.measure { column = generator.makeColumn(at: .init(x: x * 9, z: z * 9)) }
            for y in 0..<WorldSize.height {
                for bz in 0..<32 {
                    for bx in 0..<32 {
                        let block = column[bx, y, bz]
                        counts[block.kind, default: 0] += 1
                        if y < 80 {
                            underground += 1
                            if block.isAir { hollow += 1 }
                        }
                    }
                }
            }
        }
    }
    let share = Double(hollow) / Double(underground)
    print("CAVES", share, "TIME PER COLUMN", time / 64)
    for kind in [BlockKind.coalOre, .copperOre, .ironOre, .sparkOre, .starglassOre] {
        print("ORE", kind, counts[kind, default: 0] / 64)
        #expect(counts[kind, default: 0] > 0)
    }
    #expect(counts[.amberLog, default: 0] + counts[.silverLog, default: 0] + counts[.needleLog, default: 0] > 0)
    #expect(share > 0.02 && share < 0.2)
}
