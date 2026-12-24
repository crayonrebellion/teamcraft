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
    /// The number of the look.
    var breed: UInt8 = 0
    /// The identifier and the color of the player who made the animal tame.
    var owner: String?
    var ownerColor: UInt8 = 0
    /// The number of times that a wild animal got its food.
    var trust: UInt8 = 0
    var isSitting = false
    /// The host does not save the values below.
    var joyTime = 0.0
    var attackDelay = 0.0
    var flightTime = 0.0
    var isFighting = false
    var isWalking = false
    var isHopping = false
    var health: Float = 1
    var hurtTime = 0.0
    /// The seconds that a wild animal runs away, or that a wild wolf attacks.
    var fearTime = 0.0
    /// The player who hit the animal.
    var foe: UInt16 = 0
    var ailments = Ailments()
    /// The seconds until a wolf with a lucky nose finds an item.
    var findDelay = Double.random(in: 40...90)
    /// A place that a curious wolf wants to see.
    var wish = SIMD3<Double>.zero
    /// The second look and the marks of a baby with a mixed coat.
    var mate: UInt8?
    var pattern: UInt8 = 0
    var armor: UInt8 = 0
    /// A pet without health lies on the ground until somebody feeds it honeycomb.
    var isFallen = false
    /// A villager and a cat stay near this place.
    var home: SIMD3<Double>?
    /// The seconds that a wild dragon sees a blade.
    var growlTime = 0.0
    /// The host saves these two values. Wolves, cats, and dragons use them.
    var power: WolfPower?
    var character = WolfCharacter.loyal
    /// The name from a name tag.
    var name: String?
    var leash: Leash?
    /// True after a player fed, named, or led the animal, and for the animals in a pen. The host never removes these animals.
    var isKept = false

    init(kind: AnimalKind, body: PlayerBody, yaw: Float = 0, youth: Double = 0, giftDelay: Double = 0, breed: UInt8 = 0) {
        (self.kind, self.body, self.yaw, self.youth, self.giftDelay, self.breed) = (kind, body, yaw, youth, giftDelay, breed)
        health = kind.health
        if kind.isFighter {
            // Each type of dragon has its own power.
            power = kind == .dragon ? AnimalKind.dragonPower(breed: breed) : kind.powers.randomElement()
            character = WolfCharacter.allCases.randomElement()!
        }
    }
}

