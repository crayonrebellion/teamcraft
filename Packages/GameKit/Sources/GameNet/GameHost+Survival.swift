import Foundation
import GameCore

/// Items that are on the ground.
struct Drop {
    var stack: ItemStack
    var position: SIMD3<Double>
    /// The speed to the bottom. A negative value goes up.
    var speed = 0.0
    var age = 0.0
    /// The horizontal movement after a throw.
    var flow = SIMD3<Double>.zero
}

extension GameHost.Player {
    private static let dataVersion: UInt8 = 4

    var saveData: [UInt8] {
        var writer = ByteWriter()
        writer.write(Self.dataVersion)
        writer.write(pose)
        satchel.write(to: &writer)
        vitals.write(to: &writer)
        writer.write(home != nil)
        if let home { writer.write(home) }
        writer.write(UInt32(glimmer))
        writer.write(lastWell != nil)
        if let lastWell { writer.write(lastWell) }
        armor.write(to: &writer)
        return writer.bytes
    }

    mutating func load(_ data: [UInt8]) throws {
        var reader = ByteReader(data)
        let version = try reader.read(UInt8.self)
        guard version >= 1, version <= Self.dataVersion else { throw DataError.incorrect("player version") }
        pose = try reader.readPose()
        satchel = try Satchel(from: &reader, count: Satchel.playerCount)
        vitals = try Vitals(from: &reader)
        if version >= 2, try reader.readBool() { home = try reader.readBlockPosition() }
        guard version >= 3 else { return }
        glimmer = min(Int(try reader.read(UInt32.self)), Glimmer.largest)
        if try reader.readBool() { lastWell = try reader.readBlockPosition() }
        if version >= 4 { armor = try Satchel(from: &reader, count: Satchel.armorCount) }
    }
}

/// Lets the shared rules read the blocks of the host.
struct HostBlocks: BlockSource {
    let read: (BlockPosition) -> Block?
    func block(x: Int32, y: Int32, z: Int32) -> Block? { read(.init(x: x, y: y, z: z)) }
}

extension GameHost {
    private static let dropLifetime = 600.0
    private static let pickupAge = 0.7
    private static let pickupReach = 1.15

    // MARK: Host actions

    /// Gives items to a player. Items without a place go on the ground.
    public func give(_ stack: ItemStack, to number: UInt16) {
        guard var player = players[number] else { return }
        let left = player.satchel.add(stack)
        players[number] = player
        sendSatchel(number)
        if let left { addDrop(left, at: player.pose.position + [0, 0.5, 0]) }
    }

    /// Changes one block. Returns false when the area is not in memory.
    @discardableResult
    public func edit(_ block: Block, at position: BlockPosition) -> Bool {
        guard self.block(at: position) != nil else { return false }
        setBlock(block, at: position)
        return true
    }

    /// Zero is midnight, and 0.5 is noon.
    public func setTime(_ time: Double) {
        settings.timeOfDay = min(max(time, 0), 0.9999)
        sendAll(.time(Float(settings.timeOfDay)))
    }

    public func setPeaceful(_ isPeaceful: Bool) { settings.isPeaceful = isPeaceful }
    public func setKeepsItems(_ keepsItems: Bool) { settings.keepsItems = keepsItems }

    // MARK: Dig

    /// The host permits a small difference, because messages do not always need the same time.
    func canDig(_ kind: BlockKind, at position: BlockPosition, _ player: Player) -> Bool {
        guard let time = Mining.time(for: kind, with: player.heldItem?.tool) else { return false }
        if time < 0.15 { return true }
        guard let digging = player.digging, digging.position == position else { return false }
        let passed = Float(stepNumber - digging.step) / Float(Self.stepsPerSecond)
        return passed >= time * 0.85 - 0.12
    }

