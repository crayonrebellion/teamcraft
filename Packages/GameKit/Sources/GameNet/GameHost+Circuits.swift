import Foundation
import GameCore

/// The rules for spark circuits. Power goes through wires, and it becomes one level lower in each wire.
extension GameHost {
    private static let largestNetwork = 4000
    private static let largestPush = 10
    /// The delay of a gate, and the four delays of a timer, in steps of 1/60 second.
    private static let gateDelay = 6
    private static let timerDelays = [15, 30, 60, 120]

    /// All places with a distance of two or less. A switch has an effect through the block that holds it.
    private static let near: [SIMD3<Int32>] = {
        var all: [SIMD3<Int32>] = []
        for y in Int32(-2)...2 {
            for z in Int32(-2)...2 {
                for x in Int32(-2)...2 where abs(x) + abs(y) + abs(z) <= 2 { all.append([x, y, z]) }
            }
        }
        return all
    }()

    func stepCircuits() {
        pressPlates()
        for (position, change) in waitingGates where change.step <= stepNumber {
            waitingGates[position] = nil
            guard let gate = block(at: position), [.notGate, .andGate, .timer].contains(gate.kind) else { continue }
            let state = change.isOn ? gate.state | CircuitState.on : gate.state & ~CircuitState.on
            setBlock(Block(gate.kind, state: state), at: position)
        }
        guard !circuitPlaces.isEmpty else { return }
        let places = circuitPlaces
        circuitPlaces = []
        var wires: Set<BlockPosition> = [], parts: Set<BlockPosition> = []
        for place in places {
            for offset in Self.near {
                let position = place + offset
                guard let block = block(at: position), block.isCircuitPart else { continue }
                if block.isWire { wires.insert(position) } else { parts.insert(position) }
            }
        }
        while let first = wires.first { updateNetwork(from: first, &wires) }
        for position in parts.sorted(by: { ($0.x, $0.y, $0.z) < ($1.x, $1.y, $1.z) }) { updatePart(position) }
    }

    // MARK: Power

    private func isOpaque(_ position: BlockPosition) -> Bool {
        guard let block = block(at: position) else { return true }
        return block.definition.shape == .cube && block.definition.opacity == 15
    }

    private func isOn(_ block: Block) -> Bool {
        [.sparkSwitch, .stepPlate].contains(block.kind) && block.state & 1 != 0
    }

    /// The power that one block gives to its neighbor.
    private func power(from source: BlockPosition, to target: BlockPosition, usesWires: Bool = true) -> UInt8 {
        guard let block = block(at: source) else { return 0 }
        switch block.kind {
        case .sparkWire: return usesWires ? block.state : 0
        case .sparkSwitch, .stepPlate: return isOn(block) ? 15 : 0
        case .notGate, .andGate, .timer:
            return block.state & CircuitState.on != 0 && source + Direction.all[Int(block.state & 3)] == target ? 15 : 0
        default:
            // A switch or a plate also gives power through the block that holds it.
            guard block.definition.shape == .cube else { return 0 }
            for direction in Direction.all.indices {
                if let part = self.block(at: source + Direction.all[direction]), isOn(part),
                   Placement.supportDirection(of: part) == Direction.opposite(direction) { return 15 }
            }
            return 0
        }
    }

    private func hasPower(_ position: BlockPosition) -> Bool {
        Direction.all.contains { power(from: position + $0, to: position) > 0 }
    }

    /// The wires that have a connection to this wire. A wire can go up or down one block.
    private func neighbors(of wire: BlockPosition) -> [BlockPosition] {
        var result: [BlockPosition] = []
        let canGoUp = !isOpaque(wire + [0, 1, 0])
        for direction in Direction.all.prefix(4) {
            let side = wire + direction
            if block(at: side)?.isWire == true { result.append(side) }
            if canGoUp, block(at: side + [0, 1, 0])?.isWire == true { result.append(side + [0, 1, 0]) }
            if !isOpaque(side), block(at: side + [0, -1, 0])?.isWire == true { result.append(side + [0, -1, 0]) }
        }
        return result
    }

    /// Calculates the power of all wires that have a connection.
    private func updateNetwork(from first: BlockPosition, _ waiting: inout Set<BlockPosition>) {
        var network = [first], known: Set = [first], links: [BlockPosition: [BlockPosition]] = [:], head = 0
        while head < network.count, network.count < Self.largestNetwork {
            let wire = network[head]
            head += 1
            let near = neighbors(of: wire)
            links[wire] = near
            for next in near where known.insert(next).inserted { network.append(next) }
        }
        var levels: [BlockPosition: UInt8] = [:]
        var edge = network.filter { wire in
            Direction.all.contains { power(from: wire + $0, to: wire, usesWires: false) > 0 }
        }
        var level: UInt8 = 15
        while level > 0, !edge.isEmpty {
            var next: [BlockPosition] = []
            for wire in edge where levels[wire] == nil {
                levels[wire] = level
                next += links[wire] ?? []
            }
            edge = next
            level -= 1
        }
        for wire in network {
            waiting.remove(wire)
            let power = levels[wire] ?? 0
            if block(at: wire)?.state != power { setBlock(Block(.sparkWire, state: power), at: wire) }
        }
    }

    // MARK: Parts

