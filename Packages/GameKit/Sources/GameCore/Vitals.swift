/// The health, the energy, and the air of a player.
public struct Vitals: Sendable, Equatable {
    public static let limit: Float = 20
    public static let airLimit: Float = 12

    public private(set) var health = limit
    public private(set) var energy = limit
    /// The seconds that the player can stay below the water.
    public private(set) var air = airLimit

    public init() {}

    public var isAlive: Bool { health > 0 }

    public mutating func damage(_ amount: Float) { health = max(health - max(amount, 0), 0) }

    public mutating func heal(_ amount: Float) { if isAlive { health = min(health + amount, Self.limit) } }

    /// Returns false when the player is not hungry.
    public mutating func eat(_ food: Float) -> Bool {
        guard energy < Self.limit else { return false }
        energy = min(energy + food, Self.limit)
        return true
    }

    /// A fall of three blocks or less causes no damage.
    public static func fallDamage(distance: Double) -> Float { max(0, Float(distance - 3).rounded(.down)) }

    public mutating func step(time: Float, isRunning: Bool, isUnderwater: Bool, canBreathe: Bool = false) {
        guard isAlive else { return }
        energy = max(energy - time * (isRunning ? 0.07 : 0.02), 0)
        if energy >= 13, health < Self.limit {
            health = min(health + time * 0.5, Self.limit)
            energy = max(energy - time * 0.08, 0)
        } else if energy <= 0, health > 4 {
            // Hunger makes a player weak, but it does not end the game for the player.
            health = max(health - time * 0.25, 4)
        }
        if isUnderwater, !canBreathe {
            air = max(air - time, 0)
            if air <= 0 { damage(time * 2) }
        } else {
            air = min(air + time * 4, Self.airLimit)
        }
    }

    public func write(to writer: inout ByteWriter) {
        writer.write(health)
        writer.write(energy)
        writer.write(air)
    }

    public init(from reader: inout ByteReader) throws {
        health = min(max(try reader.readFloat(), 0), Self.limit)
        energy = min(max(try reader.readFloat(), 0), Self.limit)
        air = min(max(try reader.readFloat(), 0), Self.airLimit)
    }
}