    func collect(_ broken: Block, from position: BlockPosition, _ number: UInt16) {
        let kind = broken.kind
        players[number]?.digging = nil
        if kind == .chest { emptyChest(at: position, broken) }
        guard settings.mode == .survival, let player = players[number] else { return }
        let tool = player.heldItem?.tool, isOre = Glimmer.points(for: kind, state: 0) > 0
        for var stack in Mining.drops(from: broken, with: tool, random: .random(in: 0..<1)) {
            if isOre, tool?.rune == .bounty, Float.random(in: 0..<1) < Float(tool!.runeLevel) * 0.3 { stack.count += 1 }
            // The player walks to the item to get it.
            addDrop(stack, at: position)
            if isOre || broken.kind == .grainCrop { addGlimmer(Glimmer.points(for: kind, state: broken.state), to: number) }
        }
        if kind == .gloomNest { addGlimmer(Glimmer.points(for: kind, state: 0), to: number) }
        if tool != nil, BlockDefinition.of(kind).hardness > 0.2 {
            _ = players[number]!.satchel.useTool(at: player.selectedSlot)
        }
        sendSatchel(number)
    }

    // MARK: Items

    func sendSatchel(_ number: UInt16) {
        guard let player = players[number] else { return }
        send(.satchel(player.satchel), to: player)
    }

    func make(_ recipe: UInt16, _ number: UInt16) {
        guard var player = players[number], player.vitals.isAlive, Int(recipe) < Recipe.all.count else { return }
        let recipe = Recipe.all[Int(recipe)]
        let blocks = HostBlocks { self.block(at: $0) }
        guard blocks.stations(near: player.pose.position).contains(recipe.station), player.satchel.make(recipe) else { return }
        players[number] = player
        sendSatchel(number)
    }

    func eat(_ number: UInt16) {
        if players[number]?.vitals.isAlive == true, drink(number) || wearHeldArmor(number) { return }
        guard var player = players[number], player.vitals.isAlive, let food = player.heldItem?.item.food,
              player.vitals.eat(food) else { return }
        _ = player.satchel.take(1, from: player.selectedSlot)
        players[number] = player
        sendSatchel(number)
    }

    func dropItem(_ slot: Int, _ count: UInt16, _ number: UInt16) {
        guard var player = players[number], player.vitals.isAlive,
              let stack = player.satchel.take(count, from: slot) else { return }
        players[number] = player
        sendSatchel(number)
        // The item starts at the eyes, and it goes in the direction of the view.
        let view = player.viewDirection
        addDrop(stack, at: player.pose.position + [0, 1.3, 0] + view * [0.4, 0, 0.4], flow: view * [11, 0, 11], speed: -(3.5 + view.y * 7))
    }

    func moveItem(_ from: ItemPlace, _ to: ItemPlace, _ count: UInt16, _ number: UInt16) {
        guard var player = players[number], player.vitals.isAlive else { return }
        let a = Int(from.slot), b = Int(to.slot)
        if from.armorPart != nil || to.armorPart != nil {
            return moveArmor(from, to, number)
        }
        if !from.isInChest, !to.isInChest {
            player.satchel.move(a, to: b, count: count)
        } else {
            guard let position = player.openChest, isChestAvailable(position, player), var chest = chests[position] else {
                return closeChest(number)
            }
            switch (from.isInChest, to.isInChest) {
            case (true, true): chest.move(a, to: b, count: count)
            case (true, false): Satchel.move(from: &chest, a, to: &player.satchel, b, count: count)
            default: Satchel.move(from: &player.satchel, a, to: &chest, b, count: count)
            }
            chests[position] = chest
            changedChests.insert(position)
            for viewer in players.values where viewer.openChest == position { send(.chest(position, chest), to: viewer) }
        }
        players[number] = player
        sendSatchel(number)
    }

    // MARK: Chests

    private static func chestKey(_ p: BlockPosition) -> String { "chest 0 \(p.x) \(p.y) \(p.z)" }

    private func isChestAvailable(_ position: BlockPosition, _ player: Player) -> Bool {
        block(at: position)?.kind == .chest && canReach(position, player)
    }

