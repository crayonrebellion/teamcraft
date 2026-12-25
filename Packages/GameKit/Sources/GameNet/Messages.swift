import GameCore

public enum Protocol {
    /// Increase this number when a message changes. Two different versions cannot play together.
    public static let version: UInt16 = 11
    public static let largestClientMessage = 16 * 1024
    public static let largestHostMessage = 1024 * 1024
    public static let largestPlayerCount = 8
    /// The number of columns that can be on the way to one player.
    public static let columnWindow = 24
}

/// The name and the look that a player selects.
public struct PlayerProfile: Sendable, Equatable, Codable {
    public var id: String
    public var name: String
    /// The color number of the scarf and the lantern.
    public var color: UInt8

    public init(id: String, name: String, color: UInt8) {
        self.id = id
        self.name = name
        self.color = color
    }
}

/// The position and the direction of a player.
public struct PlayerPose: Sendable, Equatable {
    public var position: SIMD3<Double>
    public var yaw: Float
    public var pitch: Float
    public var isSneaking: Bool
    public var isFlying: Bool
    public var isOnGround: Bool
    public var isRunning: Bool
    public var isSitting: Bool

    public init(position: SIMD3<Double>, yaw: Float = 0, pitch: Float = 0, isSneaking: Bool = false,
                isFlying: Bool = false, isOnGround: Bool = false, isRunning: Bool = false, isSitting: Bool = false) {
        self.position = position
        self.yaw = yaw
        self.pitch = pitch
        self.isSneaking = isSneaking
        self.isFlying = isFlying
        self.isOnGround = isOnGround
        self.isRunning = isRunning
        self.isSitting = isSitting
    }
}

/// One place in the satchel of the player or in the open chest.
public struct ItemPlace: Sendable, Hashable {
    public var isInChest: Bool
    public var slot: UInt8

    /// The place for one part of the armor. Its number comes after the places of the satchel.
    public static func armor(_ part: ArmorInfo.Part) -> ItemPlace { ItemPlace(slot: Satchel.playerCount + part.rawValue) }

    /// The part of the armor that belongs here, or nil for a usual place.
    public var armorPart: ArmorInfo.Part? { isInChest ? nil : ArmorInfo.Part(rawValue: Int(slot) - Satchel.playerCount) }

    public init(isInChest: Bool = false, slot: Int) {
        self.isInChest = isInChest
        self.slot = UInt8(clamping: slot)
    }
}

public enum EntityKind: UInt8, Sendable, CaseIterable {
    /// Items that are on the ground.
    case drop
    case gloomcap, rattlekin, duskwing, spore
    case woolback, puddleHen, shellTortoise, fishingFloat
    /// The high eight bits of the detail show the strength of the Tide Warden. The bits 1 and 2 show its action.
    case tideling, tideWarden, tideRock
    case sheep, cow, pig, bird, horse, wolf
    case cat, dragon, villager
    case murkstalker, gloombell, thornback, umbrox
    /// The breath of a dragon. The detail is the number of its power.
    case breath
    /// A ball of light from a gloombell.
    case lightBall
}

/// The visible data of one moving object.
public struct EntityState: Sendable, Equatable {
    public var id: UInt32
    public var kind: EntityKind
    /// The item number for a drop. Other objects use this value for their action.
    public var detail: UInt16
    public var position: SIMD3<Double>
    public var yaw: Float
    /// The health and the condition of a living object.
    public var condition: UInt16 = 0
    /// The coat and the armor of an animal.
    public var coat: UInt16 = 0
}

