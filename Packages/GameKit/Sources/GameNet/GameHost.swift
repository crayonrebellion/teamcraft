import Foundation
import GameCore

/// Controls one world. All players, and also the player on the same Mac, use links to the host.
public actor GameHost {
    struct Player {
        let number: UInt16
        let profile: PlayerProfile
        let link: any Link
        var name: String
        var pose: PlayerPose
        var viewDistance: Int32 = 6
        var sent: Set<ColumnPosition> = []
        var onTheWay = 0
        /// The distance that the player can move now. It increases with time.
        var moveBudget = 40.0
        /// The time in which the host ignores old positions after it moved the player.
        var placeTime = 0.0
        var chatBudget = 5.0
        var satchel = Satchel()
        var vitals = Vitals()
        var selectedSlot = 0
        var openChest: BlockPosition?
        var digging: (position: BlockPosition, step: Int)?
        /// The highest point since the player was on the ground.
        var highestPoint = 0.0
        /// The health, energy, and air that the client knows, in half points.
        var sentVitals = SIMD3<Int>(repeating: -1)
        var hadEntities = false
        var lastAttack = -1000
        var home: BlockPosition?
        var isResting = false
        var glimmer = 0
        var effects: [Effect: Float] = [:]
        /// The last well that the player used in the usual world.
        var lastWell: BlockPosition?
        /// The person who hosts the game can build in all areas.
        var isOwner = false
        var line: (position: SIMD3<Double>, biteStep: Int)?

        /// The item that the player selected in a creative world.
        var creativeItem: Item?
        /// The horse or the dragon below the player.
        var horse: UInt32?
        /// The cat on the head of the player.
        var headCat: UInt32?
        var armor = Satchel(count: Satchel.armorCount)
        /// Tame birds hold the player, so the player falls slowly.
        var hasSoftFall = false
        /// The step of the last breath of the dragon.
        var lastBreath = -1000
        var lastHit: (foe: Foe, step: Int)?
        var wild = WildClock()

        /// The direction of the view.
        var viewDirection: SIMD3<Double> {
            let yaw = Double(pose.yaw), pitch = Double(pose.pitch)
            return SIMD3(sin(yaw) * cos(pitch), sin(pitch), -cos(yaw) * cos(pitch))
        }

        var heldItem: ItemStack? { creativeItem.map { ItemStack($0) } ?? satchel.slots[selectedSlot] }
    }

    private struct Visitor {
        let link: any Link
        let isOwner: Bool
        var age = 0.0
    }

    private struct LoadedColumn {
        var column: Column
        /// The compressed bytes. A change removes them.
        var bytes: [UInt8]?
        var isChanged = false
    }

    public static let stepsPerSecond = 60
    private static let dayLength = 1200.0
    private static let reach = 7.0
    private static let largestSpeed = 32.0

    public internal(set) var settings: WorldSettings
    public let code: String
    private let generator: TerrainGenerator
    let spawn: BlockPosition
    let store: WorldStore?
    private let backupFolder: URL?

    private var visitors: [Visitor] = []
    var players: [UInt16: Player] = [:]
    private var nextNumber: UInt16 = 1
    private var columns: [ColumnPosition: LoadedColumn] = [:]
    private var loading: Set<ColumnPosition> = []
    var stepNumber = 0
    var drops: [UInt32: Drop] = [:]
    var creatures: [UInt32: Creature] = [:]
    var spores: [UInt32: Spore] = [:]
    var animals: [UInt32: Animal] = [:]
    var breaths: [UInt32: Breath] = [:]
    /// The place of each pet that follows its owner.
    var petPlaces: [UInt32: PetPlace] = [:]
    /// The names and the leashes that the players know.
    var sentNames: [UInt32: String] = [:]
    var sentLeads: [Lead] = []
    /// The columns whose villagers and cats are in the world.
    var settled: Set<ColumnPosition> = []
    var growing: Set<BlockPosition> = []
    /// The places near which a circuit can change.
    var circuitPlaces: Set<BlockPosition> = []
    var waitingGates: [BlockPosition: (step: Int, isOn: Bool)] = [:]
    /// The last step in which something was on each plate.
    var pressedPlates: [BlockPosition: Int] = [:]
    var nests: Set<BlockPosition> = []
    private var sentHeld: [UInt16: Item] = [:]
    private var sentWorn: [UInt16: [Item?]] = [:]
    var nextEntity: UInt32 = 1
    /// The chests that are in memory. The host saves a chest when it changes.
    var chests: [BlockPosition: Satchel] = [:]
    var changedChests: Set<BlockPosition> = []
    var areDropsChanged = false
    private var loop: Task<Void, Never>?
    /// The last error from the save file. The app shows this text to the host.
    public internal(set) var saveProblem: String?

    /// Without a file address, the world exists only in memory.
    public init(settings newSettings: WorldSettings, file: URL? = nil, code: String = "") throws {
        self.code = code
        let store = try file.map { try WorldStore(url: $0) }
        let settings = try store?.settings() ?? newSettings
        try store?.save(settings)
        self.store = store
        self.settings = settings
        backupFolder = file.map { $0.deletingPathExtension().appendingPathExtension("backups") }
        generator = TerrainGenerator(seed: settings.seed)
        spawn = generator.spawnPoint()
        drops = try Self.loadDrops(store)
        let (saved, leashes) = try Self.loadAnimals(store, firstID: UInt32(drops.count + 1))
        animals = saved
        settled = try Self.loadSettled(store)
        nextEntity = UInt32(drops.count + animals.count + 1)
        for place in leashes {
            drops[nextEntity] = Drop(stack: ItemStack(.thing(.leash)), position: place + [0, 0.5, 0])
            nextEntity += 1
            areDropsChanged = true
        }
    }

    public var playerCount: Int { players.count }

    // MARK: Control

    public func attach(_ link: any Link, isOwner: Bool = false) {
        guard visitors.count < 16 else { return link.close() }
        visitors.append(Visitor(link: link, isOwner: isOwner))
    }

    /// Starts the clock of the world.
    public func start() {
        guard loop == nil else { return }
        loop = Task(priority: .userInitiated) { [weak self] in
            let clock = ContinuousClock(), step = Duration.seconds(1) / Self.stepsPerSecond
            var next = clock.now
            while !Task.isCancelled {
                guard let self else { return }
                await self.advance()
                next += step
                // The host does not try to do all the missed steps after a long stop.
                if clock.now > next + .milliseconds(250) { next = clock.now }
                try? await clock.sleep(until: next)
            }
        }
    }

    /// Saves the world and disconnects all players.
    public func stop() {
        loop?.cancel()
        loop = nil
        for player in players.values {
            savePlayer(player)
            player.link.send(HostMessage.refused("The host closed the game.").encoded)
            player.link.close()
        }
        players = [:]
        save()
        if let store, let backupFolder {
            do { try store.makeBackup(in: backupFolder) } catch { saveProblem = "\(error)" }
        }
    }

    /// Moves the world forward by one step.
    public func advance() {
        stepNumber += 1
        receiveVisitors()
        receivePlayers()
        if stepNumber % 3 == 0 {
            stepSurvival(time: 3 / Double(Self.stepsPerSecond))
            stepCreatures(time: 3 / Double(Self.stepsPerSecond))
            stepAnimals(time: 3 / Double(Self.stepsPerSecond))
            stepBreaths(time: 3 / Double(Self.stepsPerSecond))
            stepLines()
            stepCircuits()
            sendPoses()
            sendEntities()
            sendColumns()
        }
        settings.timeOfDay += 1 / (Self.dayLength * Double(Self.stepsPerSecond))
        if settings.timeOfDay >= 1 {
            settings.timeOfDay -= 1
            settings.day += 1
        }
        if stepNumber % Self.stepsPerSecond == 0 {
            growPlants()
            stepWild()
            sendHeld()
            changeWeather()
        }
        if stepNumber % (3 * Self.stepsPerSecond) == 0 { stepNests() }
        if stepNumber % (5 * Self.stepsPerSecond) == 0 {
            sendAll(.time(Float(settings.timeOfDay)))
            removeFarColumns()
        }
        if stepNumber % (60 * Self.stepsPerSecond) == 0 { save() }
    }

    /// The current blocks. Tests use this function to compare the host and the clients.
    public func column(at position: ColumnPosition) -> Column? { columns[position]?.column }

    // MARK: Players

    private func receiveVisitors() {
        var waiting: [Visitor] = []
        for var visitor in visitors {
            visitor.age += 1 / Double(Self.stepsPerSecond)
            let messages = visitor.link.receive()
            if let first = messages.first {
                welcome(visitor, first)
                if let player = players.values.first(where: { $0.link === visitor.link }) {
                    for message in messages.dropFirst() { handle(message, from: player.number) }
                }
            } else if visitor.link.isClosed || visitor.age > 10 {
                visitor.link.close()
            } else {
                waiting.append(visitor)
            }
        }
        visitors = waiting
    }

    private func welcome(_ visitor: Visitor, _ message: [UInt8]) {
        let link = visitor.link
        func refuse(_ reason: String) {
            link.send(HostMessage.refused(reason).encoded)
            link.close()
        }
        guard case .hello(let version, let givenCode, let profile)? = try? ClientMessage(encoded: message) else {
            return refuse("The message is not correct.")
        }
        guard version == Protocol.version else { return refuse("Install the same game version on both Macs.") }
        guard givenCode == code else { return refuse("The code is not correct.") }
        guard players.count < Protocol.largestPlayerCount else { return refuse("The game is full.") }
        // A player who comes back can have an old connection that did not close.
        if let old = players.values.first(where: { $0.profile.id == profile.id }) { remove(old.number) }

        let number = nextNumber
        nextNumber = nextNumber == .max ? 1 : nextNumber + 1
        let start = SIMD3(Double(spawn.x) + 0.5, Double(spawn.y), Double(spawn.z) + 0.5)
        var player = Player(number: number, profile: profile, link: link, name: freeName(profile.name),
                            pose: PlayerPose(position: start))
        do {
            if let data = try store?.player(id: profile.id) { try player.load(data) }
        } catch {
            // New data must not replace the saved items, so the player cannot continue.
            return refuse("The saved data of this player is damaged.")
        }
        player.isOwner = visitor.isOwner
        player.highestPoint = player.pose.position.y
        send(.welcome(player: number, world: settings.name, isCreative: settings.mode == .creative,
                      pose: player.pose, time: Float(settings.timeOfDay)), to: player)
        for other in players.values {
            send(.playerJoined(other.number, name: other.name, color: other.profile.color, pose: other.pose), to: player)
        }
        sendAll(.playerJoined(number, name: player.name, color: profile.color, pose: player.pose))
        sendAll(.chat(player: 0, "\(player.name) joined the game."))
        players[number] = player
        send(ridersMessage, to: player)
        send(headsMessage, to: player)
        send(petNamesMessage, to: player)
        send(leadsMessage, to: player)
        send(.armor(player.armor), to: player)
        send(.satchel(player.satchel), to: player)
        send(.glimmer(UInt32(player.glimmer)), to: player)
        send(worldMessage, to: player)
        (sentHeld, sentWorn) = ([:], [:])
        if !player.vitals.isAlive { send(.fainted("You rested for a long time."), to: player) }
    }

    private func freeName(_ wanted: String) -> String {
        let letters = wanted.unicodeScalars.filter { !$0.properties.isDefaultIgnorableCodePoint && $0.value >= 32 }
        let clean = String(String.UnicodeScalarView(letters)).trimmingCharacters(in: .whitespacesAndNewlines).prefix(16)
        let base = clean.isEmpty ? "Explorer" : String(clean)
        var name = base, count = 2
        while players.values.contains(where: { $0.name.lowercased() == name.lowercased() }) {
            name = "\(base) \(count)"
            count += 1
        }
        return name
    }

    private func receivePlayers() {
        for number in players.keys.sorted() {
            guard var player = players[number] else { continue }
            let step = 1 / Double(Self.stepsPerSecond)
            player.moveBudget = min(player.moveBudget + Self.largestSpeed * step, 40)
            player.placeTime = max(player.placeTime - step, 0)
            player.chatBudget = min(player.chatBudget + step, 5)
            players[number] = player
            for message in player.link.receive() {
                handle(message, from: number)
                if players[number] == nil { break }
            }
            if player.link.isClosed { remove(number) }
        }
    }

    private func remove(_ number: UInt16) {
        letGo(number)
        putDownCat(number)
        dropLeashes(of: number)
        guard let player = players.removeValue(forKey: number) else { return }
        savePlayer(player)
        player.link.close()
        sendAll(.playerLeft(number))
        sendAll(.chat(player: 0, "\(player.name) left the game."))
    }

    func handle(_ bytes: [UInt8], from number: UInt16) {
        guard var player = players[number] else { return }
        // Only a damaged or changed client sends an incorrect message.
        guard let message = try? ClientMessage(encoded: bytes) else { return remove(number) }
        switch message {
        case .hello: break
        case .move(var pose):
            let change = pose.position - player.pose.position
            let distance = (change * change).sum().squareRoot()
            guard player.vitals.isAlive else { return }
            // A message from before the host moved the player can arrive late. It must not count as a fall.
            if player.placeTime > 0 {
                if distance > 4 { return }
                player.placeTime = 0
            }
            if distance > player.moveBudget {
                send(.placePlayer(player.pose), to: player)
                return
            }
            // A player flies in a creative world, or on a dragon.
            let mount = player.horse.flatMap { animals[$0]?.kind }
            pose.isFlying = mount == .dragon || (pose.isFlying && settings.mode == .creative && mount == nil)
            // The horse does the work, so its rider keeps the energy.
            if player.horse != nil { pose.isRunning = false }
            player.moveBudget -= distance
            if distance > 0.05 { player.isResting = false }
            player.pose = pose
            players[number] = player
            checkFall(number)
        case .breakBlock(let position): breakBlock(position, player)
        case .placeBlock(let position, let block): placeBlock(position, block, player)
        case .chat(let text):
            let clean = String(text.trimmingCharacters(in: .whitespacesAndNewlines).prefix(200))
            guard !clean.isEmpty, player.chatBudget >= 1 else { return }
            players[number]?.chatBudget -= 1
            sendAll(.chat(player: number, clean))
        case .setViewDistance(let count):
            players[number]?.viewDistance = Int32(min(max(count, 2), 12))
        case .columnsReceived(let count):
            players[number]?.onTheWay = max(player.onTheWay - Int(count), 0)
        case .selectSlot(let slot):
            if slot < Satchel.barCount { players[number]?.selectedSlot = Int(slot) }
        case .startBreak(let position): players[number]?.digging = (position, stepNumber)
        case .moveItem(let from, let to, let count): moveItem(from, to, count, number)
        case .dropItem(let slot, let count): dropItem(Int(slot), count, number)
        case .make(let recipe): make(recipe, number)
        case .eat: eat(number)
        case .openChest(let position): openChest(position, number)
        case .closeChest: players[number]?.openChest = nil
        case .wakeUp: wakeUp(number)
        case .attack(let id): attack(id, number)
        case .use(let position): use(position, number)
        case .touch(let id): touch(id, number)
        case .fish(let position): fish(position, number)
        case .engrave(let slot, let rune): engrave(Int(slot), rune, number)
        case .hitPlayer(let other): hitPlayer(other, number)
        case .changeBreed(let id): changeBreed(id, number)
        case .dismount: dismount(number)
        case .trade(let villager, let offer): trade(villager, offer, number)
        case .breathe: breathe(number)
        case .putDownCat: putDownCat(number)
        case .askOffers(let villager): sendOffers(villager, number)
        case .writeName(let slot, let text): writeName(Int(slot), text, number)
        case .namePet(let id, let text): namePet(id, text, number)
        case .hold(let item): if settings.mode == .creative { players[number]?.creativeItem = item }
        }
    }

    // MARK: Blocks

    private func breakBlock(_ position: BlockPosition, _ player: Player) {
        guard let selected = block(at: position) else { return }
        // The two halves of a door, or the two parts of a pusher, break together.
        let place = position, position = mainPlace(of: selected, at: position), isSecond = place != position
        let old = block(at: position) ?? .air
        guard player.vitals.isAlive, canReach(position, player), old.definition.isBreakable, canBuild(at: position, player),
              settings.mode == .creative || canDig(old.kind, at: place, player) else {
            send(.blockChanged(position, old), to: player)
            if isSecond { send(.blockChanged(place, selected), to: player) }
            return
        }
        // The apple grows again, so children do not lose their apple trees.
        let regrows = old.kind == .hangingApple && old.state == 0 && settings.mode == .survival
        setBlock(regrows ? Block(.hangingApple, state: 1) : .air, at: position)
        if [.pusher, .puller].contains(old.kind), old.state & CircuitState.extended != 0 {
            setBlock(.air, at: position + Direction.all[Int(old.state & 7)])
        }
        collect(old, from: position, player.number)
        removeLoose(near: position)
    }

    /// The place of the part that holds the item of a block with two parts.
    private func mainPlace(of block: Block, at position: BlockPosition) -> BlockPosition {
        if block.kind.isDoor, block.state & DoorState.upper != 0 { return position + [0, -1, 0] }
        if block.kind == .pusherHead { return position - Direction.all[Int(block.state & 7) % 6] }
        return position
    }

    /// Removes the blocks that lost the block that held them.
    func removeLoose(near position: BlockPosition) {
        let blocks = HostBlocks { self.block(at: $0) }
        for direction in Direction.all.indices {
            let place = position + Direction.all[direction]
            guard let block = block(at: place), Placement.supportDirection(of: block) == Direction.opposite(direction),
                  !Placement.isSupported(block, at: place, in: blocks) else { continue }
            setBlock(.air, at: place)
            if settings.mode == .survival {
                for stack in Mining.drops(from: block, with: nil, random: .random(in: 0..<1)) { addDrop(stack, at: place) }
            }
            removeLoose(near: place)
        }
    }

    private func placeBlock(_ position: BlockPosition, _ block: Block, _ player: Player) {
        guard let old = self.block(at: position) else { return }
        let new = block.definition
        let isDoor = block.kind.isDoor, above = position + [0, 1, 0]
        var isFree = Placement.isReplaceable(old) && Placement.isCorrect(block)
        if block.kind.form?.form == .slab, block.state == 2 { isFree = old.kind == block.kind && old.state < 2 }
        if isDoor { isFree = isFree && self.block(at: above).map(Placement.isReplaceable) == true }
        let upper = Block(block.kind, state: block.state | DoorState.upper)
        let isBlocked = players.values.contains {
            let body = PlayerBody(position: $0.pose.position)
            return body.overlaps(block, at: position) || (isDoor && body.overlaps(upper, at: above))
        }
        let below = self.block(at: .init(x: position.x, y: position.y - 1, z: position.z))
        let hasGround = new.shape == .plant ? Farming.canStand(block.kind, on: below?.kind ?? .air)
            : Placement.isSupported(block, at: position, in: HostBlocks { self.block(at: $0) })
        let hasItem = settings.mode == .creative || player.heldItem?.item.block == block.kind
        guard player.vitals.isAlive, hasItem, hasGround, canReach(position, player), isFree, !isBlocked, new.isBreakable,
              canBuild(at: position, player) else {
            return send(.blockChanged(position, old), to: player)
        }
        setBlock(block, at: position)
        if isDoor { setBlock(upper, at: above) }
        if settings.mode == .survival {
            _ = players[player.number]!.satchel.take(1, from: player.selectedSlot)
            sendSatchel(player.number)
        }
    }

    func canReach(_ position: BlockPosition, _ player: Player) -> Bool {
        let eye = player.pose.position + [0, PlayerBody.eyeHeight, 0]
        let center = SIMD3(Double(position.x) + 0.5, Double(position.y) + 0.5, Double(position.z) + 0.5)
        return ((center - eye) * (center - eye)).sum() <= Self.reach * Self.reach
    }

    func block(at position: BlockPosition) -> Block? {
        guard position.isInHeightRange else { return nil }
        return columns[position.column]?.column[position.localX, Int(position.y), position.localZ]
    }

    func setBlock(_ block: Block, at position: BlockPosition) {
        guard position.isInHeightRange, columns[position.column] != nil else { return }
        columns[position.column]!.column[position.localX, Int(position.y), position.localZ] = block
        columns[position.column]!.bytes = nil
        columns[position.column]!.isChanged = true
        if Farming.isGrowing(block) { growing.insert(position) }
        if block.kind == .gloomNest { nests.insert(position) }
        circuitPlaces.insert(position)
        let message = HostMessage.blockChanged(position, block).encoded
        for player in players.values where player.sent.contains(position.column) { player.link.send(message) }
    }

    // MARK: Columns

    private static func column(of pose: PlayerPose) -> ColumnPosition {
        .init(x: Int32((pose.position.x / 32).rounded(.down)), z: Int32((pose.position.z / 32).rounded(.down)))
    }

    /// The columns in a circle around a player, from near to far.
    private static let rings: [ColumnPosition] = {
        var all: [ColumnPosition] = []
        for z in Int32(-13)...13 { for x in Int32(-13)...13 { all.append(.init(x: x, z: z)) } }
        return all.sorted { $0.x * $0.x + $0.z * $0.z < $1.x * $1.x + $1.z * $1.z }
    }()

    private func sendColumns() {
        for number in players.keys.sorted() {
            guard var player = players[number] else { continue }
            let center = Self.column(of: player.pose)
            // The client needs one more ring to calculate light and shadows at the edge.
            let limit = (player.viewDistance + 1) * (player.viewDistance + 1)
            let far = (player.viewDistance + 3) * (player.viewDistance + 3)
            for position in player.sent {
                let dx = position.x - center.x, dz = position.z - center.z
                if dx * dx + dz * dz > far {
                    player.sent.remove(position)
                    send(.dropColumn(position), to: player)
                }
            }
            var sentNow = 0
            for offset in Self.rings {
                if offset.x * offset.x + offset.z * offset.z > limit { break }
                if player.onTheWay >= Protocol.columnWindow || sentNow >= 6 { break }
                let position = ColumnPosition(x: center.x + offset.x, z: center.z + offset.z)
                if player.sent.contains(position) { continue }
                guard var loaded = columns[position] else {
                    load(position)
                    continue
                }
                if loaded.bytes == nil {
                    loaded.bytes = try? loaded.column.encoded()
                    columns[position] = loaded
                }
                guard let bytes = loaded.bytes else { continue }
                send(.column(position, bytes), to: player)
                player.sent.insert(position)
                player.onTheWay += 1
                sentNow += 1
            }
            players[number] = player
        }
    }

    private func load(_ position: ColumnPosition) {
        guard loading.count < 12, !loading.contains(position) else { return }
        loading.insert(position)
        let saved: [UInt8]?
        do {
            saved = try store?.columnData(at: position, dimension: 0)
        } catch {
            // New terrain here could replace a building in the save file, so the host does not continue.
            saveProblem = "\(error)"
            return
        }
        let generator = generator
        Task.detached(priority: .userInitiated) { [weak self] in
            do {
                let column: Column
                if let saved { column = try Column(position: position, encoded: saved) }
                else { column = generator.makeColumn(at: position) }
                let pens = saved == nil ? generator.pens(in: position) : [], residents = generator.residents(in: position)
                await self?.finishLoad(column, try saved ?? column.encoded(), Self.findParts(in: column), isNew: saved == nil, pens: pens, residents: residents)
            } catch {
                await self?.failLoad(position, error)
            }
        }
    }

    private func finishLoad(_ column: Column, _ bytes: [UInt8], _ parts: [(BlockPosition, Block)], isNew: Bool, pens: [Village.Plot], residents: [Village.Resident]) {
        loading.remove(column.position)
        guard columns[column.position] == nil else { return }
        columns[column.position] = LoadedColumn(column: column, bytes: bytes)
        addParts(parts)
        if isNew, !Underglow.contains(column.position) { columns[column.position]!.isChanged = addFirstAnimals(to: column, pens: pens) }
        addPeople(residents, to: column)
    }

    func biome(x: Int32, z: Int32) -> Biome { generator.surface(x: x, z: z).biome }

    private func failLoad(_ position: ColumnPosition, _ error: any Error) {
        saveProblem = "The saved area at \(position.x), \(position.z) is damaged. \(error)"
    }

    private func removeFarColumns() {
        let centers = players.values.map { (Self.column(of: $0.pose), $0.viewDistance + 4) }
        let old = columns.filter { position, _ in
            !centers.contains { center, distance in
                abs(position.x - center.x) <= distance && abs(position.z - center.z) <= distance
            }
        }
        guard saveColumns(old.values.filter(\.isChanged).map(\.column)) else { return }
        for position in old.keys { columns[position] = nil }
    }

    // MARK: Saves

    public func save() {
        do { try store?.save(settings) } catch { saveProblem = "\(error)" }
        for player in players.values { savePlayer(player) }
        saveItems()
        let changed = columns.values.filter(\.isChanged).map(\.column)
        if saveColumns(changed) {
            for column in changed { columns[column.position]?.isChanged = false }
        }
    }

    private func saveColumns(_ changed: [Column]) -> Bool {
        guard let store, !changed.isEmpty else { return store != nil || changed.isEmpty }
        do {
            try store.save(changed, dimension: 0)
            return true
        } catch {
            saveProblem = "\(error)"
            return false
        }
    }

    private func savePlayer(_ player: Player) {
        do { try store?.savePlayer(id: player.profile.id, data: player.saveData) } catch { saveProblem = "\(error)" }
    }

    // MARK: Messages

    func send(_ message: HostMessage, to player: Player) { player.link.send(message.encoded) }

    func sendAll(_ message: HostMessage) {
        let bytes = message.encoded
        for player in players.values { player.link.send(bytes) }
    }

    var worldMessage: HostMessage { .world(settings.weather, isLightBack: settings.isLightBack, seed: settings.seed) }

    private func changeWeather() {
        settings.weatherLeft -= 1
        guard settings.weatherLeft <= 0 else { return }
        (settings.weather, settings.weatherLeft) = Weather.next(after: settings.weather, random: .random(in: 0..<1), length: .random(in: 0..<1))
        sendAll(worldMessage)
    }

    public func setWeather(_ weather: Weather) {
        (settings.weather, settings.weatherLeft) = (weather, 200)
        sendAll(worldMessage)
    }

    /// Tells all players about the items in the hands.
    private func sendHeld() {
        let held = players.compactMapValues { $0.heldItem?.item }
        if held != sentHeld {
            sentHeld = held
            sendAll(.held(held))
        }
        let worn = players.mapValues { $0.armor.slots.map { $0?.item } }
        guard worn != sentWorn else { return }
        sentWorn = worn
        sendAll(.worn(worn))
    }

    private func sendPoses() {
        guard players.count > 1 else { return }
        for player in players.values {
            send(.playersMoved(players.filter { $0.key != player.number }.mapValues(\.pose)), to: player)
        }
    }
}