private func distance(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double { ((a - b) * (a - b)).sum().squareRoot() }

extension GameHost {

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
            } else if plant.kind == .emptyHive {
                if Double.random(in: 0..<1) < 1.0 / 240 { setBlock(Block(.beeHive), at: position) }
            } else if plant.kind == .hangingApple {
                if Double.random(in: 0..<1) < 1.0 / 120 { setBlock(Block(.hangingApple), at: position) }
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
            if part.isLog || old.shape == .empty || old.shape == .plant { setBlock(Block(part.kind, state: part.kind == .hangingApple ? 1 : 0), at: place(part)) }
        }
    }

    /// Uses the item in the hand on a block. Returns true when something changes.
    func useItem(on position: BlockPosition, _ number: UInt16) -> Bool {
        guard let player = players[number], let ground = block(at: position), let item = player.heldItem?.item else { return false }
        let above = BlockPosition(x: position.x, y: position.y + 1, z: position.z)
        guard let space = block(at: above), space.isAir || space.definition.shape == .plant else { return false }
        if item.tool?.kind == .shovel, ground.kind.canBeTilled {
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
    public func addAnimal(_ kind: AnimalKind, at position: SIMD3<Double>, isYoung: Bool = false, breed: UInt8 = 0) -> UInt32 {
        let id = nextEntity
        nextEntity &+= 1
        animals[id] = Animal(kind: kind, body: PlayerBody(position: position), yaw: .random(in: -.pi ... .pi),
                             youth: isYoung ? 240 : 0, giftDelay: isYoung ? kind.gift?.delay ?? 0 : 0, breed: breed % kind.breedCount)
        return id
    }

    /// Picks a ripe apple. A small apple stays on the tree and grows again.
    func pickApple(at position: BlockPosition, _ number: UInt16) {
        guard let apple = block(at: position), apple.kind == .hangingApple, apple.state == 0 else { return }
        setBlock(Block(.hangingApple, state: 1), at: position)
        if settings.mode == .survival { give(ItemStack(.thing(.apple)), to: number) }
    }

    /// Adds animals to some new columns. Returns true when the host must save the column,
    /// because a saved column does not get animals again.
    func addFirstAnimals(to column: Column, pens: [Village.Plot]) -> Bool {
        let p = column.position
        for pen in pens {
            let random = PositionHash.value(p.x, 79, p.z, settings.seed), kind = [AnimalKind.horse, .cow, .sheep, .pig, .horse][Int(random % 5)]
            for step in 0..<3 {
                let id = addAnimal(kind, at: SIMD3(Double(pen.place.x) + Double(step) * 1.6 - 1.1, Double(pen.place.y), Double(pen.place.z) + 0.5),
                          breed: UInt8((random >> 8) % 7) + UInt8(step))
                animals[id]!.isKept = true
            }
        }
        guard PositionHash.unit(p.x, 77, p.z, settings.seed) < 0.13 else { return !pens.isEmpty }
        let number = PositionHash.value(p.x, 78, p.z, settings.seed)
        let residents = AnimalKind.residents(of: biome(x: p.x * 32 + 16, z: p.z * 32 + 16))
        // Birds live in all areas.
        let kind = number >> 20 & 3 == 0 ? .bird : residents[Int(number >> 24) % residents.count], x = 8 + Int((number >> 4) & 15), z = 8 + Int((number >> 8) & 15)
        var added = !pens.isEmpty
        for step in 0..<(2 + Int((number >> 12) & 1) + (kind == .bird ? 2 : 0)) {
            let bx = x + step * 2, y = column.surfaceHeight(x: bx, z: z)
            guard y > WorldSize.seaLevel, Self.canWalk(on: column[bx, y - 1, z].kind) else { continue }
            addAnimal(kind, at: SIMD3(Double(p.x * 32) + Double(bx) + 0.5, Double(y), Double(p.z * 32) + Double(z) + 0.5),
                      breed: UInt8(truncatingIfNeeded: number >> 14 & 7) + UInt8(step))
            added = true
        }
        return added
    }

    func stepAnimals(time: Double) {
        let blocks = HostBlocks { self.block(at: $0) }
        arrangePets()
        stepFalls()
        for id in animals.keys.sorted() {
            guard var animal = animals[id] else { continue }
            let position = animal.body.position
            if let rider = players.values.first(where: { $0.horse == id }) {
                carry(&animal, rider)
                animals[id] = animal
                continue
            }
            if let bearer = players.values.first(where: { $0.headCat == id }) {
                animal.body.place(at: bearer.pose.position + [0, 1.7, 0])
                animal.yaw = bearer.pose.yaw
                animal.input = MoveInput()
                animals[id] = animal
                continue
            }
            guard players.values.contains(where: { distance($0.pose.position, position) < 80 }) || followsOwner(animal) else { continue }
            animal.youth = max(animal.youth - time, 0)
            animal.giftDelay = max(animal.giftDelay - time, 0)
            animal.happyTime = max(animal.happyTime - time, 0)
            animal.restTime = max(animal.restTime - time, 0)
            animal.joyTime = max(animal.joyTime - time, 0)
            animal.thinkDelay -= time
            animal.hurtTime = max(animal.hurtTime - time, 0)
            animal.fearTime = max(animal.fearTime - time, 0)
            if animal.isFallen {
                // Nothing can hurt the pet while it waits for honeycomb.
                animal.input = MoveInput()
                animal.body.isFlying = false
                for _ in 0..<3 { animal.body.step(animal.input, yaw: animal.yaw, world: blocks, time: time / 3) }
                animals[id] = animal
                continue
            }
            animal.health -= animal.ailments.step(time)
            guard animal.health > 0 || animal.owner != nil else {
                dropLeash(&animal)
                animals[id] = nil
                leaveItems(animal)
                continue
            }
            if animal.fearTime == 0, animal.ailments.burn == 0 { animal.health = min(animal.health + Float(time) * 0.4, animal.kind.health) }
            animal.body.speedFactor = animal.ailments.freeze > 0 ? 0.35 : 1
            if let gift = animal.kind.gift, animal.kind.giftTool == nil, animal.youth == 0, animal.giftDelay == 0 {
                animal.giftDelay = gift.delay * .random(in: 0.8...1.4)
                addDrop(ItemStack(gift.item), at: position + [0, 0.3, 0])
            }

            let partner = animal.happyTime > 0 ? animals.first {
                $0.key != id && $0.value.kind == animal.kind && $0.value.happyTime > 0
                    && distance($0.value.body.position, position) < 12
            } : nil
            let friend = animal.kind == .villager ? nil : players.values.first { $0.heldItem?.item == animal.kind.food && distance($0.pose.position, position) < 9 }
            var isAngry = false
            if animal.kind == .dragon, animal.owner == nil, !animal.ailments.isHeld { isAngry = stepAnger(&animal, time) }
            if isAngry {
                // The dragon looks only at the player with the blade.
            } else if !animal.isFallen, !animal.ailments.isHeld, stepLeash(&animal, time) {
                // The leash pulls the animal.
            } else if animal.owner == nil, animal.fearTime > 0 || animal.ailments.isHeld {
                stepFear(&animal, time)
            } else if let partner {
                // An animal in the air comes to the ground first.
                (animal.body.isFlying, animal.isFighting) = (false, false)
                walk(&animal, to: partner.value.body.position, near: animal.kind == .dragon ? 2.8 : 0.9)
                if distance(partner.value.body.position, position) < (animal.kind == .dragon ? 3.6 : 1.6), hasSpace(for: animal) {
                    animal.happyTime = 0
                    animal.restTime = 200
                    animals[partner.key]!.happyTime = 0
                    animals[partner.key]!.restTime = 200
                    let child = addAnimal(animal.kind, at: position, isYoung: true, breed: 0)
                    let mix = AnimalCoat.child((animal.breed, animal.mate), (partner.value.breed, partner.value.mate))
                    (animals[child]!.breed, animals[child]!.mate, animals[child]!.pattern) = (mix.breed, mix.coat.mate, mix.coat.pattern)
                    if animal.kind.isFighter { animals[child]!.power = Bool.random() ? animal.power : partner.value.power }
                    animals[child]!.home = animal.home
                    animals[child]!.isKept = true
                    (animal.isKept, animals[partner.key]!.isKept) = (true, true)
                    // The child of tame parents is also tame.
                    if partner.value.owner != nil { (animals[child]!.owner, animals[child]!.ownerColor) = (animal.owner, animal.ownerColor) }
                }
            } else if animal.owner != nil, animal.leash == nil {
                stepPet(&animal, id, time)
            } else if let friend {
                animal.body.isFlying = false
                walk(&animal, to: friend.pose.position, near: animal.kind == .dragon ? 4 : 2)
            } else if animal.kind == .villager, let guest = players.values.first(where: { distance($0.pose.position, position) < 4 }) {
                // A villager stops and looks at a guest.
                walk(&animal, to: guest.pose.position, near: 5)
            } else if let home = animal.home, distance(home, position) > (animal.kind == .cat ? 16 : 9) {
                walk(&animal, to: home, near: 2)
            } else if animal.thinkDelay <= 0 {
                animal.thinkDelay = .random(in: 2...6)
                animal.yaw = .random(in: -.pi ... .pi)
                animal.input.forward = Int.random(in: 0..<3) == 0 ? 0.22 : 0
                animal.input.sprint = false
            }
            if animal.kind == .bird || animal.kind == .dragon, animal.owner == nil, animal.leash == nil, friend == nil, !isAngry { stepBird(&animal, time) }
            if !animal.body.isFlying { animal.input.jump = animal.body.isInWater || animal.isHopping || (animal.leash != nil && animal.input.jump) }
            for _ in 0..<3 { animal.body.step(animal.input, yaw: animal.yaw, world: blocks, time: time / 3) }
            animals[id] = animal
        }
        sendNamesAndLeads()
    }

    /// Too many animals of one kind near one place do not get more babies.
    private func hasSpace(for animal: Animal) -> Bool {
        animals.values.count { $0.kind == animal.kind && distance($0.body.position, animal.body.position) < 48 } < 40
    }

    private func walk(_ animal: inout Animal, to goal: SIMD3<Double>, near: Double) {
        let offset = goal - animal.body.position
        animal.yaw = Float(atan2(offset.x, -offset.z))
        animal.input.forward = distance(goal, animal.body.position) > near ? 0.36 : 0
        animal.input.sprint = false
        animal.thinkDelay = 1
    }

    /// Feeds or shears an animal.
    func touch(_ id: UInt32, _ number: UInt16) {
        guard let player = players[number], player.vitals.isAlive, var animal = animals[id],
              animal.kind != .villager, distance(player.pose.position, animal.body.position) < animal.kind.reach else { return }
        let item = player.heldItem?.item, isWild = animal.kind.canBeTame && animal.owner == nil
        if animal.isFallen {
            guard item == .thing(.honeycomb) else { return tell(number, "The \(animal.kind.word) has no health. Feed it honeycomb.") }
            animal.isFallen = false
            animal.health = animal.kind.health * 0.7
            animal.joyTime = 4
            animals[id] = animal
            _ = players[number]!.satchel.take(1, from: player.selectedSlot)
            sendSatchel(number)
            return tell(number, "The \(animal.kind.word) is healthy again.")
        }
        if item == .thing(.nameTag), let stack = player.heldItem { return putNameTag(id, stack, number) }
        if touchLeash(id, player) { return }
        if wearArmor(&animal, player) {
            animals[id] = animal
            return sendSatchel(number)
        }
        // Food heals a tame animal first.
        if animal.owner != nil, item != nil, item == animal.kind.food || item == animal.kind.breedingFood, animal.health < animal.kind.health * 0.9 {
            animal.health = min(animal.health + animal.kind.health * 0.4, animal.kind.health)
            animal.joyTime = 2
            animals[id] = animal
            _ = players[number]!.satchel.take(1, from: player.selectedSlot)
            return sendSatchel(number)
        }
        // An animal that is not hungry does not take the food. Then the touch has its usual result.
        if item != nil, item == (isWild ? animal.kind.food : animal.kind.breedingFood), isWild || animal.youth > 0 || (animal.happyTime == 0 && animal.restTime == 0) {
            animal.isKept = true
            if isWild { tame(&animal, player) }
            else if animal.youth > 0 { animal.youth = max(animal.youth - 40, 0) }
            else { animal.happyTime = 30 }
            _ = players[number]!.satchel.take(1, from: player.selectedSlot)
        } else if let gift = animal.kind.gift, item != nil, item == animal.kind.giftTool {
            guard animal.youth == 0, animal.giftDelay == 0 else { return }
            animal.giftDelay = gift.delay
            if item == .thing(.shears) { _ = players[number]!.satchel.useTool(at: player.selectedSlot) }
            else { _ = players[number]!.satchel.take(1, from: player.selectedSlot) }
            if settings.mode == .survival { give(ItemStack(gift.item, item == .thing(.shears) ? .random(in: 1...3) : 1), to: number) }
        } else if !isWild, animal.owner != nil, item != nil, item == animal.kind.breedingFood, item != animal.kind.food {
            return tell(number, "The \(animal.kind.word) is not hungry now. Wait a few minutes.")
        } else if !animal.kind.canCarry, animal.owner != nil {
            return changeStay(id, number)
        } else if animal.kind.canCarry, animal.owner != nil {
            return animal.youth == 0 ? mount(id, number) : tell(number, "This \(animal.kind.word) is too young.")
        } else {
            if animal.kind == .wolf { tell(number, "This wolf is wild. Give it a bone.") }
            if animal.kind == .bird { tell(number, "This bird is wild. Give it grain seeds.") }
            if animal.kind == .horse { tell(number, "This horse is wild. Give it an apple.") }
            if animal.kind == .cat || animal.kind == .dragon { tell(number, "This \(animal.kind.word) is wild. Give it a fish.") }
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
        // The players sleep until the next morning.
        if settings.timeOfDay > 0.5 { settings.day += 1 }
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
            case .sheep: .sheep
            case .cow: .cow
            case .pig: .pig
            case .bird: .bird
            case .horse: .horse
            case .wolf: .wolf
            case .cat: .cat
            case .dragon: .dragon
            case .villager: .villager
            }
            let look = AnimalLook(isYoung: animal.youth > 0, isBare: animal.kind.giftTool == .thing(.shears) && animal.giftDelay > 0,
                                  isHappy: animal.happyTime > 0 || animal.joyTime > 0, isTame: animal.owner != nil, isSitting: animal.isSitting,
                                  isFighting: animal.isFighting, isFlying: animal.body.isFlying, isHurt: animal.hurtTime > 0, breed: animal.breed, ownerColor: animal.ownerColor & 7, isFallen: animal.isFallen)
            let coat = AnimalCoat(mate: animal.mate, pattern: animal.pattern, armor: animal.armor, isGrowling: animal.growlTime > 0 && !animal.isFighting)
            return EntityState(id: id, kind: kind, detail: look.detail, position: animal.body.position, yaw: animal.yaw,
                               condition: Condition(health: animal.health / animal.kind.health, isBurning: animal.ailments.burn > 0,
                                                    isFrozen: animal.ailments.freeze > 0, isStunned: animal.ailments.stun > 0, isRooted: animal.ailments.root > 0, power: animal.power,
                                                    character: animal.character).value, coat: coat.value)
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
            for value in [animal.breed, animal.ownerColor, animal.trust] { writer.write(value) }
            writer.write(animal.isSitting)
            writer.write(animal.owner ?? "")
            writer.write(animal.power?.rawValue ?? 0)
            writer.write(animal.character.rawValue)
            writer.write(animal.mate ?? 255)
            writer.write(animal.pattern)
            writer.write(animal.armor)
            writer.write(animal.isFallen)
            writer.write(Double(animal.health))
            writer.write(animal.home != nil)
            if let home = animal.home { for part in 0..<3 { writer.write(home[part]) } }
            writer.write(animal.isKept)
            writer.write(animal.name ?? "")
            switch animal.leash {
            case nil: writer.write(UInt8(0))
            case .player: writer.write(UInt8(1))
            case .fence(let place):
                writer.write(UInt8(2))
                writer.write(place)
            }
        }
        return writer.bytes
    }

    /// The second result has the places of the leashes that players held at the end of the last game.
    static func loadAnimals(_ store: WorldStore?, firstID: UInt32) throws -> ([UInt32: Animal], [SIMD3<Double>]) {
        // Older versions saved fewer values. Their data has a different name.
        let last = try store?.detail("animals 4"), latest = try last ?? store?.detail("animals 3"), newest = try latest ?? store?.detail("animals 2"), new = try newest ?? store?.detail("animals 1")
        guard let data = try new ?? store?.detail("animals 0") else { return ([:], []) }
        var reader = ByteReader(data), result: [UInt32: Animal] = [:], leashes: [SIMD3<Double>] = []
        for index in 0..<(try reader.read(UInt32.self)) {
            guard let kind = AnimalKind(rawValue: try reader.read()) else { throw DataError.incorrect("animal") }
            var animal = Animal(kind: kind, body: PlayerBody(position: try reader.readPosition()))
            animal.youth = try reader.readDouble()
            animal.giftDelay = try reader.readDouble()
            animal.restTime = try reader.readDouble()
            if new != nil {
                animal.breed = try reader.read(UInt8.self) % kind.breedCount
                animal.ownerColor = try reader.read()
                animal.trust = try reader.read()
                animal.isSitting = try reader.readBool()
                let owner = try reader.readString(limit: 64)
                animal.owner = owner.isEmpty ? nil : owner
                if newest != nil {
                    animal.power = WolfPower(rawValue: try reader.read())
                    animal.character = WolfCharacter(rawValue: try reader.read()) ?? .loyal
                }
                if latest != nil {
                    let mate = try reader.read(UInt8.self)
                    animal.mate = mate == 255 ? nil : mate % kind.breedCount
                    animal.pattern = try reader.read(UInt8.self) & 7
                    animal.armor = min(try reader.read(UInt8.self), 3)
                    animal.isFallen = try reader.readBool()
                    animal.health = min(max(Float(try reader.readDouble()), 0), kind.health)
                    // Only a pet can be in the world without health.
                    if animal.health <= 0, animal.owner == nil { animal.health = 1 }
                    if try reader.readBool() { animal.home = try reader.readPosition() }
                }
                // The host keeps all animals of an older version.
                animal.isKept = true
                if last != nil {
                    animal.isKept = try reader.readBool()
                    animal.name = ItemStack.nameTag(try reader.readString(limit: 256))?.label
                    switch try reader.read(UInt8.self) {
                    case 0: break
                    case 1: leashes.append(animal.body.position)
                    default: animal.leash = .fence(try reader.readBlockPosition())
                    }
                }
            }
            result[firstID + index] = animal
        }
        return (result, leashes)
    }
}