public enum ClientMessage: Sendable, Equatable {
    case hello(version: UInt16, code: String, profile: PlayerProfile)
    case move(PlayerPose)
    case breakBlock(BlockPosition)
    case placeBlock(BlockPosition, Block)
    case chat(String)
    case setViewDistance(columns: UInt8)
    /// Tells the host that it can send more columns.
    case columnsReceived(UInt16)
    case selectSlot(UInt8)
    /// Tells the host that the player starts to dig.
    case startBreak(BlockPosition)
    case moveItem(from: ItemPlace, to: ItemPlace, count: UInt16)
    case dropItem(slot: UInt8, count: UInt16)
    case make(recipe: UInt16)
    case eat
    case openChest(BlockPosition)
    case closeChest
    case wakeUp
    case attack(UInt32)
    /// Uses a block, such as a chest or a dim lantern.
    case use(BlockPosition)
    /// Feeds or shears an animal.
    case touch(UInt32)
    /// Throws the fishing line, or pulls it from the water.
    case fish(BlockPosition)
    /// Puts a rune on a tool in the satchel.
    case engrave(slot: UInt8, rune: Rune)
    /// Hits a different player.
    case hitPlayer(UInt16)
    /// Changes the look of a tame animal.
    case changeBreed(UInt32)
    /// Leaves the horse.
    case dismount
    /// The item that the player selected in a creative world.
    case hold(Item?)
    /// Gives items to a villager, and gets the items of the offer.
    case trade(villager: UInt32, offer: UInt8)
    /// The dragon below the player uses its power in the direction of the view.
    case breathe
    /// Puts the cat from the head on the ground.
    case putDownCat
    /// Asks for the offers of a villager.
    case askOffers(villager: UInt32)
    /// Writes a name on a tag at a workbench.
    case writeName(slot: UInt8, String)
    /// Gives a pet a name in a creative world.
    case namePet(UInt32, String)
}

/// One leash. A player holds its other end, or it is on a fence.
public struct Lead: Sendable, Equatable {
    public var animal: UInt32
    /// The number of the player, or zero.
    public var player: UInt16
    public var fence: BlockPosition

    public init(animal: UInt32, player: UInt16 = 0, fence: BlockPosition = BlockPosition(x: 0, y: 0, z: 0)) {
        (self.animal, self.player, self.fence) = (animal, player, fence)
    }
}

public enum HostMessage: Sendable, Equatable {
    case welcome(player: UInt16, world: String, isCreative: Bool, pose: PlayerPose, time: Float)
    case refused(String)
    case column(ColumnPosition, [UInt8])
    case dropColumn(ColumnPosition)
    case blockChanged(BlockPosition, Block)
    case playerJoined(UInt16, name: String, color: UInt8, pose: PlayerPose)
    case playerLeft(UInt16)
    case playersMoved([UInt16: PlayerPose])
    /// Moves a player when the host does not accept the position.
    case placePlayer(PlayerPose)
    /// Player number zero is the game.
    case chat(player: UInt16, String)
    case time(Float)
    case satchel(Satchel)
    case vitals(Vitals)
    case chest(BlockPosition, Satchel)
    case chestClosed
    /// All moving objects near the player. An object that is not in the list does not exist now.
    case entities([EntityState])
    /// The player has no more health. The text gives the reason.
    case fainted(String)
    case glimmer(UInt32)
    /// The effects of drinks, and the seconds that each effect continues.
    case effects([Effect: Float])
    case world(Weather, isLightBack: Bool, seed: UInt32)
    /// The items in the hands of the other players.
    case held([UInt16: Item])
    /// The players who ride, with the numbers of their horses.
    case riders([UInt16: UInt32])
    /// The armor of the player who gets the message.
    case armor(Satchel)
    /// The armor that all players wear, in the order of the parts.
    case worn([UInt16: [Item?]])
    /// The players with a cat on the head, with the numbers of the cats.
    case heads([UInt16: UInt32])
    /// Tame birds hold the player, so the player falls slowly.
    case softFall(Bool)
    /// The present offers of a villager.
    case offers(villager: UInt32, [UInt8])
    /// The names of all pets with a name tag.
    case petNames([UInt32: String])
    /// All leashes.
    case leads([Lead])
}

extension ByteWriter {
    mutating func write(_ value: BlockPosition) {
        write(value.x)
        write(value.y)
        write(value.z)
    }

    mutating func write(_ value: ColumnPosition) {
        write(value.x)
        write(value.z)
    }

