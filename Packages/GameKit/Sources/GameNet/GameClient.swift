import GameCore

/// A different player that this client can see.
public struct RemotePlayer: Sendable {
    public let name: String
    public let color: UInt8
    private var samples: [(time: Double, pose: PlayerPose)]

    init(name: String, color: UInt8, pose: PlayerPose, time: Double) {
        self.name = name
        self.color = color
        samples = [(time, pose)]
    }

    mutating func add(_ pose: PlayerPose, time: Double) {
        samples.append((time, pose))
        if samples.count > 12 { samples.removeFirst() }
    }

    /// A smooth pose. It is a little in the past, so there is usually a sample on each side.
    public func pose(at time: Double) -> PlayerPose {
        let target = time - 0.1
        guard let next = samples.firstIndex(where: { $0.time >= target }) else { return samples.last!.pose }
        guard next > 0 else { return samples[0].pose }
        let a = samples[next - 1], b = samples[next]
        let part = b.time > a.time ? (target - a.time) / (b.time - a.time) : 1
        let move = b.pose.position - a.pose.position
        // A player who changes place at once must not slide through the world.
        if (move * move).sum() > 64 { return b.pose }
        var pose = b.pose
        pose.position = a.pose.position + move * part
        let turn = (b.pose.yaw - a.pose.yaw).remainder(dividingBy: 2 * .pi)
        pose.yaw = a.pose.yaw + turn * Float(part)
        pose.pitch = a.pose.pitch + (b.pose.pitch - a.pose.pitch) * Float(part)
        return pose
    }
}

/// A moving object with its last two positions.
public struct RemoteEntity: Sendable {
    public private(set) var state: EntityState
    private var previous: EntityState
    /// The horizontal speed in blocks each second.
    public private(set) var speed: Float = 0
    private var time: Double

    init(_ state: EntityState, time: Double) {
        self.state = state
        previous = state
        self.time = time
    }

    mutating func update(_ new: EntityState, time: Double) {
        previous = pose(at: time)
        let move = new.position - state.position
        let distance = Float((move.x * move.x + move.z * move.z).squareRoot())
        speed += (min(distance * 20, 6) - speed) * 0.25
        state = new
        self.time = time
    }

    /// A smooth position between the last two messages.
    public func pose(at now: Double) -> EntityState {
        let part = min(max((now - time) / 0.06, 0), 1)
        var result = state
        result.position = previous.position + (state.position - previous.position) * part
        let turn = (state.yaw - previous.yaw).remainder(dividingBy: 2 * .pi)
        result.yaw = previous.yaw + turn * Float(part)
        return result
    }
}

/// The part of the game that each player has. It keeps a copy of the near world.
public final class GameClient: BlockSource {
    public enum State: Equatable, Sendable {
        case connecting, playing
        case ended(String)
    }

    /// The sounds use the changes of blocks.
    public struct BlockChange: Sendable {
        public let position: BlockPosition
        public let old: Block
        public let new: Block
    }

    public struct ChatLine: Sendable, Equatable {
        public let name: String?
        public let text: String
        public let time: Double
    }

