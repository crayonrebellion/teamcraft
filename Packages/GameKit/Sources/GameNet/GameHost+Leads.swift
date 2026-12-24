import Foundation
import GameCore

private func distance(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double { ((a - b) * (a - b)).sum().squareRoot() }

private func center(_ p: BlockPosition) -> SIMD3<Double> { SIMD3(Double(p.x) + 0.5, Double(p.y), Double(p.z) + 0.5) }

/// The other end of the leash of an animal.
enum Leash: Equatable {
    case player(UInt16)
    case fence(BlockPosition)
}

/// Name tags and leashes.
extension GameHost {
    /// An animal walks when the leash is longer than the first value. The leash pulls after the second value, and it breaks after the third.
    private static let freeLength = 3.2, pullLength = 6.0, breakLength = 14.0

    // MARK: Name tags

    /// Writes a name on a tag. The player must be near a workbench.
    func writeName(_ slot: Int, _ text: String, _ number: UInt16) {
        guard let player = players[number], player.vitals.isAlive,
              HostBlocks(read: { self.block(at: $0) }).stations(near: player.pose.position).contains(.workbench) else { return }
        guard ItemStack.nameTag(text) != nil else { return tell(number, "Write a name with one or more letters.") }
        guard players[number]!.satchel.writeName(slot: slot, text) else { return tell(number, "Your satchel has no place for the new tag.") }
        sendSatchel(number)
    }

    /// Gives a pet the name from the tag in the hand.
    func putNameTag(_ id: UInt32, _ stack: ItemStack, _ number: UInt16) {
        guard let label = stack.label else { return tell(number, "This name tag is empty. Write a name on it at a workbench.") }
        if name(id, label, number) {
            _ = players[number]!.satchel.take(1, from: players[number]!.selectedSlot)
            sendSatchel(number)
        }
    }

    /// In a creative world, the player writes the name directly on the pet.
    func namePet(_ id: UInt32, _ text: String, _ number: UInt16) {
        guard settings.mode == .creative, let player = players[number], let animal = animals[id], player.heldItem?.item == .thing(.nameTag),
              distance(player.pose.position, animal.body.position) < animal.kind.reach + 1, let label = ItemStack.nameTag(text)?.label else { return }
        _ = name(id, label, number)
    }

    /// Returns false when the animal cannot get the name.
    private func name(_ id: UInt32, _ label: String, _ number: UInt16) -> Bool {
        guard let player = players[number], let animal = animals[id] else { return false }
        guard animal.owner != nil else {
            tell(number, animal.kind.canBeTame ? "This \(animal.kind.word) is wild. Make it tame before you give it a name." : "Only a pet can have a name.")
            return false
        }
        guard animal.owner == player.profile.id else {
            tell(number, "This \(animal.kind.word) is the friend of a different player.")
            return false
        }
        guard animal.name != label else {
            tell(number, "The \(animal.kind.word) has this name now.")
            return false
        }
        (animals[id]!.name, animals[id]!.isKept, animals[id]!.joyTime) = (label, true, 3)
        tell(number, "The name of your \(animal.kind.word) is \(label).")
        return true
    }

    // MARK: Leashes

    /// Takes the leash off, or puts it on. Returns false when the touch has a different meaning.
    func touchLeash(_ id: UInt32, _ player: Player) -> Bool {
        guard let animal = animals[id] else { return false }
        let number = player.number, item = player.heldItem?.item, word = animal.kind.word
        if let leash = animal.leash {
            // Food, armor, and tools for the animal keep their usual results.
            if let item, item != .thing(.leash), item == animal.kind.food || item == animal.kind.breedingFood || item == animal.kind.giftTool || item.petArmor != nil { return false }
            switch leash {
            case .player(let holder) where holder != number:
                tell(number, "\(players[holder]?.name ?? "A different player") holds this leash.")
            case .fence(let place) where !canBuild(at: place, player): tell(number, "The host guards this area.")
            default:
                animals[id]!.leash = nil
                if settings.mode == .survival { give(ItemStack(.thing(.leash)), to: number) }
                tell(number, "The \(word) is free.")
            }
            return true
        }
        guard item == .thing(.leash) else { return false }
        if animal.owner != nil, animal.owner != player.profile.id {
            tell(number, "This \(word) is the friend of a different player.")
        } else if animal.kind == .dragon, animal.owner == nil {
            tell(number, "A wild dragon is too strong for a leash. Give it a fish first.")
        } else if !players.values.contains(where: { $0.horse == id || $0.headCat == id }) {
            (animals[id]!.leash, animals[id]!.isKept, animals[id]!.isSitting) = (.player(number), true, false)
            (animals[id]!.fearTime, animals[id]!.isFighting, animals[id]!.body.isFlying) = (0, false, false)
            _ = players[number]!.satchel.take(1, from: player.selectedSlot)
            sendSatchel(number)
            tell(number, "The \(word) follows you. Right-click a fence to tie it there.")
        }
        return true
    }

    /// Ties the animals of the player to a fence, or takes the animals from the fence.
    func useFence(at place: BlockPosition, _ number: UInt16) {
        guard let player = players[number] else { return }
        let led = animals.filter { $0.value.leash == .player(number) && distance($0.value.body.position, center(place)) < Self.breakLength - 2 }.keys
        let tied = animals.filter { $0.value.leash == .fence(place) }.keys
        if !led.isEmpty {
            for id in led { animals[id]!.leash = .fence(place) }
            tell(number, led.count == 1 ? "The \(animals[led.first!]!.kind.word) stays at the fence." : "\(led.count) animals stay at the fence.")
        } else if !tied.isEmpty {
            for id in tied { animals[id]!.leash = .player(player.number) }
        }
    }

    /// The leash falls to the ground.
    func dropLeash(_ animal: inout Animal) {
        guard animal.leash != nil else { return }
        animal.leash = nil
        if settings.mode == .survival { addDrop(ItemStack(.thing(.leash)), at: animal.body.position + [0, 0.5, 0]) }
    }

    /// A player who leaves the game drops all leashes.
    func dropLeashes(of number: UInt16) {
        for (id, var animal) in animals where animal.leash == .player(number) {
            dropLeash(&animal)
            animals[id] = animal
        }
    }

    /// Moves an animal on a leash. Returns true when the leash decides the movement.
    func stepLeash(_ animal: inout Animal, _ time: Double) -> Bool {
        let goal: SIMD3<Double>
        switch animal.leash {
        case nil: return false
        case .player(let number):
            guard let holder = players[number], holder.vitals.isAlive else {
                dropLeash(&animal)
                return false
            }
            goal = holder.pose.position
        case .fence(let place):
            // The host waits when the fence is not in memory.
            guard let fence = block(at: place) else { return false }
            guard fence.kind.isFence else {
                dropLeash(&animal)
                return false
            }
            goal = center(place)
        }
        let offset = goal - animal.body.position, length = distance(goal, animal.body.position)
        guard length < Self.breakLength else {
            if case .player(let number) = animal.leash { tell(number, "The leash broke. The \(animal.kind.word) is too far away.") }
            dropLeash(&animal)
            return false
        }
        animal.body.isFlying = false
        // A dragon needs more space next to its holder.
        let space = animal.kind == .dragon && animal.youth == 0 ? 3.4 : 1.6
        guard length > max(Self.freeLength, space + 1) else {
            guard case .player(let number) = animal.leash, animal.happyTime == 0 else { return false }
            // The animal waits next to its holder, and it does not stand in the holder.
            animal.input = MoveInput()
            let holder = players[number]!, flat = offset * [1, 0, 1], near = distance(flat, .zero)
            if near < space {
                let yaw = Double(holder.pose.yaw), way = near > 0.1 ? flat / -near : [-sin(yaw), 0, cos(yaw)]
                animal.body.velocity += way * (space - near) * 14 * time
            }
            animal.yaw = Float(atan2(offset.x, -offset.z))
            return true
        }
        run(&animal, to: goal, near: space + 1, isFast: length > 5)
        animal.body.speedFactor = length > 5 ? 1.7 : 1.1
        // The animal jumps when a wall is in its path.
        let speed = animal.body.velocity * [1, 0, 1]
        animal.input.jump = animal.body.isInWater || (animal.input.forward > 0 && (speed * speed).sum() < 0.3)
        if length > Self.pullLength { animal.body.velocity += offset / length * [1, 0.5, 1] * (length - Self.pullLength) * 5 * time }
        return true
    }

    // MARK: Messages

    var petNamesMessage: HostMessage { .petNames(petNames) }
    var leadsMessage: HostMessage { .leads(leads) }

    private var petNames: [UInt32: String] { animals.compactMapValues(\.name) }

    private var leads: [Lead] {
        animals.compactMap { id, animal in
            switch animal.leash {
            case nil: nil
            case .player(let number): Lead(animal: id, player: number)
            case .fence(let place): Lead(animal: id, fence: place)
            }
        }.sorted { $0.animal < $1.animal }
    }

    /// Tells all players about new names and leashes.
    func sendNamesAndLeads() {
        let names = petNames, leads = leads
        if names != sentNames {
            sentNames = names
            sendAll(petNamesMessage)
        }
        if leads != sentLeads {
            sentLeads = leads
            sendAll(leadsMessage)
        }
    }
}
