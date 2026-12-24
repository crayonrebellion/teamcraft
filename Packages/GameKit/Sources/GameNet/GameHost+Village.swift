import Foundation
import GameCore

private func distance(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double { ((a - b) * (a - b)).sum().squareRoot() }

/// The people of the villages, the armor, the bee hives, and the cat on the head.
extension GameHost {
    // MARK: Villagers

    /// Puts the villagers and the cats in the world one time.
    func addPeople(_ residents: [Village.Resident], to column: Column) {
        guard !residents.isEmpty, settled.insert(column.position).inserted else { return }
        for resident in residents {
            let y = column.surfaceHeight(x: Int(resident.x & 31), z: Int(resident.z & 31))
            let place = SIMD3(Double(resident.x) + 0.5, Double(y) + 0.01, Double(resident.z) + 0.5)
            let id = addAnimal(resident.kind, at: place, breed: resident.breed)
            animals[id]!.home = place
        }
    }

    var settledData: [UInt8] {
        var writer = ByteWriter()
        writer.write(UInt32(settled.count))
        for position in settled { writer.write(BlockPosition(x: position.x, y: 0, z: position.z)) }
        return writer.bytes
    }

    static func loadSettled(_ store: WorldStore?) throws -> Set<ColumnPosition> {
        guard let data = try store?.detail("settled 0") else { return [] }
        var reader = ByteReader(data), result: Set<ColumnPosition> = []
        for _ in 0..<(try reader.read(UInt32.self)) {
            let position = try reader.readBlockPosition()
            result.insert(ColumnPosition(x: position.x, z: position.z))
        }
        return result
    }

    /// The present offers of a villager. The place of the home gives each villager its own offers.
    public func offers(of id: UInt32) -> [Trade] {
        guard let villager = animals[id], villager.kind == .villager, let job = Job(rawValue: villager.breed) else { return [] }
        let person = villager.home.map { PositionHash.value(Int32($0.x.rounded(.down)), 511, Int32($0.z.rounded(.down)), settings.seed) } ?? id
        return Trade.offers(of: job, person: person, day: settings.day)
    }

    func sendOffers(_ id: UInt32, _ number: UInt16) {
        guard let player = players[number], let villager = animals[id], distance(villager.body.position, player.pose.position) < 8 else { return }
        send(.offers(villager: id, offers(of: id).map(\.id)), to: player)
    }

    func trade(_ id: UInt32, _ offer: UInt8, _ number: UInt16) {
        guard var player = players[number], player.vitals.isAlive, let villager = animals[id], villager.kind == .villager,
              distance(villager.body.position, player.pose.position) < 6.5, Int(offer) < Trade.all.count else { return }
        let trade = Trade.all[Int(offer)]
        guard offers(of: id).contains(trade) else {
            // The offers can change while the player looks at them.
            sendOffers(id, number)
            return tell(number, "The villager has new offers now.")
        }
        guard player.satchel.make(trade.recipe) else { return tell(number, "You do not have the items or the space for this trade.") }
        players[number] = player
        animals[id]!.joyTime = 2
        sendSatchel(number)
    }

    // MARK: Bee hives

    /// Takes the honeycomb. The hive stays in the tree, and the bees make more.
    func harvestHive(at position: BlockPosition, _ number: UInt16) {
        setBlock(Block(.emptyHive), at: position)
        if settings.mode == .survival { addDrop(ItemStack(.thing(.honeycomb), .random(in: 2...3)), at: position + [0, -1, 0]) }
    }

    // MARK: Armor

    func sendArmor(_ number: UInt16) {
        if let player = players[number] { send(.armor(player.armor), to: player) }
    }

    /// Each hit uses each part of the armor one time.
    func useArmor(_ number: UInt16) {
        guard let armor = players[number]?.armor, armor.protection > 0 else { return }
        for slot in 0..<Satchel.armorCount {
            guard let stack = armor.slots[slot], players[number]!.armor.useArmor(at: slot) else { continue }
            tell(number, "Your \(stack.item.name) broke.")
        }
        sendArmor(number)
    }

    /// Moves a part of the armor between its place and the satchel.
    func moveArmor(_ from: ItemPlace, _ to: ItemPlace, _ number: UInt16) {
        guard var player = players[number], !from.isInChest, !to.isInChest else { return }
        if let part = to.armorPart, from.armorPart == nil {
            let slot = Int(from.slot)
            guard player.satchel.slots.indices.contains(slot), let stack = player.satchel.slots[slot], stack.item.armor?.part == part else { return }
            _ = player.satchel.exchange(player.armor.exchange(stack, at: part.rawValue), at: slot)
        } else if let part = from.armorPart, to.armorPart == nil {
            let slot = Int(to.slot)
            guard player.satchel.slots.indices.contains(slot), let stack = player.armor.slots[part.rawValue] else { return }
            // A different item in that place must be able to go to the place of the armor.
            let present = player.satchel.slots[slot]
            guard present == nil || present?.item.armor?.part == part else { return }
            _ = player.armor.exchange(player.satchel.exchange(stack, at: slot), at: part.rawValue)
        }
        players[number] = player
        sendSatchel(number)
        sendArmor(number)
    }

    /// Puts on the armor from the hand. Returns false when the item is not armor.
    func wearHeldArmor(_ number: UInt16) -> Bool {
        guard let player = players[number], let part = player.satchel.slots[player.selectedSlot]?.item.armor?.part else { return false }
        moveArmor(ItemPlace(slot: player.selectedSlot), .armor(part), number)
        return true
    }

    /// Puts armor on a pet, or takes it off with shears. Returns false when the touch has a different meaning.
    func wearArmor(_ animal: inout Animal, _ player: Player) -> Bool {
        guard animal.owner == player.profile.id, let item = player.heldItem?.item else { return false }
        let old = PetArmor.item(level: animal.armor), word = animal.kind.word
        if let level = item.petArmor {
            guard animal.kind.canWearArmor else {
                tell(player.number, "This \(word) is too small for armor.")
                return true
            }
            guard level != animal.armor else { return true }
            _ = players[player.number]!.satchel.take(1, from: player.selectedSlot)
            animal.armor = level
            tell(player.number, "The \(word) is stronger now.")
        } else if item == .thing(.shears), animal.armor > 0 {
            animal.armor = 0
        } else {
            return false
        }
        if let old, settings.mode == .survival { addDrop(ItemStack(old), at: animal.body.position + [0, 0.6, 0]) }
        return true
    }

    // MARK: The cat on the head

    var headsMessage: HostMessage { .heads(players.compactMapValues(\.headCat)) }

    func putOnHead(_ id: UInt32, _ number: UInt16) {
        guard let player = players[number], let cat = animals[id], cat.kind == .cat else { return }
        guard cat.owner == player.profile.id else { return tell(number, "This cat is the friend of a different player.") }
        guard player.headCat == nil else { return tell(number, "You have a cat on your head.") }
        guard !cat.isFallen else { return tell(number, "The cat has no health. Feed it honeycomb.") }
        guard cat.leash == nil else { return tell(number, "Take the leash off first.") }
        players[number]!.headCat = id
        animals[id]!.isSitting = false
        sendAll(headsMessage)
    }

    func putDownCat(_ number: UInt16) {
        guard let player = players[number], let id = player.headCat else { return }
        players[number]!.headCat = nil
        animals[id]?.body.place(at: placeForPet(near: player.pose.position) ?? player.pose.position)
        sendAll(headsMessage)
    }
}