    private func updatePart(_ position: BlockPosition) {
        guard let block = block(at: position) else { return }
        switch block.kind {
        case .sparkLamp: if hasPower(position) { setBlock(Block(.sparkLampLit), at: position) }
        case .sparkLampLit: if !hasPower(position) { setBlock(Block(.sparkLamp), at: position) }
        case .notGate, .andGate, .timer: updateGate(block, at: position)
        case .pusher, .puller:
            let isExtended = block.state & CircuitState.extended != 0, isPowered = hasPower(position)
            if isPowered, !isExtended { push(block, at: position) } else if !isPowered, isExtended { pull(block, at: position) }
        default:
            guard block.kind.isDoor else { return }
            let other = position + (block.state & DoorState.upper == 0 ? [0, 1, 0] : [0, -1, 0])
            let isPowered = hasPower(position) || hasPower(other)
            // The door reacts only to a change, so players can also use it by hand.
            guard isPowered != (block.state & DoorState.powered != 0) else { return }
            let bits = DoorState.powered | DoorState.open
            setDoor(at: position, state: isPowered ? block.state | bits : block.state & ~bits)
        }
    }

    private func updateGate(_ gate: Block, at position: BlockPosition) {
        // A change that waits must complete first, so a timer also repeats a short signal.
        guard waitingGates[position] == nil else { return }
        let facing = Int(gate.state & 3)
        func input(_ direction: Int) -> Bool { power(from: position + Direction.all[direction % 4], to: position) > 0 }
        let result: Bool, delay: Int
        switch gate.kind {
        case .notGate: (result, delay) = (!input(facing + 2), Self.gateDelay)
        case .andGate: (result, delay) = (input(facing + 1) && input(facing + 3), Self.gateDelay)
        default: (result, delay) = (input(facing + 2), Self.timerDelays[Int(gate.state >> 3 & 3)])
        }
        if result != (gate.state & CircuitState.on != 0) { waitingGates[position] = (stepNumber + delay, result) }
    }

    private func pressPlates() {
        func press(_ p: SIMD3<Double>) {
            let place = BlockPosition(x: Int32(p.x.rounded(.down)), y: Int32((p.y + 0.02).rounded(.down)), z: Int32(p.z.rounded(.down)))
            guard let plate = block(at: place), plate.kind == .stepPlate else { return }
            pressedPlates[place] = stepNumber
            if plate.state == 0 { setBlock(Block(.stepPlate, state: 1), at: place) }
        }
        for player in players.values where player.vitals.isAlive { press(player.pose.position) }
        for animal in animals.values { press(animal.body.position) }
        for creature in creatures.values { press(creature.body.position) }
        for drop in drops.values { press(drop.position) }
        for (place, step) in pressedPlates where stepNumber - step > 30 {
            pressedPlates[place] = nil
            if block(at: place)?.kind == .stepPlate { setBlock(Block(.stepPlate), at: place) }
        }
    }

    // MARK: Pushers

    private func canMove(_ block: Block) -> Bool {
        let definition = block.definition
        // The items of a chest belong to its position, so a chest stays in its place.
        if !definition.isBreakable || block.kind == .chest { return false }
        if [.pusher, .puller].contains(block.kind) { return block.state & CircuitState.extended == 0 }
        return definition.shape == .cube || block.kind.form != nil
    }

    private func push(_ pusher: Block, at position: BlockPosition) {
        let direction = Direction.all[Int(pusher.state & 7) % 6]
        var line: [Block] = [], end = position + direction
        while let next = block(at: end), !Placement.isReplaceable(next) {
            guard canMove(next), line.count < Self.largestPush else { return }
            line.append(next)
            end = end + direction
        }
        guard let last = block(at: end) else { return }
        for stack in Mining.drops(from: last, with: nil, random: .random(in: 0..<1)) { addDrop(stack, at: end) }
        var place = end
        for block in line.reversed() {
            setBlock(block, at: place)
            moveBodies(from: place, direction)
            place = place - direction
        }
        let pulls = pusher.kind == .puller ? CircuitState.pulls : 0
        setBlock(Block(.pusherHead, state: pusher.state & 7 | pulls), at: place)
        moveBodies(from: place, direction)
        setBlock(Block(pusher.kind, state: pusher.state | CircuitState.extended), at: position)
        for step in 0...line.count {
            removeLoose(near: position + direction &* Int32(step + 1))
        }
    }

    private func pull(_ pusher: Block, at position: BlockPosition) {
        let direction = Direction.all[Int(pusher.state & 7) % 6], head = position + direction, far = head + direction
        setBlock(Block(pusher.kind, state: pusher.state & 7), at: position)
        guard block(at: head)?.kind == .pusherHead else { return }
        if pusher.kind == .puller, let block = block(at: far), canMove(block) {
            setBlock(block, at: head)
            setBlock(.air, at: far)
            removeLoose(near: far)
        } else {
            setBlock(.air, at: head)
        }
    }

    /// Moves players and creatures out of a block that a pusher moved.
    private func moveBodies(from place: BlockPosition, _ direction: SIMD3<Int32>) {
        guard let axis = (0..<3).first(where: { direction[$0] != 0 }) else { return }
        let low = Double([place.x, place.y, place.z][axis]), half = PlayerBody.width / 2 + 0.001
        let goal = direction[axis] > 0 ? low + 1 + (axis == 1 ? 0.001 : half)
            : low - (axis == 1 ? PlayerBody.height + 0.001 : half)
        for number in players.keys {
            guard PlayerBody(position: players[number]!.pose.position).overlaps(place) else { continue }
            players[number]!.pose.position[axis] = goal
            players[number]!.highestPoint = players[number]!.pose.position.y
            send(.placePlayer(players[number]!.pose), to: players[number]!)
        }
        for id in animals.keys where animals[id]!.body.overlaps(place) { animals[id]!.body.position[axis] = goal }
        for id in creatures.keys where creatures[id]!.body.overlaps(place) { creatures[id]!.body.position[axis] = goal }
    }
}