    private let link: any Link
    public private(set) var state = State.connecting
    public private(set) var worldName = ""
    public private(set) var isCreative = false
    public private(set) var number: UInt16 = 0
    public private(set) var timeOfDay: Float = 0.3
    public private(set) var columns: [ColumnPosition: Column] = [:]
    public private(set) var players: [UInt16: RemotePlayer] = [:]
    public private(set) var chat: [ChatLine] = []
    public private(set) var satchel = Satchel()
    public private(set) var vitals = Vitals()
    public private(set) var selectedSlot = 0
    public private(set) var glimmer = 0
    /// The time at which each effect ends.
    public private(set) var effects: [Effect: Double] = [:]
    public private(set) var weather = Weather.clear
    public private(set) var isLightBack = false
    /// The map uses the seed to find the ancient wells.
    public private(set) var seed: UInt32?
    private var blockChanges: [BlockChange] = []
    /// The items in the hands of the players.
    public private(set) var held: [UInt16: Item] = [:]
    /// The players who ride, with the numbers of their horses.
    public private(set) var riders: [UInt16: UInt32] = [:]
    /// The horse or the dragon below the player.
    public var horse: UInt32? { riders[number] }
    public var ridesDragon: Bool { horse.map { entities[$0]?.state.kind == .dragon } ?? false }
    /// The players with a cat on the head, with the numbers of the cats.
    public private(set) var heads: [UInt16: UInt32] = [:]
    /// Tame birds hold the player, so the player falls slowly.
    public private(set) var hasSoftFall = false
    /// The offers of the last villager that the player asked.
    public private(set) var offers: (villager: UInt32, list: [Trade])?
    /// The names of the pets with a name tag.
    public private(set) var petNames: [UInt32: String] = [:]
    /// The leashes, with the numbers of their animals.
    public private(set) var leads: [UInt32: Lead] = [:]
    /// True when this player holds a leash with an animal.
    public var leadsAnimal: Bool { leads.values.contains { $0.player == number } }
    public private(set) var armor = Satchel(count: Satchel.armorCount)
    /// The armor of all players.
    public private(set) var worn: [UInt16: [Item?]] = [:]
    private var creativeItem: Item?
    public private(set) var chest: (position: BlockPosition, satchel: Satchel)?
    public private(set) var entities: [UInt32: RemoteEntity] = [:]
    /// The reason why the player has no health, or nil.
    public private(set) var faintReason: String?
    /// The host sets this value when the player must move to a new place.
    public var newPlace: PlayerPose?
    private var changed: Set<ColumnPosition> = []
    private var removed: Set<ColumnPosition> = []
    private let name: String
    public let color: Int
    private var firstUpdate: Double?
    /// The seconds that the client waits for the first answer.
    private static let connectLimit = 20.0

    public init(link: any Link, profile: PlayerProfile, code: String, viewDistance: UInt8) {
        self.link = link
        name = profile.name
        color = Int(profile.color)
        send(.hello(version: Protocol.version, code: code, profile: profile))
        send(.setViewDistance(columns: viewDistance))
    }

    // MARK: Host messages

    /// Reads all new messages. The time is in seconds, and it must always increase.
    public func update(time: Double) {
        if case .ended = state { return }
        let start = firstUpdate ?? time
        firstUpdate = start
        if state == .connecting, time - start > Self.connectLimit { return end("The host did not answer.") }
        let isClosed = link.isClosed
        var received: UInt16 = 0
        for bytes in link.receive() {
            do {
                let message = try HostMessage(encoded: bytes)
                if case .column = message { received += 1 }
                try handle(message, time)
            } catch {
                end("The game data is not correct.")
            }
            if case .ended = state { return }
        }
        if received > 0 { send(.columnsReceived(received)) }
        if isClosed { end("The connection to the host stopped.") }
    }

    private func end(_ reason: String) {
        state = .ended(reason)
        link.close()
    }

    public func leave() { end("You left the game.") }