    /// Returns nil when the save file has a problem. An empty chest must not replace the saved items.
    private func chest(at position: BlockPosition) -> Satchel? {
        if let known = chests[position] { return known }
        do {
            var chest = Satchel(count: Satchel.chestCount)
            if let data = try store?.detail(Self.chestKey(position)) {
                var reader = ByteReader(data)
                chest = try Satchel(from: &reader, count: Satchel.chestCount)
            }
            if let block = block(at: position), Treasure.isNew(block) {
                for stack in Treasure.items(at: position, state: block.state, seed: settings.seed) { _ = chest.add(stack) }
                changedChests.insert(position)
                setBlock(Block(.chest), at: position)
            }
            chests[position] = chest
            return chest
        } catch {
            saveProblem = "A chest is damaged. \(error)"
            return nil
        }
    }

    func openChest(_ position: BlockPosition, _ number: UInt16) {
        guard let player = players[number], player.vitals.isAlive, isChestAvailable(position, player), canBuild(at: position, player),
              let chest = chest(at: position) else { return }
        players[number]!.openChest = position
        send(.chest(position, chest), to: player)
    }

    private func closeChest(_ number: UInt16) {
        guard let player = players[number] else { return }
        players[number]!.openChest = nil
        send(.chestClosed, to: player)
    }

    func emptyChest(at position: BlockPosition, _ broken: Block) {
        if Treasure.isNew(broken) { return Treasure.items(at: position, state: broken.state, seed: settings.seed).forEach { addDrop($0, at: position) } }
        for player in players.values where player.openChest == position { closeChest(player.number) }
        guard var chest = chest(at: position) else { return }
        for stack in chest.removeAll() { addDrop(stack, at: position) }
        chests[position] = nil
        changedChests.insert(position)
    }

    // MARK: Drops

    func addDrop(_ stack: ItemStack, at position: BlockPosition) {
        addDrop(stack, at: SIMD3(Double(position.x) + .random(in: 0.3...0.7), Double(position.y) + 0.3,
                                 Double(position.z) + .random(in: 0.3...0.7)))
    }

    func addDrop(_ stack: ItemStack, at position: SIMD3<Double>, flow: SIMD3<Double> = .zero, speed: Double = 0) {
        drops[nextEntity] = Drop(stack: stack, position: position, speed: speed, flow: flow)
        nextEntity &+= 1
        areDropsChanged = true
    }

    private func stepDrops(time: Double) {
        for (id, var drop) in drops {
            drop.age += time
            let below = BlockPosition(x: Int32(drop.position.x.rounded(.down)), y: Int32((drop.position.y - 0.05).rounded(.down)),
                                      z: Int32(drop.position.z.rounded(.down)))
            // An object waits when its area is not in memory.
            guard let ground = block(at: below) else { continue }
            if drop.age > Self.dropLifetime || drop.position.y < 1 {
                drops[id] = nil
                areDropsChanged = true
                continue
            }
            let top = Double(below.y) + ground.top
            if drop.flow != .zero {
                let next = drop.position + drop.flow * time
                let wall = block(at: BlockPosition(x: Int32(next.x.rounded(.down)), y: Int32((next.y + 0.1).rounded(.down)), z: Int32(next.z.rounded(.down))))
                if wall?.definition.isSolid == false { drop.position = next } else { drop.flow = .zero }
            }
            if drop.speed >= 0, ground.definition.isSolid, drop.position.y - 0.051 <= top {
                drop.speed = 0
                drop.flow = .zero
                drop.position.y = max(drop.position.y, top)
            } else {
                drop.speed = min(drop.speed + 20 * time, 15)
                let next = drop.position.y - min(max(drop.speed * time, -0.9), 0.9)
                let above = BlockPosition(x: below.x, y: Int32((next + 0.2).rounded(.down)), z: below.z)
                // A ceiling stops an item that goes up.
                if drop.speed < 0, block(at: above)?.definition.isSolid != false { drop.speed = 0 } else { drop.position.y = next }
            }
            if drop.age > Self.pickupAge {
                for number in players.keys.sorted() where drop.stack.count > 0 {
                    let player = players[number]!, offset = player.pose.position + [0, 0.6, 0] - drop.position
                    // The player must walk to the item. An item that is only near the player stays on the ground.
                    guard player.vitals.isAlive, offset.x * offset.x + offset.z * offset.z < Self.pickupReach * Self.pickupReach, abs(offset.y) < 1.9 else { continue }
                    let left = players[number]!.satchel.add(drop.stack)
                    guard left != drop.stack else { continue }
                    drop.stack.count = left?.count ?? 0
                    areDropsChanged = true
                    sendSatchel(number)
                }
            }
            drops[id] = drop.stack.count > 0 ? drop : nil
        }
    }

