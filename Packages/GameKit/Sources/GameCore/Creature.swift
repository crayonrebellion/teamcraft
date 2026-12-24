/// The creatures that come in the dark.
public enum CreatureKind: UInt8, CaseIterable, Sendable, Codable {
    /// A walking mushroom that keeps its distance and throws spores.
    case gloomcap
    /// A small bundle of twigs that moves in a group.
    case rattlekin
    /// A large moth that puts out lanterns. It does not hurt players.
    case duskwing

    public var health: Float {
        switch self {
        case .gloomcap: 14
        case .rattlekin: 8
        case .duskwing: 6
        }
    }

    public var name: String { "\(self)".prefix(1).uppercased() + "\(self)".dropFirst() }

    public func drops(random: Float) -> [ItemStack] {
        switch self {
        case .gloomcap: [ItemStack(.thing(.capSlice), random < 0.5 ? 1 : 2)]
        case .rattlekin: [random < 0.5 ? ItemStack(.thing(.stick), 2) : ItemStack(.thing(.fiber), 2)]
        case .duskwing: [ItemStack(.thing(.duskDust), random < 0.7 ? 1 : 2)]
        }
    }
}