    mutating func write(_ value: EntityState) {
        write(value.id)
        write(value.kind.rawValue)
        write(value.detail)
        write(value.condition)
        write(value.coat)
        write(value.position.x)
        write(value.position.y)
        write(value.position.z)
        write(value.yaw)
    }

    mutating func write(_ value: PlayerPose) {
        write(value.position.x)
        write(value.position.y)
        write(value.position.z)
        write(value.yaw)
        write(value.pitch)
        let flags = (value.isSneaking ? 1 : 0) | (value.isFlying ? 2 : 0) | (value.isOnGround ? 4 : 0)
            | (value.isRunning ? 8 : 0) | (value.isSitting ? 16 : 0)
        write(UInt8(flags))
    }
}

extension ByteWriter {
    /// Writes the number of an animal for each player.
    mutating func write(_ numbers: [UInt16: UInt32]) {
        write(UInt8(numbers.count))
        for (player, animal) in numbers {
            write(player)
            write(animal)
        }
    }
}

extension ByteReader {
    mutating func readNumbers() throws -> [UInt16: UInt32] {
        var result: [UInt16: UInt32] = [:]
        for _ in 0..<(try read(UInt8.self)) {
            let player = try read(UInt16.self)
            result[player] = try read()
        }
        return result
    }

    mutating func readBlockPosition() throws -> BlockPosition { .init(x: try read(), y: try read(), z: try read()) }
    mutating func readColumnPosition() throws -> ColumnPosition { .init(x: try read(), z: try read()) }

    mutating func readPosition() throws -> SIMD3<Double> {
        let position = SIMD3(try readDouble(), try readDouble(), try readDouble())
        // Far positions do not fit in a block number, so they must not enter the game.
        guard abs(position.x) < 30_000_000, abs(position.z) < 30_000_000, abs(position.y) < 100_000 else {
            throw DataError.incorrect("position")
        }
        return position
    }

    mutating func readEntity() throws -> EntityState {
        let id = try read(UInt32.self), number = try read(UInt8.self), detail = try read(UInt16.self), condition = try read(UInt16.self), coat = try read(UInt16.self)
        guard let kind = EntityKind(rawValue: number) else { throw DataError.incorrect("object") }
        return EntityState(id: id, kind: kind, detail: detail, position: try readPosition(), yaw: try readFloat(), condition: condition, coat: coat)
    }

    mutating func readPose() throws -> PlayerPose {
        let position = try readPosition()
        let yaw = try readFloat(), pitch = try readFloat(), flags = try read(UInt8.self)
        return PlayerPose(position: position, yaw: yaw, pitch: pitch, isSneaking: flags & 1 != 0, isFlying: flags & 2 != 0,
                          isOnGround: flags & 4 != 0, isRunning: flags & 8 != 0, isSitting: flags & 16 != 0)
    }
}

