/// The creatures that come in the dark.
public enum CreatureKind: UInt8, CaseIterable, Sendable, Codable {
    /// A walking mushroom that keeps its distance and throws spores.
    case gloomcap
    /// A small bundle of twigs that moves in a group.
    case rattlekin
    /// A large moth that puts out lanterns. It does not hurt players.
    case duskwing
    /// A small crab of coral that lives in the Underglow.
    case tideling
    /// A giant of stone and coral. It guards the light.
    case tideWarden
    // The monsters below come only at night.
    /// A long, low hunter with six legs and a light on its neck. It jumps at its target.
    case murkstalker
    /// A floating bell of glass that throws balls of light from above.
    case gloombell
    /// A walking hedge of stone and thorns. It runs straight at its target.
    case thornback
    /// A giant with horns like the moon. It is the strongest monster of the night.
    case umbrox

    public var isNightMonster: Bool { rawValue >= Self.murkstalker.rawValue }

    /// The damage of one hit.
    public var strength: Float {
        switch self {
        case .duskwing: 0
        case .rattlekin: 1.5
        case .gloomcap, .tideling: 2
        case .murkstalker, .gloombell: 3
        case .thornback: 5
        case .tideWarden: 6
        case .umbrox: 8
        }
    }

    public var health: Float {
        switch self {
        case .gloomcap: 24
        case .rattlekin: 16
        case .duskwing: 12
        case .tideling: 20
        case .tideWarden: 260
        case .murkstalker: 32
        case .gloombell: 26
        case .thornback: 60
        case .umbrox: 150
        }
    }

    /// The glimmer for each player who helped.
    public var glimmer: Int {
        switch self {
        case .gloomcap: 6
        case .rattlekin: 3
        case .duskwing: 5
        case .tideling: 5
        case .tideWarden: 250
        case .murkstalker: 10
        case .gloombell: 12
        case .thornback: 20
        case .umbrox: 60
        }
    }

    public func drops(random: Float) -> [ItemStack] {
        switch self {
        case .gloomcap: [ItemStack(.thing(.capSlice), random < 0.5 ? 1 : 2)]
        case .rattlekin: [random < 0.4 ? ItemStack(.thing(.bone)) : random < 0.7 ? ItemStack(.thing(.stick), 2) : ItemStack(.thing(.fiber), 2)]
        case .duskwing: [ItemStack(.thing(.duskDust), random < 0.7 ? 1 : 2)]
        case .tideling: random < 0.6 ? [ItemStack(.thing(.tideScale))] : []
        case .tideWarden: [ItemStack(.thing(.tideScale), 6), ItemStack(.thing(.starglass), 8)]
        case .murkstalker: [ItemStack(.thing(.bone), random < 0.5 ? 2 : 3)]
        case .gloombell: [ItemStack(.thing(.duskDust), 2), ItemStack(.thing(.sparkDust), 2)]
        case .thornback: [ItemStack(.thing(.ironLump), random < 0.5 ? 2 : 3), ItemStack(.thing(.fiber), 3)]
        case .umbrox: [ItemStack(.thing(.starglass), 3), ItemStack(.thing(.ironBar), 4), ItemStack(.thing(.rawMeat), 4)]
        }
    }
}