    private func handle(_ message: HostMessage, _ time: Double) throws {
        switch message {
        case .welcome(let number, let world, let isCreative, let pose, let day):
            self.number = number
            worldName = world
            self.isCreative = isCreative
            timeOfDay = day
            newPlace = pose
            state = .playing
        case .refused(let reason): end(reason)
        case .column(let position, let bytes):
            columns[position] = try Column(position: position, encoded: bytes)
            removed.remove(position)
            for z in Int32(-1)...1 {
                for x in Int32(-1)...1 { markChanged(.init(x: position.x + x, z: position.z + z)) }
            }
        case .dropColumn(let position):
            columns[position] = nil
            changed.remove(position)
            removed.insert(position)
        case .blockChanged(let position, let block): setBlock(block, at: position)
        case .playerJoined(let number, let name, let color, let pose):
            players[number] = RemotePlayer(name: name, color: color, pose: pose, time: time)
        case .playerLeft(let number): players[number] = nil
        case .playersMoved(let poses):
            for (number, pose) in poses { players[number]?.add(pose, time: time) }
        case .placePlayer(let pose): newPlace = pose
        case .chat(let player, let text):
            let speaker = player == 0 ? nil : player == number ? name : players[player]?.name ?? "Explorer"
            chat.append(ChatLine(name: speaker, text: text, time: time))
            if chat.count > 100 { chat.removeFirst() }
        case .time(let time): timeOfDay = time
        case .satchel(let satchel): self.satchel = satchel
        case .vitals(let vitals):
            self.vitals = vitals
            if vitals.isAlive { faintReason = nil }
        case .chest(let position, let satchel): chest = (position, satchel)
        case .chestClosed: chest = nil
        case .entities(let states):
            var next: [UInt32: RemoteEntity] = [:]
            for state in states {
                var entity = entities[state.id] ?? RemoteEntity(state, time: time)
                entity.update(state, time: time)
                next[state.id] = entity
            }
            entities = next
        case .glimmer(let points): glimmer = Int(points)
        case .effects(let new): effects = new.mapValues { time + Double($0) }
        case .world(let weather, let isLightBack, let seed): (self.weather, self.isLightBack, self.seed) = (weather, isLightBack, seed)
        case .held(let items): held = items
        case .riders(let new): riders = new
        case .heads(let new): heads = new
        case .softFall(let isOn): hasSoftFall = isOn
        case .offers(let villager, let numbers): offers = (villager, numbers.compactMap { Trade.all.indices.contains(Int($0)) ? Trade.all[Int($0)] : nil })
        case .petNames(let names): petNames = names
        case .leads(let new): leads = Dictionary(new.map { ($0.animal, $0) }, uniquingKeysWith: { first, _ in first })
        case .armor(let new): armor = new
        case .worn(let new): worn = new
        case .fainted(let reason):
            faintReason = reason
            chest = nil
        }
    }

    // MARK: World

    public func block(x: Int32, y: Int32, z: Int32) -> Block? {
        let position = BlockPosition(x: x, y: y, z: z)
        guard let column = columns[position.column] else { return nil }
        return y < 0 ? Block(.rootstone) : column[position.localX, Int(y), position.localZ]
    }

    private func markChanged(_ position: ColumnPosition) {
        if columns[position] != nil { changed.insert(position) }
    }

    private func setBlock(_ block: Block, at position: BlockPosition) {
        guard position.isInHeightRange, let old = self.block(x: position.x, y: position.y, z: position.z),
              old != block else { return }
        columns[position.column]![position.localX, Int(position.y), position.localZ] = block
        if blockChanges.count < 40 { blockChanges.append(BlockChange(position: position, old: old, new: block)) }
        let a = old.definition, b = block.definition
        // A change without an effect on light needs only the pictures next to it. Circuits make many of these changes.
        let distance: Int32 = a.opacity == b.opacity && a.light == b.light ? 1 : 16
        // Light goes 15 blocks, so a change can also have an effect on the near columns.
        for z in Set([position.z - distance, position.z, position.z + distance].map { $0 >> 5 }) {
            for x in Set([position.x - distance, position.x, position.x + distance].map { $0 >> 5 }) { markChanged(.init(x: x, z: z)) }
        }
    }

    /// The columns that need a new mesh and have all eight neighbors.
    public func takeChangedColumns(limit: Int, near center: ColumnPosition) -> [ColumnPosition] {
        func distance(_ p: ColumnPosition) -> Int32 {
            (p.x - center.x) * (p.x - center.x) + (p.z - center.z) * (p.z - center.z)
        }
        let ready = changed.filter { neighbors(of: $0) != nil }.sorted { distance($0) < distance($1) }.prefix(limit)
        changed.subtract(ready)
        return Array(ready)
    }