extension ClientMessage {
    public var encoded: [UInt8] {
        var w = ByteWriter()
        switch self {
        case .hello(let version, let code, let profile):
            w.write(UInt8(1))
            w.write(version)
            w.write(code)
            w.write(profile.id)
            w.write(profile.name)
            w.write(profile.color)
        case .move(let pose):
            w.write(UInt8(2))
            w.write(pose)
        case .breakBlock(let position):
            w.write(UInt8(3))
            w.write(position)
        case .placeBlock(let position, let block):
            w.write(UInt8(4))
            w.write(position)
            w.write(block.rawValue)
        case .chat(let text):
            w.write(UInt8(5))
            w.write(text)
        case .setViewDistance(let columns):
            w.write(UInt8(6))
            w.write(columns)
        case .columnsReceived(let count):
            w.write(UInt8(7))
            w.write(count)
        case .selectSlot(let slot):
            w.write(UInt8(8))
            w.write(slot)
        case .startBreak(let position):
            w.write(UInt8(9))
            w.write(position)
        case .moveItem(let from, let to, let count):
            w.write(UInt8(10))
            for place in [from, to] {
                w.write(place.isInChest)
                w.write(place.slot)
            }
            w.write(count)
        case .dropItem(let slot, let count):
            w.write(UInt8(11))
            w.write(slot)
            w.write(count)
        case .make(let recipe):
            w.write(UInt8(12))
            w.write(recipe)
        case .eat: w.write(UInt8(13))
        case .openChest(let position):
            w.write(UInt8(14))
            w.write(position)
        case .closeChest: w.write(UInt8(15))
        case .wakeUp: w.write(UInt8(16))
        case .attack(let id):
            w.write(UInt8(17))
            w.write(id)
        case .use(let position):
            w.write(UInt8(18))
            w.write(position)
        case .touch(let id):
            w.write(UInt8(19))
            w.write(id)
        case .fish(let position):
            w.write(UInt8(20))
            w.write(position)
        case .engrave(let slot, let rune):
            w.write(UInt8(21))
            w.write(slot)
            w.write(rune.rawValue)
        case .hitPlayer(let number):
            w.write(UInt8(22))
            w.write(number)
        case .changeBreed(let id):
            w.write(UInt8(23))
            w.write(id)
        case .dismount: w.write(UInt8(24))
        case .hold(let item):
            w.write(UInt8(25))
            w.write(item?.rawValue ?? 0)
        case .trade(let villager, let offer):
            w.write(UInt8(26))
            w.write(villager)
            w.write(offer)
        case .breathe: w.write(UInt8(27))
        case .putDownCat: w.write(UInt8(28))
        case .askOffers(let villager):
            w.write(UInt8(29))
            w.write(villager)
        case .writeName(let slot, let text):
            w.write(UInt8(30))
            w.write(slot)
            w.write(text)
        case .namePet(let id, let text):
            w.write(UInt8(31))
            w.write(id)
            w.write(text)
        }
        return w.bytes
    }

    public init(encoded: [UInt8]) throws {
        var r = ByteReader(encoded)
        func place() throws -> ItemPlace {
            ItemPlace(isInChest: try r.readBool(), slot: Int(try r.read(UInt8.self)))
        }
        switch try r.read(UInt8.self) {
        case 1:
            self = .hello(version: try r.read(), code: try r.readString(limit: 32), profile: PlayerProfile(
                id: try r.readString(limit: 64), name: try r.readString(limit: 128), color: try r.read()))
        case 2: self = .move(try r.readPose())
        case 3: self = .breakBlock(try r.readBlockPosition())
        case 4: self = .placeBlock(try r.readBlockPosition(), Block(rawValue: try r.read()))
        case 5: self = .chat(try r.readString(limit: 1024))
        case 6: self = .setViewDistance(columns: try r.read())
        case 7: self = .columnsReceived(try r.read())
        case 8: self = .selectSlot(try r.read())
        case 9: self = .startBreak(try r.readBlockPosition())
        case 10: self = .moveItem(from: try place(), to: try place(), count: try r.read())
        case 11: self = .dropItem(slot: try r.read(), count: try r.read())
        case 12: self = .make(recipe: try r.read())
        case 13: self = .eat
        case 14: self = .openChest(try r.readBlockPosition())
        case 15: self = .closeChest
        case 16: self = .wakeUp
        case 17: self = .attack(try r.read())
        case 18: self = .use(try r.readBlockPosition())
        case 19: self = .touch(try r.read())
        case 20: self = .fish(try r.readBlockPosition())
        case 21:
            let slot = try r.read(UInt8.self)
            guard let rune = Rune(rawValue: try r.read()) else { throw DataError.incorrect("rune") }
            self = .engrave(slot: slot, rune: rune)
        case 22: self = .hitPlayer(try r.read())
        case 23: self = .changeBreed(try r.read())
        case 24: self = .dismount
        case 25: self = .hold(Item(rawValue: try r.read()))
        case 26: self = .trade(villager: try r.read(), offer: try r.read())
        case 27: self = .breathe
        case 28: self = .putDownCat
        case 29: self = .askOffers(villager: try r.read())
        case 30: self = .writeName(slot: try r.read(), try r.readString(limit: 512))
        case 31: self = .namePet(try r.read(), try r.readString(limit: 512))
        default: throw DataError.incorrect("message type")
        }
        guard r.isAtEnd else { throw DataError.incorrect("message size") }
    }
}

