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

    public var health: Float {
        switch self {
        case .gloomcap: 24
        case .rattlekin: 16
        case .duskwing: 12
        case .tideling: 20
        case .tideWarden: 260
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
        }
    }

    public func drops(random: Float) -> [ItemStack] {
        switch self {
        case .gloomcap: [ItemStack(.thing(.capSlice), random < 0.5 ? 1 : 2)]
        case .rattlekin: [random < 0.4 ? ItemStack(.thing(.bone)) : random < 0.7 ? ItemStack(.thing(.stick), 2) : ItemStack(.thing(.fiber), 2)]
        case .duskwing: [ItemStack(.thing(.duskDust), random < 0.7 ? 1 : 2)]
        case .tideling: random < 0.6 ? [ItemStack(.thing(.tideScale))] : []
        case .tideWarden: [ItemStack(.thing(.tideScale), 6), ItemStack(.thing(.starglass), 8)]
        }
    }
}