    func sendEntities() {
        let all = drops.map { id, drop in
            EntityState(id: id, kind: .drop, detail: drop.stack.item.rawValue, position: drop.position, yaw: 0)
        } + creatureStates + farmStates
        for player in players.values {
            let near = all.filter {
                let offset = $0.position - player.pose.position
                return (offset * offset).sum() < 72 * 72
            }
            if near.isEmpty && !player.hadEntities { continue }
            players[player.number]!.hadEntities = !near.isEmpty
            send(.entities(Array(near.prefix(500))), to: player)
        }
    }

    // MARK: Health

    private func isWater(at position: SIMD3<Double>) -> Bool {
        block(at: BlockPosition(x: Int32(position.x.rounded(.down)), y: Int32(position.y.rounded(.down)),
                                z: Int32(position.z.rounded(.down))))?.definition.shape == .fluid
    }

    private func isOnLadder(_ player: Player) -> Bool {
        let p = player.pose.position
        return block(at: BlockPosition(x: Int32(p.x.rounded(.down)), y: Int32((p.y + 0.5).rounded(.down)), z: Int32(p.z.rounded(.down))))?.kind == .ladder
    }

    /// Calculates the damage when a player touches the ground.
    func checkFall(_ number: UInt16) {
        guard let player = players[number] else { return }
        let height = player.pose.position.y
        if player.pose.isOnGround || player.pose.isFlying || isWater(at: player.pose.position + [0, 0.4, 0]) || isOnLadder(player) {
            players[number]!.highestPoint = height
            let isSoft = player.hasSoftFall
            endSoftFall(number)
            if player.pose.isOnGround, !isSoft, !isWater(at: player.pose.position + [0, 0.4, 0]) {
                hurt(number, Vitals.fallDamage(distance: (player.highestPoint - height) * (Underglow.contains(player.pose.position.x) ? 0.3 : 1)
                    - (player.effects[.leap] != nil ? 3 : 0) - (player.horse != nil ? 3 : 0)), "You fell from a high place.")
            }
        } else {
            players[number]!.highestPoint = max(player.highestPoint, height)
        }
    }

    func hurt(_ number: UInt16, _ amount: Float, _ reason: String) {
        guard amount > 0, settings.mode == .survival, players[number]?.vitals.isAlive == true else { return }
        let part: Float = (players[number]!.effects[.shell] != nil ? 0.5 : 1) * (hasShield(number) ? 0.5 : 1) * (1 - players[number]!.armor.protection)
        useArmor(number)
        players[number]!.vitals.damage(amount * part)
        if !players[number]!.vitals.isAlive { faint(number, reason) }
    }