extension HostMessage {
    public var encoded: [UInt8] {
        var w = ByteWriter()
        switch self {
        case .welcome(let player, let world, let isCreative, let pose, let time):
            w.write(UInt8(1))
            w.write(player)
            w.write(world)
            w.write(isCreative)
            w.write(pose)
            w.write(time)
        case .refused(let reason):
            w.write(UInt8(2))
            w.write(reason)
        case .column(let position, let bytes):
            w.write(UInt8(3))
            w.write(position)
            w.write(bytes)
        case .dropColumn(let position):
            w.write(UInt8(4))
            w.write(position)
        case .blockChanged(let position, let block):
            w.write(UInt8(5))
            w.write(position)
            w.write(block.rawValue)
        case .playerJoined(let player, let name, let color, let pose):
            w.write(UInt8(6))
            w.write(player)
            w.write(name)
            w.write(color)
            w.write(pose)
        case .playerLeft(let player):
            w.write(UInt8(7))
            w.write(player)
        case .playersMoved(let poses):
            w.write(UInt8(8))
            w.write(UInt8(poses.count))
            for (player, pose) in poses {
                w.write(player)
                w.write(pose)
            }
        case .placePlayer(let pose):
            w.write(UInt8(9))
            w.write(pose)
        case .chat(let player, let text):
            w.write(UInt8(10))
            w.write(player)
            w.write(text)
        case .time(let time):
            w.write(UInt8(11))
            w.write(time)
        case .satchel(let satchel):
            w.write(UInt8(12))
            satchel.write(to: &w)
        case .vitals(let vitals):
            w.write(UInt8(13))
            vitals.write(to: &w)
        case .chest(let position, let satchel):
            w.write(UInt8(14))
            w.write(position)
            satchel.write(to: &w)
        case .chestClosed: w.write(UInt8(15))
        case .entities(let entities):
            w.write(UInt8(16))
            w.write(UInt16(entities.count))
            for entity in entities { w.write(entity) }
        case .fainted(let reason):
            w.write(UInt8(17))
            w.write(reason)
        case .glimmer(let points):
            w.write(UInt8(18))
            w.write(points)
        case .effects(let effects):
            w.write(UInt8(19))
            w.write(UInt8(effects.count))
            for (effect, seconds) in effects {
                w.write(effect.rawValue)
                w.write(seconds)
            }
        case .world(let weather, let isLightBack, let seed):
            w.write(UInt8(20))
            w.write(weather.rawValue)
            w.write(isLightBack)
            w.write(seed)
        case .held(let items):
            w.write(UInt8(21))
            w.write(UInt8(items.count))
            for (player, item) in items {
                w.write(player)
                w.write(item.rawValue)
            }
        case .riders(let riders):
            w.write(UInt8(22))
            w.write(riders)
        case .armor(let armor):
            w.write(UInt8(23))
            armor.write(to: &w)
        case .worn(let worn):
            w.write(UInt8(24))
            w.write(UInt8(worn.count))
            for (player, items) in worn {
                w.write(player)
                for part in 0..<Satchel.armorCount { w.write(items[part]?.rawValue ?? 0) }
            }
        case .softFall(let isOn):
            w.write(UInt8(26))
            w.write(isOn)
        case .heads(let heads):
            w.write(UInt8(25))
            w.write(heads)
        case .offers(let villager, let offers):
            w.write(UInt8(27))
            w.write(villager)
            w.write(UInt8(offers.count))
            for offer in offers { w.write(offer) }
        case .petNames(let names):
            w.write(UInt8(28))
            w.write(UInt16(names.count))
            for (id, name) in names {
                w.write(id)
                w.write(name)
            }
        case .leads(let leads):
            w.write(UInt8(29))
            w.write(UInt16(leads.count))
            for lead in leads {
                w.write(lead.animal)
                w.write(lead.player)
                w.write(lead.fence)
            }
        }
        return w.bytes
    }