    public func takeBlockChanges() -> [BlockChange] {
        defer { blockChanges = [] }
        return blockChanges
    }

    public func takeRemovedColumns() -> Set<ColumnPosition> {
        defer { removed = [] }
        return removed
    }

    /// The column and its eight neighbors, or nil if one of them is not available.
    public func neighbors(of position: ColumnPosition) -> [Column]? {
        var result: [Column] = []
        for z in Int32(-1)...1 {
            for x in Int32(-1)...1 {
                guard let column = columns[.init(x: position.x + x, z: position.z + z)] else { return nil }
                result.append(column)
            }
        }
        return result
    }

    // MARK: Player actions

    private func send(_ message: ClientMessage) { link.send(message.encoded) }

    public func move(to pose: PlayerPose) { send(.move(pose)) }
    public func say(_ text: String) { send(.chat(text)) }
    public func setViewDistance(_ columns: UInt8) { send(.setViewDistance(columns: columns)) }

    /// The seconds that the player must dig, or nil when the block cannot break.
    public func digTime(for kind: BlockKind) -> Float? {
        isCreative ? 0 : Mining.time(for: kind, with: satchel.slots[selectedSlot]?.tool)
    }

    public func startBreak(at position: BlockPosition) { send(.startBreak(position)) }

    /// The change shows immediately. The host always answers with the correct block.
    public func breakBlock(at position: BlockPosition) {
        send(.breakBlock(position))
        if faintReason == nil { setBlock(.air, at: position) }
    }

    public func placeBlock(_ block: Block, at position: BlockPosition) {
        send(.placeBlock(position, block))
        if isCreative || satchel.slots[selectedSlot]?.item.block == block.kind { setBlock(block, at: position) }
    }

    public func select(slot: Int) {
        guard slot != selectedSlot, (0..<Satchel.barCount).contains(slot) else { return }
        selectedSlot = slot
        send(.selectSlot(UInt8(slot)))
    }

    public func moveItem(from: ItemPlace, to: ItemPlace, count: UInt16) { send(.moveItem(from: from, to: to, count: count)) }
    public func dropItem(slot: Int, count: UInt16) { send(.dropItem(slot: UInt8(clamping: slot), count: count)) }
    public func make(_ recipe: Recipe) { send(.make(recipe: recipe.id)) }
    public func eat() { send(.eat) }
    public func openChest(at position: BlockPosition) { send(.openChest(position)) }
    public func attack(_ id: UInt32) { send(.attack(id)) }
    public func touch(_ id: UInt32) { send(.touch(id)) }
    public func changeBreed(_ id: UInt32) { send(.changeBreed(id)) }
    public func dismount() { send(.dismount) }
    public func trade(with villager: UInt32, _ offer: Trade) { send(.trade(villager: villager, offer: offer.id)) }
    public func breathe() { send(.breathe) }
    public func askOffers(of villager: UInt32) { send(.askOffers(villager: villager)) }
    public func writeName(slot: Int, _ text: String) { send(.writeName(slot: UInt8(clamping: slot), text)) }
    public func namePet(_ id: UInt32, _ text: String) { send(.namePet(id, text)) }
    public func putDownCat() { send(.putDownCat) }

    /// Tells the host about the selected item in a creative world.
    public func hold(_ item: Item?) {
        guard isCreative, item != creativeItem else { return }
        creativeItem = item
        send(.hold(item))
    }

    public func fish(at position: BlockPosition) { send(.fish(position)) }
    public func use(_ position: BlockPosition) { send(.use(position)) }
    public func engrave(slot: Int, rune: Rune) { send(.engrave(slot: UInt8(clamping: slot), rune: rune)) }
    public func hitPlayer(_ number: UInt16) { send(.hitPlayer(number)) }
    public func wakeUp() { send(.wakeUp) }

    public func closeChest() {
        chest = nil
        send(.closeChest)
    }
}