    private func faint(_ number: UInt16, _ reason: String) {
        letGo(number)
        putDownCat(number)
        dropLeashes(of: number)
        guard var player = players[number] else { return }
        player.openChest = nil
        player.digging = nil
        player.effects = [:]
        if !settings.keepsItems {
            player.glimmer /= 2
            send(.glimmer(UInt32(player.glimmer)), to: player)
            for stack in player.satchel.removeAll() + player.armor.removeAll() {
                addDrop(stack, at: player.pose.position + [.random(in: -0.6...0.6), 0.5, .random(in: -0.6...0.6)])
            }
        }
        players[number] = player
        sendSatchel(number)
        sendArmor(number)
        sendEffects(number)
        send(.fainted(reason), to: player)
        sendAll(.chat(player: 0, "\(player.name) needs a rest."))
    }

    func wakeUp(_ number: UInt16) {
        guard var player = players[number], !player.vitals.isAlive else { return }
        player.vitals = Vitals()
        // The player goes to the spawn point when somebody took the bedroll away.
        if let home = player.home, let block = block(at: home), block.kind != .bedroll { player.home = nil }
        let place = player.home ?? spawn
        player.pose = PlayerPose(position: SIMD3(Double(place.x) + 0.5, Double(place.y) + 0.1, Double(place.z) + 0.5))
        player.highestPoint = player.pose.position.y
        players[number] = player
        send(.placePlayer(player.pose), to: player)
    }

    func stepSurvival(time: Double) {
        stepDrops(time: time)
        for number in players.keys.sorted() {
            guard var player = players[number] else { continue }
            if settings.mode == .survival, player.vitals.isAlive {
                let isUnderwater = isWater(at: player.pose.position + [0, PlayerBody.eyeHeight, 0])
                player.vitals.step(time: Float(time), isRunning: player.pose.isRunning, isUnderwater: isUnderwater,
                                   canBreathe: player.effects[.tide] != nil)
                stepEffects(&player, Float(time))
                players[number] = player
                if !player.vitals.isAlive { faint(number, "You had no more air.") }
            }
            guard let player = players[number] else { continue }
            let halves = SIMD3(Int((player.vitals.health * 2).rounded(.up)), Int((player.vitals.energy * 2).rounded(.up)),
                               Int((player.vitals.air * 2).rounded(.up)))
            if halves != player.sentVitals {
                players[number]!.sentVitals = halves
                send(.vitals(player.vitals), to: player)
            }
            if let position = player.openChest, !isChestAvailable(position, player) { closeChest(number) }
        }
    }

    // MARK: Saves

    func saveItems() {
        guard let store else { return }
        do {
            for position in changedChests {
                var data: [UInt8]?
                if let chest = chests[position] {
                    var writer = ByteWriter()
                    chest.write(to: &writer)
                    data = writer.bytes
                }
                try store.saveDetail(Self.chestKey(position), data: data)
            }
            changedChests = []
            let open = Set(players.values.compactMap(\.openChest))
            chests = chests.filter { open.contains($0.key) }
            try store.saveDetail("animals 4", data: animalData)
            try store.saveDetail("settled 0", data: settledData)
            for old in 0...3 { try store.saveDetail("animals \(old)", data: nil) }
            guard areDropsChanged else { return }
            var writer = ByteWriter()
            writer.write(UInt32(drops.count))
            for drop in drops.values {
                writer.write(drop.position.x)
                writer.write(drop.position.y)
                writer.write(drop.position.z)
                writer.write(drop.age)
                var one = Satchel(count: 1)
                _ = one.add(drop.stack)
                one.write(to: &writer)
            }
            try store.saveDetail("drops 0", data: writer.bytes)
            areDropsChanged = false
        } catch {
            saveProblem = "\(error)"
        }
    }

    static func loadDrops(_ store: WorldStore?) throws -> [UInt32: Drop] {
        guard let data = try store?.detail("drops 0") else { return [:] }
        var reader = ByteReader(data), result: [UInt32: Drop] = [:]
        for id in 0..<(try reader.read(UInt32.self)) {
            let position = try reader.readPosition(), age = try reader.readDouble()
            if let stack = try Satchel(from: &reader, count: 1).slots[0] {
                result[id] = Drop(stack: stack, position: position, age: age)
            }
        }
        return result
    }
}
