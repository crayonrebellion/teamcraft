import Testing
import GameCore

@Test func reefIsTheSameForTheSameSeedAndHasAWell() {
    let generator = TerrainGenerator(seed: 42), place = Underglow.well.column
    let column = generator.makeColumn(at: place)
    #expect(column == TerrainGenerator(seed: 42).makeColumn(at: place))
    let well = Underglow.well, start = Underglow.arrival
    #expect(column[well.localX, Int(well.y), well.localZ].kind == .glowWell)
    // The place of arrival is open, and it has ground.
    let feet = BlockPosition(x: Int32(start.x.rounded(.down)), y: Int32(start.y), z: Int32(start.z.rounded(.down)))
    #expect(column[feet.localX, Int(feet.y), feet.localZ].isAir)
    #expect(column[feet.localX, Int(feet.y) - 1, feet.localZ].definition.isSolid)
    let bell = Underglow.bell
    #expect(generator.makeColumn(at: bell.column)[bell.localX, Int(bell.y), bell.localZ].kind == .tideBell)
}

@Test(arguments: [UInt32(1), 42, 2026])
func wellsRoomsAndRuinsAreInTheWorld(seed: UInt32) throws {
    let generator = TerrainGenerator(seed: seed)
    let well = try #require(generator.nearestWell(x: 0, z: 0))
    #expect(generator.makeColumn(at: well.column)[well.localX, Int(well.y), well.localZ].kind == .dryWell)
    var nests = 0, chests = 0
    for z in Int32(-6)..<6 {
        for x in Int32(-6)..<6 {
            let column = generator.makeColumn(at: .init(x: x, z: z))
            for section in column.sections where !section.isUniform {
                for y in 0..<32 { for bz in 0..<32 { for bx in 0..<32 {
                    let block = section[bx, y, bz]
                    if block.kind == .gloomNest { nests += 1 }
                    if block.kind == .chest, block.state == Treasure.state { chests += 1 }
                } } }
            }
        }
    }
    #expect(nests >= 3 && nests <= 40, "\(nests) nests")
    #expect(chests >= 5, "\(chests) chests")
}

@Test func runesMakeToolsBetterAndKeepTheirDataInASatchel() throws {
    var satchel = Satchel()
    _ = satchel.add(ItemStack(.thing(.ironPick)))
    #expect(satchel.engrave(slot: 0, rune: .haste) == nil, "The items for the price are missing")
    _ = satchel.add(ItemStack(.thing(.starglass), 4))
    #expect(satchel.engrave(slot: 0, rune: .keen) == nil, "This rune does not fit a pick")
    #expect(satchel.engrave(slot: 0, rune: .haste) == 40)
    #expect(satchel.engrave(slot: 0, rune: .haste) == 120)
    #expect(satchel.count(of: .thing(.starglass)) == 0)
    let pick = try #require(satchel.slots[0]?.tool), plain = try #require(Item.thing(.ironPick).tool)
    #expect(pick.speed > plain.speed * 1.5)
    var writer = ByteWriter()
    satchel.write(to: &writer)
    var reader = ByteReader(writer.bytes)
    #expect(try Satchel(from: &reader, count: Satchel.playerCount) == satchel)
    // The rune stays when the tool moves.
    satchel.move(0, to: 9, count: 1)
    #expect(satchel.slots[9]?.runeLevel == 2)
}

private struct Floor: BlockSource {
    func block(x: Int32, y: Int32, z: Int32) -> Block? { y < 10 ? Block(.stone) : .air }
}

@Test func playersJumpHigherInTheUnderglow() {
    func height(_ x: Double) -> Double {
        var body = PlayerBody(position: [x, 10, 0.5]), input = MoveInput(), best = 0.0
        body.step(input, yaw: 0, world: Floor(), time: 1.0 / 60)
        input.jump = true
        for step in 0..<90 {
            if step == 2 { input.jump = false }
            body.step(input, yaw: 0, world: Floor(), time: 1.0 / 60)
            best = max(best, body.position.y - 10)
        }
        return best
    }
    #expect(height(0.5) < 1.4)
    #expect(height(Double(Underglow.start) + 0.5) > 2.6)
}
