import Foundation
import GameCore

struct Animal {
    var kind: AnimalKind
    var body: PlayerBody
    var yaw: Float = 0
    /// The seconds until a young animal is an adult.
    var youth = 0.0
    /// The seconds until the animal can give its next gift.
    var giftDelay = 0.0
    /// The seconds that the animal looks for a partner.
    var happyTime = 0.0
    var restTime = 0.0
    var thinkDelay = 0.0
    var input = MoveInput()
}

private func distance(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double { ((a - b) * (a - b)).sum().squareRoot() }

extension GameHost {
    private static let animalLimit = 150

    // MARK: Plants

    /// Finds the blocks in a new column that change with time.
    static func findParts(in column: Column) -> [(BlockPosition, Block)] {
        var result: [(BlockPosition, Block)] = []
        for (index, section) in column.sections.enumerated() where !section.isUniform {
            for y in 0..<32 {
                for z in 0..<32 {
                    for x in 0..<32 {
                        let block = section[x, y, z]
                        guard Farming.isGrowing(block) || block.isCircuitPart || block.kind == .gloomNest else { continue }
                        result.append((BlockPosition(x: column.position.x * 32 + Int32(x), y: Int32(index * 32 + y),
                                                     z: column.position.z * 32 + Int32(z)), block))
                    }
                }
            }
        }
        return result
    }

    func addParts(_ parts: [(BlockPosition, Block)]) {
        for (place, block) in parts {
            if block.kind == .gloomNest { nests.insert(place) }
            else if block.isCircuitPart { circuitPlaces.insert(place) }
            else { growing.insert(place) }
            if block.kind == .stepPlate, block.state != 0 { pressedPlates[place] = stepNumber }
        }
    }

    /// The host calls this function one time each second.
    func growPlants() {
        for position in growing {
            guard let plant = block(at: position), Farming.isGrowing(plant) else {
                growing.remove(position)
                continue
            }
            if plant.kind == .grainCrop {
                guard Double.random(in: 0..<1) < (hasWater(near: position) || settings.weather != .clear ? 1.0 / 35 : 1.0 / 80) else { continue }
                setBlock(Block(.grainCrop, state: plant.state + 1), at: position)
            } else if Double.random(in: 0..<1) < 1.0 / 150 {
                growTree(plant.kind, at: position)
            }
        }
    }

    private func hasWater(near p: BlockPosition) -> Bool {
        for z in Int32(-4)...4 {
            for x in Int32(-4)...4 where block(at: .init(x: p.x + x, y: p.y - 1, z: p.z + z))?.kind == .water { return true }
        }
        return false
    }

    func growTree(_ seedling: BlockKind, at p: BlockPosition) {
        let parts = Tree.parts(from: seedling, random: .random(in: 0...UInt32.max))
        func place(_ part: Tree.Part) -> BlockPosition {
            .init(x: p.x + Int32(part.x), y: p.y + Int32(part.y), z: p.z + Int32(part.z))
        }
        // The tree waits when a block, a player, or an area that is not in memory is in its place.
        for part in parts {
            guard let old = block(at: place(part)) else { return }
            if part.isLog, old.definition.isSolid && old.definition.tool != .shears { return }
            if part.isLog, players.values.contains(where: { PlayerBody(position: $0.pose.position).overlaps(place(part)) }) { return }
        }
        for part in parts {
            let old = block(at: place(part))!.definition
            if part.isLog || old.shape == .empty || old.shape == .plant { setBlock(Block(part.kind), at: place(part)) }
        }
    }

    /// Uses the item in the hand on a block. Returns true when something changes.
    func useItem(on position: BlockPosition, _ number: UInt16) -> Bool {
        guard let player = players[number], let ground = block(at: position), let item = player.heldItem?.item else { return false }
        let above = BlockPosition(x: position.x, y: position.y + 1, z: position.z)
        guard let space = block(at: above), space.isAir || space.definition.shape == .plant else { return false }
        if item.tool?.kind == .shovel, [.turf, .soil, .snowTurf, .peat].contains(ground.kind) {
            setBlock(.air, at: above)
            setBlock(Block(.tilledSoil), at: position)
            _ = players[number]!.satchel.useTool(at: player.selectedSlot)
        } else if item == .thing(.grainSeed), ground.kind == .tilledSoil, space.isAir {
            setBlock(Block(.grainCrop), at: above)
            _ = players[number]!.satchel.take(1, from: player.selectedSlot)
        } else if item == .thing(.berries), Farming.canStand(.berryBush, on: ground.kind), space.isAir, player.vitals.energy >= Vitals.limit {
            setBlock(Block(.berryBush), at: above)
            _ = players[number]!.satchel.take(1, from: player.selectedSlot)
        } else {
            return false
        }
        sendSatchel(number)
        return true
    }

    // MARK: Animals

    public var animalCount: Int { animals.count }

    @discardableResult
    public func addAnimal(_ kind: AnimalKind, at position: SIMD3<Double>, isYoung: Bool = false) -> UInt32 {
        let id = nextEntity
        nextEntity &+= 1
        animals[id] = Animal(kind: kind, body: PlayerBody(position: position), yaw: .random(in: -.pi ... .pi),
                             youth: isYoung ? 240 : 0, giftDelay: isYoung ? kind.gift.delay : 0)
        return id
    }

    /// Adds animals to some new columns. Returns true when the host must save the column,
    /// because a saved column does not get animals again.
    func addFirstAnimals(to column: Column) -> Bool {
        let p = column.position
        guard PositionHash.unit(p.x, 77, p.z, settings.seed) < 0.10, animals.count < Self.animalLimit else { return false }
        let number = PositionHash.value(p.x, 78, p.z, settings.seed)
        let kind = AnimalKind.allCases[Int(number % 3)], x = 8 + Int((number >> 4) & 15), z = 8 + Int((number >> 8) & 15)
        var added = false
        for step in 0..<(2 + Int((number >> 12) & 1)) {
            let bx = x + step * 2, y = column.surfaceHeight(x: bx, z: z)
            guard y > WorldSize.seaLevel, [.turf, .snowTurf, .peat].contains(column[bx, y - 1, z].kind) else { continue }
            addAnimal(kind, at: SIMD3(Double(p.x * 32) + Double(bx) + 0.5, Double(y), Double(p.z * 32) + Double(z) + 0.5))
            added = true
        }
        return added
    }

    func stepAnimals(time: Double) {
        let blocks = HostBlocks { self.block(at: $0) }
        for id in animals.keys.sorted() {
            guard var animal = animals[id] else { continue }
            let position = animal.body.position
            guard players.values.contains(where: { distance($0.pose.position, position) < 80 }) else { continue }
            animal.youth = max(animal.youth - time, 0)
            animal.giftDelay = max(animal.giftDelay - time, 0)
            animal.happyTime = max(animal.happyTime - time, 0)
            animal.restTime = max(animal.restTime - time, 0)
            animal.thinkDelay -= time
            if animal.kind != .woolback, animal.youth == 0, animal.giftDelay == 0 {
                animal.giftDelay = animal.kind.gift.delay * .random(in: 0.8...1.4)
                addDrop(ItemStack(animal.kind.gift.item), at: position + [0, 0.3, 0])
            }

            let partner = animal.happyTime > 0 ? animals.first {
                $0.key != id && $0.value.kind == animal.kind && $0.value.happyTime > 0
                    && distance($0.value.body.position, position) < 12
            } : nil
            let friend = players.values.first { $0.heldItem?.item == animal.kind.food && distance($0.pose.position, position) < 9 }
            if let partner {
                walk(&animal, to: partner.value.body.position, near: 0.9)
                if distance(partner.value.body.position, position) < 1.6, animals.count < Self.animalLimit {
                    animal.happyTime = 0
                    animal.restTime = 200
                    animals[partner.key]!.happyTime = 0
                    animals[partner.key]!.restTime = 200
                    addAnimal(animal.kind, at: position, isYoung: true)
                }
            } else if let friend {
                walk(&animal, to: friend.pose.position, near: 2)
            } else if animal.thinkDelay <= 0 {
                animal.thinkDelay = .random(in: 2...6)
                animal.yaw = .random(in: -.pi ... .pi)
                animal.input.forward = Int.random(in: 0..<3) == 0 ? 0.22 : 0
            }
            animal.input.jump = animal.body.isInWater
            for _ in 0..<3 { animal.body.step(animal.input, yaw: animal.yaw, world: blocks, time: time / 3) }
            animals[id] = animal
        }
    }

    private func walk(_ animal: inout Animal, to goal: SIMD3<Double>, near: Double) {
        let offset = goal - animal.body.position
        animal.yaw = Float(atan2(offset.x, -offset.z))
        animal.input.forward = distance(goal, animal.body.position) > near ? 0.36 : 0
        animal.thinkDelay = 1
    }

    /// Feeds or shears an animal.
    func touch(_ id: UInt32, _ number: UInt16) {
        guard let player = players[number], player.vitals.isAlive, var animal = animals[id],
              distance(player.pose.position, animal.body.position) < 5, let item = player.heldItem?.item else { return }
        if item == animal.kind.food {
            if animal.youth > 0 { animal.youth = max(animal.youth - 40, 0) }
            else if animal.happyTime == 0, animal.restTime == 0 { animal.happyTime = 30 }
            else { return }
            _ = players[number]!.satchel.take(1, from: player.selectedSlot)
        } else if item == .thing(.shears), animal.kind == .woolback, animal.youth == 0, animal.giftDelay == 0 {
            animal.giftDelay = animal.kind.gift.delay
            _ = players[number]!.satchel.useTool(at: player.selectedSlot)
            give(ItemStack(animal.kind.gift.item, .random(in: 1...3)), to: number)
        } else {
            return
        }
        animals[id] = animal
        sendSatchel(number)
    }

    // MARK: Fishing

    /// Throws the line, or pulls it from the water.
    func fish(_ position: BlockPosition?, _ number: UInt16) {
        guard let player = players[number], player.vitals.isAlive, player.heldItem?.item == .thing(.fishingRod) else { return }
        if let line = player.line {
            players[number]!.line = nil
            let wait = stepNumber - line.biteStep
            if wait >= 0, wait < Self.biteLength { give(ItemStack(.thing(.glimmerfin)), to: number) }
        } else if let position, block(at: position)?.kind == .water {
            let offset = SIMD3(Double(position.x) + 0.5, Double(position.y) + 0.9, Double(position.z) + 0.5)
            guard distance(offset, player.pose.position) < 14 else { return }
            players[number]!.line = (offset, stepNumber + .random(in: 4...11) * Self.stepsPerSecond)
        }
    }

    /// The player has this number of steps to pull a fish from the water.
    private static var biteLength: Int { 80 }

    func stepLines() {
        for player in players.values {
            guard let line = player.line else { continue }
            let isLost = stepNumber > line.biteStep + Self.biteLength || !player.vitals.isAlive
                || player.heldItem?.item != .thing(.fishingRod) || distance(line.position, player.pose.position) > 18
            if isLost { players[player.number]!.line = nil }
        }
    }

    // MARK: Rest

    func rest(at position: BlockPosition, _ number: UInt16) {
        players[number]!.home = position
        guard isNight else { return sendText("This bedroll is now your home. You can sleep here at night.", to: number) }
        players[number]!.isResting = true
        let awake = players.values.count { !$0.isResting && $0.vitals.isAlive }
        guard awake == 0 else {
            return sendAll(.chat(player: 0, "\(players[number]!.name) sleeps. \(awake) more must sleep to skip the night."))
        }
        setTime(0.25)
        for key in players.keys { players[key]!.isResting = false }
        creatures = creatures.filter { Underglow.contains($0.value.body.position.x) }
        sendAll(.chat(player: 0, "Good morning."))
    }

    private func sendText(_ text: String, to number: UInt16) {
        if let player = players[number] { send(.chat(player: 0, text), to: player) }
    }

    // MARK: Messages and saves

    var farmStates: [EntityState] {
        animals.map { id, animal in
            let kind: EntityKind = switch animal.kind {
            case .woolback: .woolback
            case .puddleHen: .puddleHen
            case .shellTortoise: .shellTortoise
            }
            let isBare = animal.kind == .woolback && animal.giftDelay > 0
            let detail = (animal.youth > 0 ? 1 : 0) | (isBare ? 2 : 0) | (animal.happyTime > 0 ? 4 : 0)
            return EntityState(id: id, kind: kind, detail: UInt16(detail), position: animal.body.position, yaw: animal.yaw)
        } + players.values.compactMap { player in
            // High numbers cannot be the same as the number of a usual object.
            player.line.map {
                EntityState(id: .max - UInt32(player.number), kind: .fishingFloat, detail: stepNumber >= $0.biteStep ? 1 : 0,
                            position: $0.position, yaw: 0)
            }
        }
    }

    var animalData: [UInt8] {
        var writer = ByteWriter()
        writer.write(UInt32(animals.count))
        for animal in animals.values {
            writer.write(animal.kind.rawValue)
            for part in 0..<3 { writer.write(animal.body.position[part]) }
            for value in [animal.youth, animal.giftDelay, animal.restTime] { writer.write(value) }
        }
        return writer.bytes
    }

    static func loadAnimals(_ store: WorldStore?, firstID: UInt32) throws -> [UInt32: Animal] {
        guard let data = try store?.detail("animals 0") else { return [:] }
        var reader = ByteReader(data), result: [UInt32: Animal] = [:]
        for index in 0..<(try reader.read(UInt32.self)) {
            guard let kind = AnimalKind(rawValue: try reader.read()) else { throw DataError.incorrect("animal") }
            var animal = Animal(kind: kind, body: PlayerBody(position: try reader.readPosition()))
            animal.youth = try reader.readDouble()
            animal.giftDelay = try reader.readDouble()
            animal.restTime = try reader.readDouble()
            result[firstID + index] = animal
        }
        return result
    }
}
