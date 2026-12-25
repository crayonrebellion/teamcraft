/// The special power of a wolf, a cat, or a dragon. Each of them has one power from its birth.
/// Saved worlds contain these numbers. Add new cases only at the end.
public enum WolfPower: UInt8, CaseIterable, Sendable, Codable {
    case fire = 1, frost, storm, healing, stone, shadow, luck, shield
    /// Only dragons of the giant woods have this power.
    case forest

    public var name: String {
        switch self {
        case .fire: "Fire Bite"
        case .frost: "Frost Bite"
        case .storm: "Storm Bite"
        case .healing: "Kind Heart"
        case .stone: "Stone Paws"
        case .shadow: "Shadow Jump"
        case .luck: "Lucky Nose"
        case .shield: "Light Shield"
        case .forest: "Forest Bite"
        }
    }

    public var about: String {
        switch self {
        case .fire: "Its bite puts the target on fire."
        case .frost: "Its bite makes the target slow and cold."
        case .storm: "Its bite sends lightning to other monsters near the target."
        case .healing: "It gives you health when you are hurt."
        case .stone: "Its bite throws the target back and stops it for a moment."
        case .shadow: "It jumps to the target at once, and it bites harder."
        case .luck: "It finds items, and its targets leave two times more."
        case .shield: "You get only half of the damage when it is near you."
        case .forest: "Roots hold the target at its place."
        }
    }
}

extension WolfPower {
    /// The breath of a dragon with this power.
    public var breathName: String {
        switch self {
        case .fire: "Fire Breath"
        case .frost: "Ice Breath"
        case .storm: "Lightning Breath"
        case .healing: "Healing Breath"
        case .stone: "Stone Breath"
        case .forest: "Forest Breath"
        default: name
        }
    }

    public var breathAbout: String {
        switch self {
        case .fire: "It burns grass, trees, and houses in its path."
        case .frost: "It makes monsters slow, and it changes water into ice."
        case .storm: "It hits a group of monsters with lightning."
        case .healing: "It heals players and pets, and it makes plants grow."
        case .stone: "It throws monsters far away."
        case .forest: "Roots hold monsters at their place, and plants and trees grow in its path."
        default: about
        }
    }
}

/// The way in which a wolf, a cat, or a dragon follows its owner.
/// Saved worlds contain these numbers. Add new cases only at the end.
public enum WolfCharacter: UInt8, CaseIterable, Sendable, Codable {
    case loyal, brave, playful, shy, careful, curious, bouncy, lazy

    public var name: String { "\(self)".prefix(1).uppercased() + "\(self)".dropFirst() }

    public var about: String {
        switch self {
        case .loyal: "It walks at your right side."
        case .brave: "It walks at your left side and is always ready."
        case .playful: "It runs from side to side behind you."
        case .shy: "It follows from a distance."
        case .careful: "It stays behind your back."
        case .curious: "It looks at everything near you."
        case .bouncy: "It hops while it follows you."
        case .lazy: "It waits, and then it runs to you."
        }
    }
}

/// The visible condition of an animal or a creature. It fits in 16 bits.
public struct Condition: Sendable, Equatable {
    /// The health from 0 to 1.
    public var health: Float = 1
    public var isBurning = false, isFrozen = false, isStunned = false, isRooted = false
    public var power: WolfPower?
    public var character = WolfCharacter.loyal

    public init(health: Float = 1, isBurning: Bool = false, isFrozen: Bool = false, isStunned: Bool = false, isRooted: Bool = false, power: WolfPower? = nil,
                character: WolfCharacter = .loyal) {
        (self.health, self.isBurning, self.isFrozen, self.isStunned, self.isRooted) = (health, isBurning, isFrozen, isStunned, isRooted)
        (self.power, self.character) = (power, character)
    }

    public init(_ value: UInt16) {
        health = Float(value & 15) / 15
        (isBurning, isFrozen, isStunned) = (value >> 4 & 1 == 1, value >> 5 & 1 == 1, value >> 6 & 1 == 1)
        isRooted = value >> 14 & 1 == 1
        power = WolfPower(rawValue: UInt8(value >> 7 & 15))
        character = WolfCharacter(rawValue: UInt8(value >> 11 & 7)) ?? .loyal
    }

    public var value: UInt16 {
        // A living object always shows a small part of its health.
        let part = UInt16((min(max(health, 0), 1) * 15).rounded(.up))
        return part | (isBurning ? 16 : 0) | (isFrozen ? 32 : 0) | (isStunned ? 64 : 0) | (isRooted ? 1 << 14 : 0) | UInt16(power?.rawValue ?? 0) << 7 | UInt16(character.rawValue) << 11
    }
}

public enum Fight {
    /// One hit takes at most this part of the health, so each fight needs three hits or more.
    public static let largestPart: Float = 0.4

    public static func damage(_ amount: Float, health: Float) -> Float { min(amount, health * largestPart) }
}