    public init(encoded: [UInt8]) throws {
        var r = ByteReader(encoded)
        switch try r.read(UInt8.self) {
        case 1:
            self = .welcome(player: try r.read(), world: try r.readString(limit: 256), isCreative: try r.readBool(),
                            pose: try r.readPose(), time: try r.readFloat())
        case 2: self = .refused(try r.readString(limit: 512))
        case 3: self = .column(try r.readColumnPosition(), try r.readBytes(limit: Protocol.largestHostMessage))
        case 4: self = .dropColumn(try r.readColumnPosition())
        case 5: self = .blockChanged(try r.readBlockPosition(), Block(rawValue: try r.read()))
        case 6:
            self = .playerJoined(try r.read(), name: try r.readString(limit: 256), color: try r.read(), pose: try r.readPose())
        case 7: self = .playerLeft(try r.read())
        case 8:
            var poses: [UInt16: PlayerPose] = [:]
            for _ in 0..<(try r.read(UInt8.self)) {
                let player = try r.read(UInt16.self)
                poses[player] = try r.readPose()
            }
            self = .playersMoved(poses)
        case 9: self = .placePlayer(try r.readPose())
        case 10: self = .chat(player: try r.read(), try r.readString(limit: 1024))
        case 11: self = .time(try r.readFloat())
        case 12: self = .satchel(try Satchel(from: &r, count: Satchel.playerCount))
        case 13: self = .vitals(try Vitals(from: &r))
        case 14: self = .chest(try r.readBlockPosition(), try Satchel(from: &r, count: Satchel.chestCount))
        case 15: self = .chestClosed
        case 16:
            var entities: [EntityState] = []
            for _ in 0..<(try r.read(UInt16.self)) { entities.append(try r.readEntity()) }
            self = .entities(entities)
        case 17: self = .fainted(try r.readString(limit: 512))
        case 18: self = .glimmer(try r.read())
        case 19:
            var effects: [Effect: Float] = [:]
            for _ in 0..<(try r.read(UInt8.self)) {
                guard let effect = Effect(rawValue: try r.read()) else { throw DataError.incorrect("effect") }
                effects[effect] = try r.readFloat()
            }
            self = .effects(effects)
        case 20:
            guard let weather = Weather(rawValue: try r.read()) else { throw DataError.incorrect("weather") }
            self = .world(weather, isLightBack: try r.readBool(), seed: try r.read())
        case 21:
            var items: [UInt16: Item] = [:]
            for _ in 0..<(try r.read(UInt8.self)) {
                let player = try r.read(UInt16.self)
                guard let item = Item(rawValue: try r.read()) else { throw DataError.incorrect("item") }
                items[player] = item
            }
            self = .held(items)
        case 22: self = .riders(try r.readNumbers())
        case 23: self = .armor(try Satchel(from: &r, count: Satchel.armorCount))
        case 24:
            var worn: [UInt16: [Item?]] = [:]
            for _ in 0..<(try r.read(UInt8.self)) {
                let player = try r.read(UInt16.self)
                worn[player] = try (0..<Satchel.armorCount).map { _ in Item(rawValue: try r.read()) }
            }
            self = .worn(worn)
        case 25: self = .heads(try r.readNumbers())
        case 26: self = .softFall(try r.readBool())
        case 27:
            let villager = try r.read(UInt32.self)
            self = .offers(villager: villager, try (0..<(try r.read(UInt8.self))).map { _ in try r.read(UInt8.self) })
        case 28:
            var names: [UInt32: String] = [:]
            for _ in 0..<(try r.read(UInt16.self)) {
                let id = try r.read(UInt32.self)
                names[id] = try r.readString(limit: 256)
            }
            self = .petNames(names)
        case 29:
            self = .leads(try (0..<(try r.read(UInt16.self))).map { _ in Lead(animal: try r.read(), player: try r.read(), fence: try r.readBlockPosition()) })
        default: throw DataError.incorrect("message type")
        }
        guard r.isAtEnd else { throw DataError.incorrect("message size") }
    }
}
